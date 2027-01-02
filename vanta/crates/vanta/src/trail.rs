//! Back and forward in a tab that was unloaded. The engine can't be given a history, so VANTA keeps what came before and after
//! the page, and lets the engine's own history begin anew each time a person goes to one of those.
use crate::{app::app, com::flag, exec, log, pages::Page};
use anyhow::{Context, Result};
use serde_json::json;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

/// The addresses a tab went to, and which of them it shows.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Way {
    pub urls: Vec<String>,
    pub at: usize,
}

#[derive(Default)]
pub struct Trail {
    /// What came before the first page the engine knows, and after its last.
    before: RefCell<Vec<String>>,
    after: RefCell<Vec<String>>,
    /// The whole way, as it was when VANTA last asked the engine.
    pub seen: RefCell<Way>,
    /// Where the tab is going now, and the engine's number for that.
    going: RefCell<Option<Way>>,
    number: Cell<u64>,
}

impl Trail {
    /// For a tab that is loaded again, perhaps at another address, which then is a step on from where it was.
    pub fn new(way: Option<Way>, address: &str) -> Trail {
        let Some(mut way) = way else { return Trail::default() };
        if way.urls.get(way.at).is_none_or(|url| url != address) {
            way.urls.truncate(way.at + 1);
            way.at = way.urls.len();
        }
        let trail = Trail::default();
        trail.stand(way);
        trail
    }

    fn stand(&self, Way { mut urls, at }: Way) {
        *self.after.borrow_mut() = urls.split_off((at + 1).min(urls.len()));
        urls.truncate(at);
        *self.before.borrow_mut() = urls;
    }
}

impl Page {
    /// Asks the engine for its history, so that it is known when the tab is unloaded.
    pub async fn look_back(&self) -> Result<Way> {
        let asked = self.view.devtools("Page.getNavigationHistory", json!({}));
        let history = exec::within(Duration::from_secs(1), asked).await.context("The engine didn't say where the tab has been")??;
        let known = history["entries"].as_array().context("The engine has no history")?;
        let mut urls = self.trail.before.borrow().clone();
        let at = urls.len() + history["currentIndex"].as_u64().unwrap_or_default() as usize;
        urls.extend(known.iter().filter_map(|entry| Some(entry["url"].as_str()?.to_owned())));
        urls.extend(self.trail.after.borrow().iter().cloned());
        let way = Way { urls, at };
        *self.trail.seen.borrow_mut() = way.clone();
        Ok(way)
    }

    /// Tells the tab whether there is something before and after its page.
    pub fn tell_steps(&self) {
        let core = &self.view.core;
        let (mut back, mut forward) = unsafe { (flag(|f| core.CanGoBack(f)), flag(|f| core.CanGoForward(f))) };
        if back && self.trail.going.borrow().is_none() {
            // The engine has begun anew at this page, so one before it means that the person went on from there.
            self.trail.after.take();
        }
        back |= !self.trail.before.borrow().is_empty();
        forward |= !self.trail.after.borrow().is_empty();
        app().update(&self.tab, |t| (t.can_back, t.can_forward) = (back, forward));
    }

    pub fn step(self: &Rc<Self>, back: bool) -> Result<()> {
        let core = &self.view.core;
        unsafe {
            if back && flag(|f| core.CanGoBack(f)) {
                return Ok(core.GoBack()?);
            }
            if !back && flag(|f| core.CanGoForward(f)) {
                return Ok(core.GoForward()?);
            }
        }
        let kept = if back { &self.trail.before } else { &self.trail.after };
        if kept.borrow().is_empty() || self.trail.going.borrow().is_some() {
            return Ok(());
        }
        let page = self.clone();
        exec::spawn(exec::PROGRAM, async move {
            if let Err(error) = page.step_out(back).await {
                page.trail.going.take();
                log::error("going to a page from before the tab was unloaded", &error);
            }
        });
        Ok(())
    }

    async fn step_out(&self, back: bool) -> Result<()> {
        let Way { urls, at } = self.look_back().await?;
        let to = if back { at.wrapping_sub(1) } else { at + 1 };
        let Some(url) = urls.get(to).cloned() else { return Ok(()) };
        self.trail.number.set(0);
        *self.trail.going.borrow_mut() = Some(Way { urls, at: to });
        // shortcut: what a form had sent isn't sent again and the page isn't scrolled, keep both when somebody misses them
        self.go(&url)
    }

    /// The engine started to go somewhere. True when that is a step back or forward of VANTA's own.
    pub fn step_begins(&self, number: u64) -> bool {
        let trail = &self.trail;
        if trail.going.borrow().is_some() && trail.number.get() == 0 {
            trail.number.set(number);
        }
        trail.going.borrow().is_some() && trail.number.get() == number
    }

    /// The engine has a new document.
    pub fn step_arrives(self: &Rc<Self>, number: u64) {
        if self.trail.number.get() != number || self.trail.going.borrow().is_none() {
            return;
        }
        let page = self.clone();
        exec::spawn(exec::PROGRAM, async move {
            let begun = page.view.devtools("Page.resetNavigationHistory", json!({})).await;
            if let Some(way) = page.trail.going.take() {
                match begun {
                    Ok(_) => page.trail.stand(way),
                    Err(error) => log::error("starting the engine's history anew", &error),
                }
            }
            page.tell_steps();
        });
    }

    /// It is over. Without a new document it came to nothing, and the page that was there is still there.
    pub fn step_ends(&self, number: u64, ok: bool) {
        if !ok && self.trail.number.get() == number && !self.failed.get() {
            self.trail.going.take();
            self.tell_steps();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_that_is_loaded_again_knows_where_it_was() {
        let way = Way { urls: ["a", "b", "c", "d"].map(String::from).to_vec(), at: 1 };
        let around = |trail: Trail| (trail.before.take().join(" "), trail.after.take().join(" "));
        assert_eq!(around(Trail::new(Some(way.clone()), "b")), ("a".into(), "c d".into()));
        assert_eq!(around(Trail::new(Some(way.clone()), "else")), ("a b".into(), "".into()), "a step on from there");
        assert_eq!(around(Trail::new(Some(Way { at: 3, ..way }), "d")), ("a b c".into(), "".into()));
        assert_eq!(around(Trail::new(None, "a")), ("".into(), "".into()));
        assert_eq!(around(Trail::new(Some(Way::default()), "a")), ("".into(), "".into()), "the engine never answered");
    }
}

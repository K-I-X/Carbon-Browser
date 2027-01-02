//! Which tabs may sleep or be unloaded, and when. Sleeping keeps the page as it is and saves the processor's time, but
//! hardly any memory (tests/measure.py); unloading gives all of it back, and the page loads again when it is opened. So:
//! sleep after a minute, unload after an hour or when the computer runs out of memory, and never touch a tab that is
//! doing something for the person.
use super::{Book, Changes, GONE, changes::has_page};
use crate::{
    api::{
        Id, Millis,
        tabs::{Life, Tab},
    },
    settings::{self, Settings},
};
use serde_json::Value;

const MINUTE: Millis = 60_000.0;
/// What a page said about itself is believed this long.
const FRESH: Millis = 30_000.0;
/// Silence after a sound that still counts as playing: the gap between two songs.
const GAP: Millis = MINUTE;
/// How many tabs are unloaded at once when memory runs out. The next look may find that it was enough.
const AT_ONCE: usize = 3;

/// What only the program can find out about a tab: some from the engine, some by asking every frame of the page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Facts {
    /// A video or sound is playing, muted or not.
    pub playing: bool,
    /// A call is connected, or the screen, camera or microphone is being captured.
    pub call: bool,
    /// Something was typed that isn't sent: a form, a draft.
    pub typed: bool,
    /// A download started from it is still going.
    pub downloading: bool,
    /// Its video is in a picture-in-picture window.
    pub floating: bool,
    /// Its site may show notifications.
    pub notifies: bool,
    /// It uses a USB, Bluetooth, serial or HID device.
    pub device: bool,
    pub pdf: bool,
    /// Its page and the page of another open tab hold on to each other, as a sign-in and what asked for it do.
    pub tied: bool,
    /// The developer tools are open on it.
    pub devtools: bool,
    /// VANTA Intelligence is working in it, or a running chat depends on it.
    pub ai: bool,
    /// A frame of the page didn't answer. Then it isn't known that nothing is going on.
    pub unsure: bool,
}

pub(super) struct Known {
    facts: Facts,
    at: Millis,
}

/// The person's settings about sleeping tabs, and whether the computer is short of memory.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Policy {
    pub sleep_after: Option<Millis>,
    pub unload_after: Option<Millis>,
    /// Sites that are always left alone.
    pub keep: Vec<String>,
    /// Less than a tenth of the computer's memory is free.
    pub pressure: bool,
    /// When the computer last woke up. The hours it slept don't count, or every tab would go the moment it is opened.
    pub woke: Millis,
}

impl Policy {
    pub fn from(settings: &Settings) -> Policy {
        let hours: Option<f64> = settings.get(&settings::tabs::UNLOAD).parse().ok();
        Policy {
            sleep_after: settings.get(&settings::tabs::SLEEP).then(|| settings.get(&settings::tabs::SLEEP_AFTER) * MINUTE),
            unload_after: hours.map(|h| h * 60.0 * MINUTE),
            keep: settings.get(&settings::tabs::KEEP),
            pressure: false,
            woke: 0.0,
        }
    }

    fn unused(&self, tab: &Tab, now: Millis) -> Millis {
        now - tab.last_active.max(self.woke)
    }

    fn keeps(&self, url: &str) -> bool {
        let Ok(url) = url::Url::parse(url) else { return false };
        let host = url.host_str().unwrap_or_default();
        let fits = |site: &String| {
            // `example.com`, `https://example.com/inbox` and `*.example.com` all mean the site.
            let site = site.split("://").last().unwrap_or_default().split(['/', ':']).next().unwrap_or_default();
            let site = site.trim_start_matches("*.").trim_start_matches("www.").to_lowercase();
            let site = idna::domain_to_ascii(&site).unwrap_or(site);
            !site.is_empty() && host.strip_suffix(&site).is_some_and(|before| before.is_empty() || before.ends_with('.'))
        };
        self.keep.iter().any(fits)
    }
}

impl Book {
    /// What the program found out about a tab.
    pub fn know(&mut self, tab: &str, facts: Facts, now: Millis) {
        if self.tab(tab).is_some() {
            self.facts.insert(tab.into(), Known { facts, at: now });
        }
    }

    /// The tabs whose time has come, as far as the book knows. Ask their pages, tell it with `know`, then call `rest`.
    pub fn tired(&self, policy: &Policy, now: Millis) -> Vec<Id> {
        let due = |t: &&Tab| t.life == Life::Awake && self.goal(t, policy, now).is_some() && self.may(t, Life::Asleep, None, now).is_ok();
        let mut tabs: Vec<&Tab> = self.tabs().filter(due).filter(|t| !policy.keeps(&t.url)).collect();
        tabs.sort_by(|a, b| a.last_active.total_cmp(&b.last_active));
        tabs.into_iter().map(|t| t.id.clone()).collect()
    }

    /// Puts to sleep and unloads what may be, oldest first. Only tabs with fresh facts are touched; a sleeping tab can't
    /// change, so what was known when it fell asleep stays true.
    pub fn rest(&mut self, policy: &Policy, now: Millis) -> Changes {
        let mut tabs: Vec<&Tab> = self.tabs().filter(|t| t.life != Life::Unloaded && !policy.keeps(&t.url)).collect();
        tabs.sort_by(|a, b| a.last_active.total_cmp(&b.last_active));
        let mut steps: Vec<(Id, Life)> = vec![];
        let mut for_memory = 0;
        for tab in tabs {
            let Some(goal) = self.goal(tab, policy, now) else { continue };
            let Some(facts) = self.facts_of(tab, now) else { continue };
            let in_time = policy.unload_after.is_some_and(|after| policy.unused(tab, now) >= after);
            if goal == Life::Unloaded && self.may(tab, Life::Unloaded, Some(facts), now).is_ok() && (in_time || for_memory < AT_ONCE) {
                for_memory += usize::from(!in_time);
                steps.push((tab.id.clone(), Life::Unloaded));
            } else if tab.life == Life::Awake && policy.sleep_after.is_some() && self.may(tab, Life::Asleep, Some(facts), now).is_ok() {
                steps.push((tab.id.clone(), Life::Asleep));
            }
        }
        if steps.is_empty() {
            return Changes::default();
        }
        self.change_surely(now, |b| {
            for (id, life) in steps {
                if let Some(t) = b.state.tabs.get_mut(&id) {
                    t.life = life;
                    if life == Life::Unloaded {
                        // The engine can't give a page its history back, so there is none any more.
                        (t.can_back, t.can_forward) = (false, false);
                    }
                }
            }
        })
    }

    /// The command: these tabs, now, whatever the settings say. Needs fresh facts.
    pub(super) fn sleep_now(&mut self, tabs: &[Id], now: Millis) -> Result<Value, String> {
        let tabs = self.existing(tabs)?;
        let may = |id: &Id| {
            let tab = self.tab(id).ok_or(GONE)?;
            let facts = self.facts_of(tab, now).ok_or("VANTA couldn't see what this page is doing, so it stays awake.")?;
            self.may(tab, Life::Asleep, Some(facts), now)
        };
        let answers: Vec<Result<(), &str>> = tabs.iter().map(may).collect();
        // With several tabs the ones that can't are left alone; when none can, the first says why.
        if answers.iter().all(Result::is_err) {
            return Err(answers[0].err().unwrap_or(GONE).into());
        }
        for (id, _) in tabs.iter().zip(&answers).filter(|(_, a)| a.is_ok()) {
            let t = self.tab_mut(id)?;
            if t.life == Life::Awake {
                t.life = Life::Asleep;
            }
        }
        Ok(Value::Null)
    }

    fn facts_of(&self, tab: &Tab, now: Millis) -> Option<Facts> {
        let known = self.facts.get(&tab.id)?;
        (tab.life == Life::Asleep || (now - known.at).abs() <= FRESH).then_some(known.facts)
    }

    /// What a tab has been unused long enough for.
    fn goal(&self, tab: &Tab, policy: &Policy, now: Millis) -> Option<Life> {
        let unused = policy.unused(tab, now);
        let past = |after: Option<Millis>| after.is_some_and(|after| unused >= after);
        if past(policy.unload_after) || policy.pressure && unused >= MINUTE {
            Some(Life::Unloaded)
        } else if past(policy.sleep_after) {
            Some(Life::Asleep)
        } else {
            None
        }
    }

    /// Whether a tab may go that far, or the reason as a sentence. Without facts only what the book knows is looked at.
    fn may(&self, tab: &Tab, to: Life, facts: Option<Facts>, now: Millis) -> Result<(), &'static str> {
        let f = facts.unwrap_or_default();
        let sounding = tab.audible || self.sounded.get(&tab.id).is_some_and(|at| now - at < GAP);
        let keeps_awake = [
            (!has_page(tab), "VANTA's own pages don't need to sleep."),
            (self.on_screen().contains(&tab.id), "A tab you are looking at can't sleep."),
            (tab.loading, "This tab is still loading."),
            (sounding || f.playing, "This tab is playing something."),
            (f.call || tab.camera || tab.microphone, "This tab is in a call or recording."),
            (f.downloading, "This tab is downloading something."),
            (f.floating, "This tab's video is floating over your other windows."),
            (f.device, "This tab is using a device."),
            (f.devtools, "The developer tools are open on this tab."),
            (f.ai, "VANTA Intelligence is working in this tab."),
            (f.unsure, "VANTA couldn't see what this page is doing, so it stays awake."),
        ];
        let keeps_loaded = [
            (tab.pinned, "Pinned tabs stay loaded."),
            (f.typed, "You typed something in this tab that isn't sent yet."),
            (f.notifies, "This tab may send you notifications."),
            (f.pdf, "This tab shows a PDF."),
            (f.tied, "This tab belongs together with another open one."),
            (self.is_ghost(&tab.window), "A Ghost tab can't be loaded again as it was."),
            (self.split_of(&tab.id).is_some(), "This tab is in a split."),
        ];
        let further: &[(bool, &str)] = if to == Life::Unloaded { &keeps_loaded } else { &[] };
        match keeps_awake.iter().chain(further).find(|(is, _)| *is) {
            Some((_, why)) => Err(why),
            None => Ok(()),
        }
    }
}

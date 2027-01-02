use crate::{
    app::app,
    exec::{self, PROGRAM},
    log, search,
    window::Window,
};
use anyhow::Result;
use serde_json::Value;
use std::rc::Rc;
use vanta_core::{
    address::{self, Engines, Sources},
    api::{
        address::{AddressCmd, Suggestion, SuggestionKind, Suggestions},
        tabs::Tab,
    },
    settings::Settings,
    store::{bookmarks, history},
};

pub async fn run(window: &Rc<Window>, cmd: AddressCmd) -> Result<Value> {
    match cmd {
        AddressCmd::Show { url } => Ok(serde_json::to_value(address::show(&url))?),
        AddressCmd::Engines => Ok(serde_json::to_value(Engines::from(&app().settings.borrow()).all())?),
        AddressCmd::Suggest { text, complete } => {
            let (settings, to) = (app().search.desk(window.ghost).settings(window), window.clone());
            suggest(window, text, complete, settings, move |more| to.send("address.suggestions", more)).await
        }
    }
}

/// From this computer at once. What a search engine adds comes through `tell` a little later, if the person allowed that.
pub async fn suggest(window: &Rc<Window>, text: String, complete: bool, settings: Settings, tell: impl Fn(&Suggestions) + 'static) -> Result<Value> {
    // A sum is worked out here and is nobody else's business.
    let sum = text.trim_start().starts_with('=');
    let own = if sum { vec![] } else { search::offers(window, &text, &settings).await };
    let now = from_here(window, text.clone(), complete, &own, &settings).await?;
    if let Some(outside) = (!sum).then(|| search::offers_outside(window, &text, &settings)).flatten() {
        let window = window.clone();
        exec::spawn(PROGRAM, async move {
            let Ok(Some(found)) = outside.await else { return };
            match from_here(&window, text, complete, &found, &settings).await {
                Ok(all) => tell(&all),
                Err(error) => log::error("suggesting searches", &error),
            }
        });
    }
    Ok(serde_json::to_value(now)?)
}

/// `searches` are what a search engine offers for this text.
pub async fn from_here(window: &Rc<Window>, text: String, complete: bool, searches: &[String], settings: &Settings) -> Result<Suggestions> {
    let (words, now) = (text.clone(), crate::app::now());
    let (pages, bookmarks) =
        app().stored(move |db| Ok((history::matching(db, &words, now, 50)?, bookmarks::all(db)?))).await?;
    let book = app().book.borrow();
    let current = app().active_tab(&window.id);
    let ghost = |t: &Tab| book.window(&t.window).is_some_and(|w| w.ghost);
    let tabs: Vec<&Tab> = book.tabs().filter(|t| ghost(t) == window.ghost && Some(&t.id) != current.as_ref()).collect();
    let from = Sources { tabs: &tabs, pages: &pages, bookmarks: &bookmarks, searches, settings, now };
    let mut found = address::suggest(&text, complete, &from);
    if let Some((title, url)) = search::shortcut(&text, window) {
        let go = Suggestion { kind: SuggestionKind::Go, title, shown: address::show_text(&url), url, icon: None, tab: None };
        found.items.splice(..found.items.len().min(1), [go]);
    }
    Ok(found)
}

use crate::{app::app, window::Window};
use anyhow::Result;
use serde_json::Value;
use std::rc::Rc;
use vanta_core::{
    address::{self, Engines, Sources},
    api::{address::AddressCmd, tabs::Tab},
    store::{bookmarks, history},
};

pub async fn run(window: &Rc<Window>, cmd: AddressCmd) -> Result<Value> {
    match cmd {
        AddressCmd::Show { url } => Ok(serde_json::to_value(address::show(&url))?),
        AddressCmd::Engines => Ok(serde_json::to_value(Engines::from(&app().settings.borrow()).all())?),
        AddressCmd::Suggest { text, complete } => suggest(window, text, complete).await,
    }
}

/// From this computer only.
// shortcut: the search engine's own suggestions aren't asked yet, they come with VANTA Search
pub async fn suggest(window: &Rc<Window>, text: String, complete: bool) -> Result<Value> {
    let (words, now) = (text.clone(), crate::app::now());
    let (pages, bookmarks) =
        app().stored(move |db| Ok((history::matching(db, &words, now, 50)?, bookmarks::all(db)?))).await?;
    let (book, settings) = (app().book.borrow(), app().settings.borrow());
    let current = app().active_tab(&window.id);
    let ghost = |t: &Tab| book.window(&t.window).is_some_and(|w| w.ghost);
    let tabs: Vec<&Tab> = book.tabs().filter(|t| ghost(t) == window.ghost && Some(&t.id) != current.as_ref()).collect();
    let from = Sources { tabs: &tabs, pages: &pages, bookmarks: &bookmarks, searches: &[], settings: &settings, now };
    Ok(serde_json::to_value(address::suggest(&text, complete, &from))?)
}

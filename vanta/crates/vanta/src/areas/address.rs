use crate::{app::app, window::Window};
use anyhow::Result;
use serde_json::Value;
use std::rc::Rc;
use vanta_core::{
    address::{self, Engines, Sources},
    api::{address::AddressCmd, tabs::Tab},
};

pub async fn run(window: &Rc<Window>, cmd: AddressCmd) -> Result<Value> {
    match cmd {
        AddressCmd::Show { url } => Ok(serde_json::to_value(address::show(&url))?),
        AddressCmd::Engines => Ok(serde_json::to_value(Engines::from(&app().settings.borrow()).all())?),
        // shortcut: history, bookmarks and the search engine's own suggestions aren't asked yet, they come with their features
        AddressCmd::Suggest { text, complete } => {
            let (book, settings) = (app().book.borrow(), app().settings.borrow());
            let current = app().active_tab(&window.id);
            let ghost = |t: &Tab| book.window(&t.window).is_some_and(|w| w.ghost);
            let tabs: Vec<&Tab> = book.tabs().filter(|t| ghost(t) == window.ghost && Some(&t.id) != current.as_ref()).collect();
            let from = Sources { tabs: &tabs, pages: &[], bookmarks: &[], searches: &[], settings: &settings, now: crate::app::now() };
            Ok(serde_json::to_value(address::suggest(&text, complete, &from))?)
        }
    }
}

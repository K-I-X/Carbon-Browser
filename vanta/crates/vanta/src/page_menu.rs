//! What VANTA changes in the engine's menu of a page: the selected words can be searched for, and links open in tabs.
// shortcut: the menu is the engine's own, drawn by it; the interface draws it once it answers `tools.menu`
use crate::{app::app, com::{flag, text, wide}, exec::{self, PROGRAM}, log, pages::Page, window::Window};
use anyhow::Result;
use std::rc::Rc;
use vanta_core::{
    address::{self, Engines, Go},
    tabs::Open,
};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::core::Interface;

/// What an entry of ours does.
type Act = Box<dyn Fn(&Rc<Window>) -> Result<()>>;

/// The engine is about to show its menu.
pub fn opening(page: &Rc<Page>, args: &ICoreWebView2ContextMenuRequestedEventArgs) -> Result<()> {
    let (items, target) = unsafe { (args.MenuItems()?, args.ContextMenuTarget()?) };
    let names = names(&items)?;
    let place = |name: &str| names.iter().position(|n| n == name);

    // What is typed in a field may be anything, a password too, and isn't for a search engine.
    let typed = flag(|f| unsafe { target.IsEditable(f) });
    let words = if typed || !flag(|f| unsafe { target.HasSelection(f) }) { String::new() } else { text(|t| unsafe { target.SelectionText(t) }) };
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if !words.is_empty() {
        let engine = Engines::from(&app().settings.borrow()).current().name.clone();
        let opener = page.tab.clone();
        let (label, words) = (search_label(&engine, &words), words.chars().take(1000).collect::<String>());
        let search: Act = Box::new(move |window| {
            // The same way as from the address bar.
            let Go::Search { url, .. } = address::read(&format!("? {words}"), &Engines::from(&app().settings.borrow())) else { return Ok(()) };
            app().open_page(&window.id, Open { url, opener: Some(opener.clone()), background: false, place: None })
        });
        insert(page, &items, place("copy").map_or(0, |at| at + 1), &label, search)?;
    }

    let link = if flag(|f| unsafe { target.HasLinkUri(f) }) { text(|t| unsafe { target.LinkUri(t) }) } else { String::new() };
    if let Some(at) = place("openLinkInNewWindow").filter(|_| link.starts_with("https:") || link.starts_with("http:")) {
        // The engine has one entry, which says "window" and opens a tab.
        unsafe { items.RemoveValueAtIndex(at as u32)? };
        let (opener, here) = (page.tab.clone(), link.clone());
        insert(page, &items, at, "Open link in new tab", Box::new(move |window| {
            app().open_page(&window.id, Open { url: here.clone(), opener: Some(opener.clone()), background: true, place: None })
        }))?;
        let here = link.clone();
        insert(page, &items, at + 1, "Open link in new window", Box::new(move |window| app().open_window(window.ghost, Some(here.clone()))))?;
        if !page.profile.private {
            insert(page, &items, at + 2, "Open link in Ghost window", Box::new(move |_| app().open_window(true, Some(link.clone()))))?;
        }
    }
    #[cfg(feature = "qa")]
    crate::qa::MENU.set(labels(&items)?);
    Ok(())
}

fn names(items: &ICoreWebView2ContextMenuItemCollection) -> Result<Vec<String>> {
    let mut count = 0;
    unsafe { items.Count(&mut count)? };
    (0..count).map(|at| Ok(text(|t| unsafe { items.GetValueAtIndex(at)?.Name(t) }))).collect()
}

#[cfg(feature = "qa")]
fn labels(items: &ICoreWebView2ContextMenuItemCollection) -> Result<Vec<String>> {
    let named = names(items)?.into_iter().enumerate();
    named.map(|(at, name)| Ok(format!("{name}: {}", text(|t| unsafe { items.GetValueAtIndex(at as u32)?.Label(t) })))).collect()
}

fn insert(page: &Rc<Page>, items: &ICoreWebView2ContextMenuItemCollection, at: usize, label: &str, act: Act) -> Result<()> {
    let Some(engine) = app().engine() else { return Ok(()) };
    let environment: ICoreWebView2Environment9 = engine.environment.cast()?;
    let (label, tab, act) = (wide(label), page.tab.clone(), Rc::new(act));
    unsafe {
        let item = environment.CreateContextMenuItem(label.ptr(), None, COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND)?;
        let mut token = 0;
        // The engine lets go of the entry and of this when the menu closes.
        let picked = webview2_com::CustomItemSelectedEventHandler::create(Box::new(move |_, _| {
            let (tab, act) = (tab.clone(), act.clone());
            exec::spawn(PROGRAM, async move {
                let Some(window) = app().window_of(&tab) else { return };
                if let Err(error) = act(&window) {
                    log::error("doing what was picked in a page's menu", &error);
                }
            });
            Ok(())
        }));
        item.add_CustomItemSelected(&picked, &mut token)?;
        Ok(items.InsertValueAtIndex(at as u32, &item)?)
    }
}

/// `Search Google for “…”`, short enough for a menu.
fn search_label(engine: &str, words: &str) -> String {
    const MOST: usize = 30;
    let mut short: String = words.chars().take(MOST).collect();
    if words.chars().count() > MOST {
        short = format!("{}…", short.trim_end());
    }
    // In a menu of Windows one `&` underlines the next letter.
    format!("Search {engine} for “{short}”").replace('&', "&&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entry_names_the_engine_and_the_words() {
        assert_eq!(search_label("Google", "salt & pepper"), "Search Google for “salt && pepper”");
        assert_eq!(search_label("B", "one two three four five six seven eight"), "Search B for “one two three four five six sev…”");
    }
}

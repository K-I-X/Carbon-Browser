//! The menu of a page: the engine's entries, and VANTA's own for searching the selected words and opening links in tabs.
//! The engine draws it until the interface says that it does.
use crate::{app::app, com::{flag, text, wide}, exec::{self, PROGRAM}, log, pages::Page, window::Window};
use anyhow::Result;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use vanta_core::{
    address::{self, Engines, Go},
    api::{Id, tools::{PageMenu, PageMenuEntry}},
    tabs::Open,
};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::Foundation::POINT;
use windows::core::Interface;

type Act = Box<dyn Fn(&Rc<Window>) -> Result<()>>;

/// An entry of VANTA's own.
struct Own {
    /// Where it stands among the engine's.
    at: usize,
    name: &'static str,
    label: String,
    act: Act,
}

thread_local! {
    /// The interface draws the menu. It says so by answering one that never was, with an empty id.
    static DRAWN: Cell<bool> = const { Cell::new(false) };
    /// The menu that is open now waits for what the person picks. A newer one ends it.
    static OPEN: RefCell<Option<(Id, exec::Sender<Option<i32>>)>> = const { RefCell::new(None) };
}

/// The engine is about to show its menu.
pub fn opening(page: &Rc<Page>, args: &ICoreWebView2ContextMenuRequestedEventArgs) -> Result<()> {
    let (items, target) = unsafe { (args.MenuItems()?, args.ContextMenuTarget()?) };
    let names: Vec<String> = all(&items)?.iter().map(|item| text(|t| unsafe { item.Name(t) })).collect();
    let place = |name: &str| names.iter().position(|n| n == name);
    let mut own: Vec<Own> = vec![];

    // What is typed in a field may be anything, a password too, and isn't for a search engine.
    let editable = flag(|f| unsafe { target.IsEditable(f) });
    let words = if flag(|f| unsafe { target.HasSelection(f) }) { text(|t| unsafe { target.SelectionText(t) }) } else { String::new() };
    let words: String = words.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(1000).collect();
    if !words.is_empty() && !editable {
        let engine = Engines::from(&app().settings.borrow()).current().name.clone();
        let (label, opener, words) = (search_label(&engine, &words), page.tab.clone(), words.clone());
        own.push(Own { at: place("copy").map_or(0, |at| at + 1), name: "search", label, act: Box::new(move |window| {
            // The same way as from the address bar.
            let Go::Search { url, .. } = address::read(&format!("? {words}"), &Engines::from(&app().settings.borrow())) else { return Ok(()) };
            app().open_page(&window.id, Open { url, opener: Some(opener.clone()), background: false, place: None })
        }) });
    }

    let link = if flag(|f| unsafe { target.HasLinkUri(f) }) { text(|t| unsafe { target.LinkUri(t) }) } else { String::new() };
    if let Some(at) = place("openLinkInNewWindow").filter(|_| link.starts_with("https:") || link.starts_with("http:")) {
        // The engine has one entry, which says "window" and opens a tab.
        unsafe { items.RemoveValueAtIndex(at as u32)? };
        let (opener, here) = (page.tab.clone(), link.clone());
        own.push(Own { at, name: "openLinkInTab", label: "Open link in new tab".into(), act: Box::new(move |window| {
            app().open_page(&window.id, Open { url: here.clone(), opener: Some(opener.clone()), background: true, place: None })
        }) });
        let here = link.clone();
        own.push(Own { at: at + 1, name: "openLinkInWindow", label: "Open link in new window".into(), act: Box::new(move |window| {
            app().open_window(window.ghost, Some(here.clone()))
        }) });
        if !page.profile.private {
            let here = link.clone();
            own.push(Own { at: at + 2, name: "openLinkInGhost", label: "Open link in Ghost window".into(), act: Box::new(move |_| {
                app().open_window(true, Some(here.clone()))
            }) });
        }
    }
    // Those of the link stand before the selection's, as the engine's do, so both places stay right.
    own.sort_by_key(|own| own.at);

    if let Some(window) = page.window().filter(|_| DRAWN.get()) {
        let mut at = POINT::default();
        unsafe { args.Location(&mut at)? };
        let (view, scale) = (page.view.at(), window.scale());
        let mut menu = PageMenu {
            id: vanta_core::new_id(),
            tab: page.tab.clone(),
            x: (view.left + at.x) as f64 / scale,
            y: (view.top + at.y) as f64 / scale,
            link: Some(link).filter(|link| !link.is_empty()),
            image: flag(|f| unsafe { target.HasSourceUri(f) }).then(|| text(|t| unsafe { target.SourceUri(t) })).filter(|i| !i.is_empty()),
            selection: Some(words).filter(|words| !words.is_empty()),
            editable,
            entries: entries(&items)?,
        };
        for (number, own) in own.iter().enumerate() {
            let entry = PageMenuEntry { pick: Some(-1 - number as i32), label: own.label.clone(), name: own.name.into(), enabled: true, on: None, entries: vec![] };
            menu.entries.insert(own.at.min(menu.entries.len()), entry);
        }
        return draw(window, menu, own, args.clone());
    }
    for own in own {
        insert(page, &items, own)?;
    }
    #[cfg(feature = "qa")]
    crate::qa::MENU.set(entries(&items)?.iter().map(|e| format!("{}: {}", e.name, e.label)).collect());
    Ok(())
}

/// Gives the menu to the interface, and the engine what was picked. The engine waits for that.
fn draw(window: Rc<Window>, menu: PageMenu, own: Vec<Own>, args: ICoreWebView2ContextMenuRequestedEventArgs) -> Result<()> {
    unsafe { args.SetHandled(true)? };
    let deferral = unsafe { args.GetDeferral()? };
    let (sender, picked) = exec::answer();
    OPEN.set(Some((menu.id.clone(), sender)));
    window.send("tools.menu", &menu);
    exec::spawn(PROGRAM, async move {
        // No answer at all means that another menu is open now.
        let pick = picked.await.ok().flatten();
        _ = window.focus_page();
        let done = match pick {
            None => Ok(()),
            Some(pick) if pick < 0 => own.get((-1 - pick) as usize).map_or(Ok(()), |own| (own.act)(&window)),
            Some(pick) => unsafe { args.SetSelectedCommandId(pick) }.map_err(Into::into),
        };
        if let Err(error) = done {
            log::error("doing what was picked in a page's menu", &error);
        }
        _ = unsafe { deferral.Complete() };
    });
    Ok(())
}

/// The interface's answer. With an empty id it only says that it draws these menus from now on.
pub fn answered(id: &str, pick: Option<i32>) {
    if id.is_empty() {
        return DRAWN.set(true);
    }
    // Sending wakes the task, so the cell is free again before.
    let open = OPEN.with_borrow_mut(|open| open.take_if(|(open, _)| open == id));
    if let Some((_, sender)) = open {
        sender.send(pick);
    }
}

fn all(items: &ICoreWebView2ContextMenuItemCollection) -> Result<Vec<ICoreWebView2ContextMenuItem>> {
    let mut count = 0;
    unsafe { items.Count(&mut count)? };
    (0..count).map(|at| Ok(unsafe { items.GetValueAtIndex(at)? })).collect()
}

fn entries(items: &ICoreWebView2ContextMenuItemCollection) -> Result<Vec<PageMenuEntry>> {
    let one = |item: ICoreWebView2ContextMenuItem| unsafe {
        let (mut kind, mut pick) = (COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND::default(), 0);
        item.Kind(&mut kind)?;
        item.CommandId(&mut pick)?;
        let ticked = kind == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_CHECK_BOX || kind == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_RADIO;
        let inner = if kind == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SUBMENU { entries(&item.Children()?)? } else { vec![] };
        Ok(PageMenuEntry {
            pick: (kind != COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR && inner.is_empty()).then_some(pick),
            label: text(|t| item.Label(t)),
            name: text(|t| item.Name(t)),
            enabled: flag(|f| item.IsEnabled(f)),
            on: ticked.then(|| flag(|f| item.IsChecked(f))),
            entries: inner,
        })
    };
    all(items)?.into_iter().map(one).collect()
}

fn insert(page: &Rc<Page>, items: &ICoreWebView2ContextMenuItemCollection, own: Own) -> Result<()> {
    let Some(engine) = app().engine() else { return Ok(()) };
    let environment: ICoreWebView2Environment9 = engine.environment.cast()?;
    // In a menu of Windows one `&` underlines the next letter.
    let (label, tab, act) = (wide(own.label.replace('&', "&&")), page.tab.clone(), Rc::new(own.act));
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
        let mut count = 0;
        items.Count(&mut count)?;
        Ok(items.InsertValueAtIndex((own.at as u32).min(count), &item)?)
    }
}

/// `Search Google for “…”`, short enough for a menu.
fn search_label(engine: &str, words: &str) -> String {
    const MOST: usize = 30;
    let mut short: String = words.chars().take(MOST).collect();
    if words.chars().count() > MOST {
        short = format!("{}…", short.trim_end());
    }
    format!("Search {} for “{short}”", engine.strip_suffix(" Search").unwrap_or(engine))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entry_names_the_engine_and_the_words() {
        assert_eq!(search_label("Google", "salt & pepper"), "Search Google for “salt & pepper”");
        assert_eq!(search_label("VANTA Search", "salt"), "Search VANTA for “salt”");
        assert_eq!(search_label("B", "one two three four five six seven eight"), "Search B for “one two three four five six se…”");
    }
}

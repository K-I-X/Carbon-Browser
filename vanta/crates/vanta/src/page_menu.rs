//! The menu of a page. The interface draws it, with entries of VANTA's own; here is what the engine offers, and the engine does
//! what was picked of that.
use crate::{app::app, com::{flag, text}, exec::{self, PROGRAM}, log, pages::Page};
use anyhow::Result;
use std::{cell::RefCell, rc::Rc, time::Duration};
use vanta_core::api::{Id, tools::{PageMenu, PageMenuEntry}};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::Foundation::POINT;

thread_local! {
    /// The menu that is open now waits for what the person picks. A newer one ends it.
    static OPEN: RefCell<Option<(Id, exec::Sender<Option<i32>>)>> = const { RefCell::new(None) };
}

/// The engine is about to show its menu. It still does when there is no interface that could.
pub fn opening(page: &Rc<Page>, args: &ICoreWebView2ContextMenuRequestedEventArgs) -> Result<()> {
    let Some(window) = page.window().filter(|w| w.ready.get()) else { return Ok(()) };
    let (items, target) = unsafe { (args.MenuItems()?, args.ContextMenuTarget()?) };
    let mut at = POINT::default();
    unsafe { args.Location(&mut at)? };
    let (view, scale) = (page.view.at(), window.scale());
    let editable = flag(|f| unsafe { target.IsEditable(f) });
    let some = |there: bool, text: String| Some(text).filter(|text| there && !text.is_empty());
    let menu = PageMenu {
        id: vanta_core::new_id(),
        tab: page.tab.clone(),
        x: (view.left + at.x) as f64 / scale,
        y: (view.top + at.y) as f64 / scale,
        link: some(flag(|f| unsafe { target.HasLinkUri(f) }), text(|t| unsafe { target.LinkUri(t) })),
        image: some(flag(|f| unsafe { target.HasSourceUri(f) }), text(|t| unsafe { target.SourceUri(t) })),
        // What is typed in a field may be anything, a password too, and isn't for a search engine.
        selection: some(flag(|f| unsafe { target.HasSelection(f) }) && !editable, text(|t| unsafe { target.SelectionText(t) }).chars().take(2000).collect()),
        editable,
        entries: entries(&items)?,
    };
    unsafe { args.SetHandled(true)? };
    let deferral = unsafe { args.GetDeferral()? };
    let (sender, picked) = exec::answer();
    OPEN.set(Some((menu.id.clone(), sender)));
    window.send("tools.menu", &menu);
    window.focus_interface()?;
    let (page, args) = (page.clone(), args.clone());
    exec::spawn(PROGRAM, async move {
        // No answer at all means that another menu is open now.
        if let Ok(pick) = picked.await {
            let done = match pick {
                // Cut and paste are for where the keyboard is.
                Some(pick) => window.focus_page().and_then(|()| Ok(unsafe { args.SetSelectedCommandId(pick) }?)),
                None => {
                    // An entry of VANTA's own may be opening a tab or a dialog now, and that has the keyboard then.
                    exec::sleep(Duration::from_millis(150)).await;
                    let still = app().active_page(&window).is_some_and(|now| Rc::ptr_eq(&now, &page)) && !window.layout.borrow().modal;
                    if still { window.focus_page() } else { Ok(()) }
                }
            };
            if let Err(error) = done {
                log::error("doing what was picked in a page's menu", &error);
            }
        }
        _ = unsafe { deferral.Complete() };
    });
    Ok(())
}

/// The interface's answer. Nothing was picked when the menu closed by itself, or when it was an entry of VANTA's own.
pub fn answered(id: &str, pick: Option<i32>) {
    // Sending wakes the task, so the cell is free again before.
    let open = OPEN.with_borrow_mut(|open| open.take_if(|(open, _)| open == id));
    if let Some((_, sender)) = open {
        sender.send(pick);
    }
}

fn entries(items: &ICoreWebView2ContextMenuItemCollection) -> Result<Vec<PageMenuEntry>> {
    let mut count = 0;
    unsafe { items.Count(&mut count)? };
    let one = |item: ICoreWebView2ContextMenuItem| unsafe {
        let (mut kind, mut pick) = (COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND::default(), 0);
        item.Kind(&mut kind)?;
        item.CommandId(&mut pick)?;
        let ticked = kind == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_CHECK_BOX || kind == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_RADIO;
        let inner = if kind == COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SUBMENU { entries(&item.Children()?)? } else { vec![] };
        Ok(PageMenuEntry {
            pick: (kind != COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR && inner.is_empty()).then_some(pick),
            label: plain(&text(|t| item.Label(t))),
            name: text(|t| item.Name(t)),
            enabled: flag(|f| item.IsEnabled(f)),
            on: ticked.then(|| flag(|f| item.IsChecked(f))),
            entries: inner,
        })
    };
    (0..count).map(|at| one(unsafe { items.GetValueAtIndex(at)? })).collect()
}

/// A label without the sign for its key: `C&opy` is "Copy", `A && B` is "A & B".
fn plain(label: &str) -> String {
    label.replace("&&", "\0").replace('&', "").replace('\0', "&")
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_label_has_no_signs_for_keys() {
        assert_eq!(["Save lin&k as", "Salt && &pepper", "&"].map(super::plain), ["Save link as", "Salt & pepper", ""]);
    }
}

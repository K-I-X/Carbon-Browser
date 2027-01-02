//! Shortcuts, from wherever the keyboard is, and what each command does.
use crate::{
    app::app,
    exec::{self, PROGRAM},
    log, start,
    window::Window,
};
use anyhow::{Context, Result};
use std::{cell::RefCell, rc::Rc, time::Duration};
use vanta_core::{
    api::{
        Id,
        tabs::{Life, Place, TabsCmd},
    },
    keys::Shortcut,
    route::Target,
    settings,
};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::{
    System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree},
    UI::{
        Input::KeyboardAndMouse::*,
        Shell::{FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH},
    },
};
use windows::core::Interface;

/// How long a page has to use a key that is a shortcut too. A busy page doesn't keep the person from leaving it.
const WAIT: Duration = Duration::from_millis(250);
/// The steps of Ctrl+Plus and Ctrl+Minus, the ones people know.
const ZOOMS: &[f64] = &[0.25, 0.33, 0.5, 0.67, 0.75, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0, 5.0];
/// Left to the engine, which has its own find bar, until VANTA's is there.
const ENGINE: &[&str] = &["page.find", "page.findNext", "page.findPrevious"];

thread_local! {
    /// The tabs in the order of use while Ctrl is held, and where in it the person is.
    static WALK: RefCell<Option<(Vec<Id>, usize)>> = const { RefCell::new(None) };
}

pub fn held(key: VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(key.0 as i32) < 0 }
}

/// A key went down in the interface or in a page. True when it is VANTA's alone.
pub fn pressed(window: &Rc<Window>, from: &Target, args: &ICoreWebView2AcceleratorKeyPressedEventArgs) -> Result<bool> {
    let (mut kind, mut key) = (COREWEBVIEW2_KEY_EVENT_KIND::default(), 0);
    unsafe {
        args.KeyEventKind(&mut kind)?;
        args.VirtualKey(&mut key)?;
    }
    if !matches!(kind, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN | COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN) {
        return Ok(false);
    }
    if window.recording() && matches!(from, Target::Interface) {
        return Ok(false);
    }
    if kind == COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN && key == VK_SPACE.0 as u32 {
        let window = window.clone();
        exec::spawn(window.scope, async move { window.system_menu() });
        return Ok(true);
    }
    let Some(shortcut) = Shortcut::from_vk(key as u16, held(VK_CONTROL), held(VK_SHIFT), held(VK_MENU)) else { return Ok(false) };
    let Some((command, page_first)) = app().keymap.borrow().find(&shortcut) else { return Ok(false) };
    if ENGINE.contains(&command) && matches!(from, Target::Page(_)) {
        return Ok(false);
    }
    let run = move |window: Rc<Window>| {
        // The engine is in the middle of handling the key.
        exec::spawn(window.scope, async move {
            if let Err(error) = run(&window, command).await {
                log::error(&format!("the shortcut for {command}"), &error);
            }
        });
    };
    let page = match from {
        Target::Page(tab) if page_first => app().page(tab),
        _ => None,
    };
    let Some(page) = page else {
        run(window.clone());
        return Ok(true);
    };
    // The page gets the key, and the engine's own shortcut for it is off, so it can't happen twice.
    unsafe { args.cast::<ICoreWebView2AcceleratorKeyPressedEventArgs2>()?.SetIsBrowserAcceleratorKeyEnabled(false)? };
    let (sender, used) = exec::answer();
    *page.asked_key.borrow_mut() = Some((key, sender));
    let window = window.clone();
    exec::spawn(window.scope, async move {
        if !matches!(exec::within(WAIT, used).await, Some(Ok(true))) {
            run(window);
        }
    });
    Ok(false)
}

/// Does a command in this window. What only the interface can do is sent on to it.
async fn run(window: &Rc<Window>, command: &str) -> Result<()> {
    if !act(window, command).await? {
        window.focus_interface()?;
        window.send("command", &command);
    }
    Ok(())
}

/// Does a command in this window. False when it is one of the interface's own.
pub async fn act(window: &Rc<Window>, command: &str) -> Result<bool> {
    let id = window.id.as_str();
    let tab = app().active_tab(id);
    let tabs = |cmd: TabsCmd| app().tabs(id, &cmd).map(|_| ());
    let page = || app().active_page(window);
    if let Some(number) = command.strip_prefix("tabs.go").and_then(|n| n.parse::<usize>().ok()) {
        let there = app().book.borrow().listed(id).get(number - 1).map(|t| t.id.clone());
        return there.map_or(Ok(()), |tab| tabs(TabsCmd::Activate { tab })).map(|()| true);
    }
    match (command, tab) {
        ("tabs.new", _) => tabs(TabsCmd::Open { url: None, background: false, place: None })?,
        ("tabs.close", Some(tab)) => app().close_tabs(vec![tab]).await,
        ("tabs.reopen", _) => tabs(TabsCmd::Reopen { closed: None })?,
        ("tabs.next", _) => walk(window, 1)?,
        ("tabs.previous", _) => walk(window, -1)?,
        ("tabs.goLast", _) => {
            let last = app().book.borrow().listed(id).last().map(|t| t.id.clone());
            if let Some(tab) = last {
                tabs(TabsCmd::Activate { tab })?;
            }
        }
        ("tabs.moveRight" | "tabs.moveLeft", Some(tab)) => {
            if let Some(place) = beside(id, &tab, command == "tabs.moveRight") {
                tabs(TabsCmd::Move { tabs: vec![tab], place })?;
            }
        }
        ("tabs.duplicate", Some(tab)) => tabs(TabsCmd::Duplicate { tab })?,
        ("tabs.pin" | "tabs.mute", Some(tab)) => {
            let now = app().book.borrow().tab(&tab).map(|t| (t.pinned, t.muted)).unwrap_or_default();
            tabs(if command == "tabs.pin" { TabsCmd::Pin { tab, on: !now.0 } } else { TabsCmd::Mute { tab, on: !now.1 } })?;
        }
        ("window.new", _) => app().open_window(false, None)?,
        ("window.ghost", _) => app().open_window(true, None)?,
        ("window.close", _) => app().close_window(window),
        ("window.fullscreen", _) => window.toggle_fullscreen()?,
        ("page.back", Some(tab)) => tabs(TabsCmd::Back { tab })?,
        ("page.forward", Some(tab)) => tabs(TabsCmd::Forward { tab })?,
        ("page.reload", Some(tab)) => tabs(TabsCmd::Reload { tab, hard: false })?,
        ("page.reloadHard", Some(tab)) => tabs(TabsCmd::Reload { tab, hard: true })?,
        ("page.home", Some(tab)) => {
            let url = app().settings.borrow().get(&settings::general::HOME_PAGE);
            tabs(TabsCmd::Navigate { tab, url })?;
        }
        ("page.zoomIn" | "page.zoomOut" | "page.zoomReset", Some(tab)) => {
            let now = app().book.borrow().tab(&tab).map_or(1.0, |t| t.zoom);
            let way = match command {
                "page.zoomIn" => 1,
                "page.zoomOut" => -1,
                _ => 0,
            };
            tabs(TabsCmd::Zoom { tab, zoom: next_zoom(now, way) })?;
        }
        ("page.source", Some(tab)) => {
            if let Some(page) = page() {
                let (opener, url) = (Some(tab), format!("view-source:{}", page.view.source()));
                app().open_page(id, vanta_core::tabs::Open { url, opener, background: false, place: None })?;
            }
        }
        ("page.openFile", _) => {
            if let Some(url) = pick_file(window)? {
                tabs(TabsCmd::Open { url: Some(url), background: false, place: None })?;
            }
        }
        ("page.print", _) => {
            if let Some(page) = page() {
                unsafe { page.view.core.ShowPrintUI(COREWEBVIEW2_PRINT_DIALOG_KIND_BROWSER)? };
            }
        }
        ("page.save", _) => {
            if let Some(page) = page() {
                let core: ICoreWebView2_25 = page.view.core.cast()?;
                let done = webview2_com::ShowSaveAsUICompletedHandler::create(Box::new(|_, _| Ok(())));
                unsafe { core.ShowSaveAsUI(&done)? };
            }
        }
        ("page.devtools", _) => {
            if let Some(page) = page() {
                unsafe { page.view.core.OpenDevToolsWindow()? };
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn next_zoom(now: f64, way: i32) -> f64 {
    const SAME: f64 = 0.005;
    match way {
        1 => ZOOMS.iter().copied().find(|z| *z > now + SAME).unwrap_or(5.0),
        -1 => ZOOMS.iter().copied().rev().find(|z| *z < now - SAME).unwrap_or(0.25),
        _ => 1.0,
    }
}

/// One tab further, in the order of the tab bar or of use, whichever the person chose.
fn walk(window: &Rc<Window>, by: isize) -> Result<()> {
    let recent = app().settings.borrow().get(&settings::tabs::CTRL_TAB) == "recent";
    let (list, at) = match WALK.take() {
        Some(walk) if recent => walk,
        _ if recent => {
            let list = app().book.borrow().recent(&window.id);
            exec::spawn(PROGRAM, async {
                // Letting go of Ctrl is the choice, and no message tells of it when a page has the keyboard.
                while unsafe { GetAsyncKeyState(VK_CONTROL.0 as i32) } < 0 {
                    exec::sleep(Duration::from_millis(40)).await;
                }
                WALK.take();
            });
            (list, 0)
        }
        _ => {
            let book = app().book.borrow();
            let list: Vec<Id> = book.listed(&window.id).iter().map(|t| t.id.clone()).collect();
            let shown = book.window(&window.id).and_then(|w| w.shown());
            let at = list.iter().position(|t| Some(t) == shown).unwrap_or(0);
            (list, at)
        }
    };
    if list.is_empty() {
        return Ok(());
    }
    let next = (at as isize + by).rem_euclid(list.len() as isize) as usize;
    let tab = list[next].clone();
    if recent {
        WALK.set(Some((list, next)));
    }
    app().tabs(&window.id, &TabsCmd::Activate { tab }).map(|_| ())
}

/// The place one further along among the tabs of the same kind.
fn beside(window: &str, tab: &str, right: bool) -> Option<Place> {
    let book = app().book.borrow();
    let all = book.listed(window);
    let me = book.tab(tab)?;
    let same: Vec<&Id> = all.iter().filter(|t| t.pinned == me.pinned && t.folder == me.folder).map(|t| &t.id).collect();
    let at = same.iter().position(|t| *t == tab)?;
    let before = if right { same.get(at + 1).map(|_| same.get(at + 2)) } else { at.checked_sub(1).map(|i| same.get(i)) }?;
    Some(Place { before: before.map(|t| t.to_string()), folder: me.folder.clone(), pinned: me.pinned, ..Default::default() })
}

fn pick_file(window: &Window) -> Result<Option<String>> {
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(dialog.GetOptions()? | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM)?;
        // An error here is the person changing their mind.
        if dialog.Show(Some(window.handle)).is_err() {
            return Ok(None);
        }
        let name = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = name.to_string();
        CoTaskMemFree(Some(name.0 as _));
        Ok(Some(start::file_address(&path?).context("That file is gone")?))
    }
}

/// The back and forward buttons of a mouse, over the interface. Over a page the engine does it.
pub fn side_button(window: &Window, back: bool) {
    let Some(tab) = app().active_tab(&window.id).filter(|t| app().life(t) != Some(Life::Unloaded)) else { return };
    if let Err(error) = app().tabs(&window.id, &if back { TabsCmd::Back { tab } } else { TabsCmd::Forward { tab } }) {
        log::error("the mouse's back and forward buttons", &error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_goes_through_the_known_steps() {
        assert_eq!(next_zoom(1.0, 1), 1.1);
        assert_eq!(next_zoom(1.0, -1), 0.9);
        // A size between two steps, as the wheel leaves it.
        assert_eq!(next_zoom(1.05, 1), 1.1);
        assert_eq!(next_zoom(5.0, 1), 5.0);
        assert_eq!(next_zoom(0.25, -1), 0.25);
        assert_eq!(next_zoom(3.0, 0), 1.0);
    }
}

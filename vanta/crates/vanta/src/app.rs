//! Spike: one window, one tab.
use crate::{exec, interface, log, pages::{self, Page}, view::Engine, window::{self, Window}};
use anyhow::Result;
use serde_json::{Value, json};
use std::{cell::{Cell, OnceCell, RefCell}, process::ExitCode, rc::Rc};
use vanta_core::api::{tabs::{Tab, TabsState}, window::Boot};
use crate::route::Target;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::{Foundation::*, System::Ole::OleInitialize, UI::WindowsAndMessaging::*};
use windows::core::w;

pub struct App { engine: RefCell<Option<Engine>>, page: RefCell<Option<Rc<Page>>>, tab: RefCell<Tab>, log: RefCell<Vec<String>>, closing: Cell<bool> }
thread_local! { static APP: OnceCell<&'static App> = const { OnceCell::new() }; }
pub fn app() -> &'static App { APP.with(|a| *a.get().expect("the program has started")) }

unsafe extern "system" fn hidden(window: HWND, kind: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    exec::message(kind, w).unwrap_or_else(|| unsafe { DefWindowProcW(window, kind, w, l) })
}

pub fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let folder = std::path::PathBuf::from(&args[1]);
    let url = args[2].clone();
    _ = std::fs::create_dir_all(&folder);
    log::start(&folder);
    unsafe { OleInitialize(None) }.expect("ole");
    exec::start(w!("VANTA"), w!("VANTA"), Some(hidden)).expect("exec");
    let tab = Tab { id: "t1".into(), window: "w1".into(), space: "s1".into(), url: url.clone(), title: "Page".into(), zoom: 1.0, ..Default::default() };
    APP.with(|a| _ = a.set(Box::leak(Box::new(App { engine: RefCell::default(), page: RefCell::default(), tab: RefCell::new(tab), log: RefCell::default(), closing: Cell::default() }))));
    let window = Window::open("w1".into(), false, None, true).expect("window");
    crate::qa::start();
    exec::spawn(exec::PROGRAM, async move {
        let work = async {
            let engine = Engine::start(&folder.join("Engine")).await?;
            log::line(&format!("engine {}", engine.version()));
            *app().engine.borrow_mut() = Some(engine);
            interface::open(&window).await?;
            let page = pages::open("t1", &window, &url).await?;
            *app().page.borrow_mut() = Some(page);
            window.arrange()
        };
        let work: Result<()> = work.await;
        if let Err(e) = work { log::error("starting", &e); }
    });
    exec::run_loop();
    ExitCode::SUCCESS
}

impl App {
    pub fn note(&self, text: String) { self.log.borrow_mut().push(text) }
    pub fn engine(&self) -> Option<Engine> { self.engine.borrow().clone() }
    pub fn page(&self, tab: &str) -> Option<Rc<Page>> { self.page.borrow().clone().filter(|p| p.tab == tab) }
    pub fn active_page(&self, _: &Window) -> Option<Rc<Page>> { self.page.borrow().clone() }
    pub fn window_moved(&self, _: &Window) {}
    pub fn window_activated(&self, _: &Rc<Window>) {}
    pub fn close_window(&self, window: &Rc<Window>) { let w = window.clone(); self.quit(); exec::spawn(exec::PROGRAM, async move { w.destroy(); }); }
    pub fn save_now(&self) {}
    pub fn side_button(&self, _: &Window, back: bool) { self.note(format!("side {back}")); }
    pub fn focus_moved(&self, _: &Window, to: &Target) { self.note(format!("focus {to:?}")); }
    pub fn key(&self, _: &Rc<Window>, from: &Target, args: &ICoreWebView2AcceleratorKeyPressedEventArgs) -> Result<bool> {
        let mut key = 0; unsafe { args.VirtualKey(&mut key)? }; self.note(format!("key {key} from {from:?}")); Ok(false)
    }
    pub fn process_failed(&self, kind: COREWEBVIEW2_PROCESS_FAILED_KIND, _: Option<&str>) { self.note(format!("failed {kind:?}")); }
    pub fn reopen_interface(&self, _: &Rc<Window>) {}
    pub fn new_window(&self, _: bool, _: Option<String>) -> Result<()> { Ok(()) }
    pub fn toggle_fullscreen(&self, window: &Rc<Window>) -> Result<()> { window.set_fullscreen(Some(!window.fullscreen.get()), None) }
    pub fn boot(&self, window: &Window) -> Boot {
        window.ready.set(true);
        let tabs = TabsState { tabs: vec![self.tab.borrow().clone()], folders: vec![], splits: vec![], space: "s1".into(), active: Some("t1".into()) };
        Boot { version: env!("CARGO_PKG_VERSION").into(), engine: self.engine().map(|e| e.version()).unwrap_or_default(), first_run: false, window: window.state(), tabs, spaces: vec![], settings: Default::default() }
    }
    pub fn quit(&self) { self.closing.set(true); exec::spawn(exec::PROGRAM, async { exec::sleep(std::time::Duration::from_millis(300)).await; unsafe { PostQuitMessage(0) } }); }
    pub fn report(&self) -> Value {
        json!({ "windows": window::all().iter().map(|w| json!({ "handle": w.handle.0 as isize, "state": w.state(), "layout": format!("{:?}", w.layout.borrow()), "size": [w.size().w, w.size().h], "scale": w.scale() })).collect::<Vec<_>>(), "log": *self.log.borrow() })
    }
}

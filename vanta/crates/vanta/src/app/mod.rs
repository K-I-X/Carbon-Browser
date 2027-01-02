//! The program: what it knows, and everything that connects the tab book to windows and pages.
use crate::{
    com::wide,
    downloads::{self, Downloads},
    exec::{self, PROGRAM},
    interface, log, notify,
    pages::{self, NewWindow, Page},
    trail::Way,
    search::{self, Search},
    start::{self, Asked, Instance},
    thumbs,
    view::{Engine, Profile},
    watch,
    window::{self, Spot, Window},
};
use anyhow::{Context, Result};
use std::{
    cell::{Cell, OnceCell, RefCell},
    collections::HashMap,
    path::PathBuf,
    process::ExitCode,
    rc::Rc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use vanta_core::{
    address::is_drawn,
    api::{
        Id, Millis,
        tabs::{Life, Place, Tab, TabsCmd, Trouble},
        window::Boot,
    },
    keys::Keymap,
    settings::{self, Settings},
    store::{self, Store},
    tabs::{Ask, Book, Changes, GHOST, Open, PageDo, Policy},
};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::{
    Foundation::*,
    System::{
        Ole::OleInitialize,
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
        Threading::{GetCurrentProcess, TerminateProcess},
    },
    UI::{Input::Pointer::EnableMouseInPointer, WindowsAndMessaging::*},
};

/// How often unused tabs are looked at.
const LOOK: Duration = Duration::from_secs(20);
/// Changes are written together this long after the first of them.
const SAVE: Duration = Duration::from_millis(400);

mod book;
mod care;
mod opening;
mod views;

pub struct App {
    pub folder: PathBuf,
    engine: RefCell<Option<Engine>>,
    pub book: RefCell<Book>,
    pub settings: RefCell<Settings>,
    pub keymap: RefCell<Keymap>,
    store: Store,
    pages: RefCell<HashMap<Id, Rc<Page>>>,
    /// Pages being made, and what to do to them once they are there. The number tells two attempts for one tab apart.
    making: RefCell<HashMap<Id, (u64, Vec<PageDo>)>>,
    /// Sites' icons by their address in the interface. A Ghost window's are only here.
    icons: RefCell<HashMap<String, Rc<[u8]>>>,
    /// Tabs that somebody sent to an address, and whether it was typed: their next page is a visit.
    pub arrivals: RefCell<HashMap<Id, bool>>,
    pub downloads: Downloads,
    pub search: Search,
    /// The last picture of each tab's page.
    pictures: RefCell<HashMap<Id, Rc<[u8]>>>,
    /// The address of each unloaded tab, and how far down its page was.
    // shortcut: known until VANTA ends, keep it with the session when people miss it after a restart
    pub places: RefCell<HashMap<Id, (String, [f64; 2])>>,
    /// Where tabs without a page have been.
    pub ways: RefCell<HashMap<Id, Way>>,
    /// When the computer last woke up while VANTA was running.
    woke: Cell<f64>,
    /// The engine profile of the Ghost windows that are open.
    ghost: RefCell<Option<Profile>>,
    /// The engine's side of it, to delete it with.
    ghost_data: RefCell<Option<ICoreWebView2Profile8>>,
    /// Where the next new window goes, when the person or a page said so.
    next_spot: Cell<Option<Spot>>,
    /// The window used last.
    front: RefCell<Id>,
    first: bool,
    /// The last time ended in a crash. Told once.
    crashed: Cell<bool>,
    quitting: Cell<bool>,
    saving: Cell<bool>,
    /// When the engine broke down, to stop trying when it can't work.
    breakdowns: RefCell<Vec<Instant>>,
    /// Milliseconds from the start of the process to the first interface and the first page on the screen.
    first_interface: Cell<Option<f64>>,
    first_page: Cell<Option<f64>>,
}

thread_local! {
    static APP: OnceCell<&'static App> = const { OnceCell::new() };
}

/// The program. Only on the window thread.
#[allow(clippy::expect_used)]
pub fn app() -> &'static App {
    APP.with(|a| *a.get().expect("the program has started"))
}

pub fn now() -> Millis {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as f64
}

unsafe extern "system" fn hidden(window: HWND, kind: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if let Some(done) = exec::message(kind, w) {
        return done;
    }
    match kind {
        watch::PING => watch::answer(),
        notify::CLICKED => notify::message(w, l),
        WM_COPYDATA => {
            let Some(asked) = start::handed(l).filter(|_| APP.with(|a| a.get().is_some_and(|a| !a.quitting.get()))) else {
                return LRESULT(0);
            };
            exec::spawn(PROGRAM, async move { app().open_asked(asked) });
            return LRESULT(1);
        }
        _ => return unsafe { DefWindowProcW(window, kind, w, l) },
    }
    LRESULT(0)
}

pub fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            log::error("starting", &error);
            window::alert(None, &format!("VANTA couldn't start.\n\n{error:#}"));
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let arguments = start::read(std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()));
    let folder = arguments.folder.or_else(start::usual_folder).context("Windows has no folder for VANTA's data")?;
    std::fs::create_dir_all(&folder).with_context(|| format!("{} can't be made", folder.display()))?;
    let folder = std::path::absolute(folder)?;
    log::start(&folder);
    let asked = arguments.asked;
    let (_held, name) = match start::only(&folder, &asked)? {
        Instance::First { held, name } => (held, name),
        Instance::Handed => return Ok(()),
        Instance::Stuck => anyhow::bail!("VANTA is already running but doesn't answer. End it in Task Manager and try again."),
    };

    unsafe {
        OleInitialize(None).context("Windows' component system didn't start")?;
        // Touch and pen arrive as pointers of their own; the mouse stays the mouse.
        _ = EnableMouseInPointer(false);
    }
    let title = wide(&name);
    let hidden = exec::start(start::HIDDEN, title.ptr(), Some(hidden))?;
    watch::start(hidden);

    let (store, opened) = Store::open(&folder.join("vanta.db")).context("VANTA can't open its data")?;
    if let Some(trouble) = &opened.trouble {
        log::line(&format!("the data: {trouble}"));
    }
    let (values, saved, searching) = store
        .wait(|db| Ok((store::settings::load(db)?, store::session::load(db)?, store::search::load(db)?)))
        .context("VANTA can't read its data")?;
    for problem in &saved.problems {
        log::line(&format!("a saved row was left out: {problem}"));
    }
    let settings = Settings::load(values);
    for ignored in &settings.ignored {
        log::line(&format!("a setting was left alone: {ignored}"));
    }
    let app: &'static App = Box::leak(Box::new(App {
        folder,
        engine: RefCell::default(),
        book: RefCell::new(Book::restore(saved, now())),
        keymap: RefCell::new(Keymap::from(&settings)),
        settings: RefCell::new(settings),
        store,
        pages: RefCell::default(),
        making: RefCell::default(),
        icons: RefCell::default(),
        arrivals: RefCell::default(),
        downloads: Downloads::default(),
        search: Search::load(searching),
        pictures: RefCell::default(),
        places: RefCell::default(),
        ways: RefCell::default(),
        woke: Cell::default(),
        ghost: RefCell::default(),
        ghost_data: RefCell::default(),
        next_spot: Cell::default(),
        front: RefCell::default(),
        first: opened.first,
        crashed: Cell::new(opened.crashed),
        quitting: Cell::default(),
        saving: Cell::default(),
        breakdowns: RefCell::default(),
        first_interface: Cell::default(),
        first_page: Cell::default(),
    }));
    APP.with(|a| _ = a.set(app));
    #[cfg(feature = "qa")]
    crate::qa::start();

    app.first_windows(asked);
    if let Some(trouble) = opened.trouble {
        window::alert(None, &trouble);
    }
    exec::spawn(PROGRAM, app.start_engine());
    exec::spawn(PROGRAM, app.look_after_tabs());
    exec::run_loop();
    // Everything is saved and closed. Taking the program apart piece by piece could only go wrong.
    unsafe { _ = TerminateProcess(GetCurrentProcess(), 0) };
    Ok(())
}

impl App {
    fn first_windows(&'static self, asked: Asked) {
        let (how, pages) = {
            let s = self.settings.borrow();
            (s.get(&settings::startup::OPEN), s.get(&settings::startup::PAGES))
        };
        if asked.ghost {
            // The ordinary windows stay as they were saved, for the next ordinary start.
            return self.open_asked(asked);
        }
        if how != "continue" {
            let changes = self.book.borrow_mut().set_session_aside(now());
            self.apply(changes);
        }
        self.show_saved_windows();
        let mut open = asked.open;
        if how == "pages" {
            open.splice(0..0, pages);
        }
        if window::all().is_empty() || !open.is_empty() {
            self.open_asked(Asked { open, ghost: false });
        }
    }

    /// Opens every ordinary window of the book that has none on the screen. True when there was one.
    fn show_saved_windows(&'static self) -> bool {
        let (waiting, changes) = {
            let mut book = self.book.borrow_mut();
            let waiting: Vec<Id> = book.windows().iter().filter(|w| !w.ghost && window::by_id(&w.id).is_none()).map(|w| w.id.clone()).collect();
            let changes = if waiting.is_empty() { Changes::default() } else { book.begin(now()) };
            (waiting, changes)
        };
        for id in &waiting {
            self.show_window(id);
        }
        self.apply(changes);
        for id in &waiting {
            if self.active_tab(id).is_none() {
                self.new_tab(id);
            }
        }
        !waiting.is_empty()
    }

    pub(super) async fn start_engine(&'static self) {
        log::phase("asks for the engine");
        match Engine::start(&self.folder.join("Engine")).await {
            Ok(engine) => {
                log::phase("has the engine");
                *self.engine.borrow_mut() = Some(engine);
                for window in window::all() {
                    self.open_interface(&window);
                }
                self.make_missing_pages();
            }
            Err(error) => {
                log::error("starting the browser engine", &error);
                start::explain_engine(&error);
                self.quit();
            }
        }
    }

    fn open_interface(&'static self, window: &Rc<Window>) {
        if self.engine.borrow().is_none() {
            return;
        }
        let inner = window.clone();
        window.spawn("opening the interface", async move { interface::open(&inner).await });
    }

    /// The interface of this window broke and the engine is fine.
    pub fn reopen_interface(&'static self, window: &Rc<Window>) {
        window.forget_interface();
        self.open_interface(window);
    }

    /// Pages for the tabs that should have one: at the start, and after the engine broke down.
    pub(super) fn make_missing_pages(&'static self) {
        let missing: Vec<(Id, String)> = {
            let book = self.book.borrow();
            let (pages, making) = (self.pages.borrow(), self.making.borrow());
            let wants = |t: &&Tab| t.life != Life::Unloaded && !is_drawn(&t.url);
            book.tabs()
                .filter(wants)
                .filter(|t| !pages.contains_key(&t.id) && !making.contains_key(&t.id))
                .map(|t| (t.id.clone(), t.url.clone()))
                .collect()
        };
        for (tab, url) in missing {
            self.make_page(&tab, url, None);
        }
    }

    /// Links and files from the command line, from Windows or from a second start.
    pub fn open_asked(&'static self, asked: Asked) {
        let window = if asked.ghost {
            Some(self.new_window(true))
        } else {
            let front = self.front.borrow().clone();
            let ordinary = || window::all().into_iter().filter(|w| !w.ghost);
            let there = ordinary().find(|w| w.id == front).or_else(|| ordinary().next());
            // Started again without anything to open: one more window, as every browser does.
            there.filter(|_| !asked.open.is_empty())
        };
        let window = window.or_else(|| {
            if self.show_saved_windows() {
                window::all().into_iter().find(|w| !w.ghost)
            } else {
                Some(self.new_window(false))
            }
        });
        let Some(window) = window else { return };
        // Nobody has seen this window yet, and the empty tab it ended with the last time would only be in the way.
        let unseen = !asked.open.is_empty() && window.interface.borrow().is_none();
        let empty = self.active_tab(&window.id).filter(|t| unseen && self.book.borrow().tab(t).is_some_and(|t| t.url == "vanta://newtab"));
        for text in asked.open {
            let url = Some(start::file_address(&text).unwrap_or(text));
            if let Err(error) = self.tabs(&window.id, &TabsCmd::Open { url, background: false, place: None }) {
                log::error("opening what was asked for", &error);
            }
        }
        if let Some(tab) = empty
            && let Err(error) = self.tabs(&window.id, &TabsCmd::Close { tabs: vec![tab] })
        {
            log::error("closing an empty tab", &error);
        }
        if self.active_tab(&window.id).is_none() {
            self.new_tab(&window.id);
        }
        window.bring_forward();
    }
}

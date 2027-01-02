//! Web pages: one view per tab that is awake or asleep, and everything a page says about itself.
use crate::{
    app::app,
    areas,
    com::{flag, text, wide},
    downloads,
    exec::{self, Sender},
    input, interface, log, on, page_menu, search,
    trail::Trail,
    view::*,
    wait,
    window::{self, Window},
};
use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    cell::{Cell, OnceCell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
    time::Duration,
};
use vanta_core::{
    address,
    api::{
        Id, Request,
        find::InPage,
        tabs::{Life, Security, Stage, Trouble},
    },
    route::Target,
    settings::privacy,
    store,
    tabs::{Facts, Open, PageDo},
};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::{Foundation::HWND, System::Com::IStream};
use windows::core::Interface;

const SCRIPT: &str = include_str!("page.js");
/// Once more when the pictures have their sizes, unless the person scrolls meanwhile.
const BACK_DOWN: &str = r#"(left, top) => {
    const go = () => scrollTo({ left, top, behavior: "instant" }), own = new AbortController();
    go();
    if (document.readyState === "complete") return;
    for (const event of ["wheel", "keydown", "pointerdown"]) addEventListener(event, () => own.abort(), { signal: own.signal, capture: true, passive: true });
    addEventListener("load", () => (go(), own.abort()), { signal: own.signal, once: true });
}"#;

pub struct Page {
    pub tab: Id,
    pub view: Rc<View>,
    pub profile: Profile,
    /// The window the engine places its own pop-ups by.
    parent: Cell<isize>,
    /// What each frame says it is doing; the page itself is frame 0.
    said: RefCell<HashMap<u32, Said>>,
    /// Somebody waits for the page to agree to being closed.
    leaving: RefCell<Option<Sender<()>>>,
    /// The engine's search for words on the page, once it was used.
    finder: OnceCell<ICoreWebView2Find>,
    /// Words are being looked for. A new document ends it.
    finding: Cell<bool>,
    /// Where VANTA itself sends the page, when that is VANTA Search.
    sent: RefCell<Option<String>>,
    /// The page of VANTA Search that is coming, and may come.
    search: RefCell<Option<String>>,
    /// What VANTA Search is finding for it.
    pub live: RefCell<Option<Rc<search::Live>>>,
    /// The page that is coming is a new one, not one from before or the same again.
    fresh: Cell<bool>,
    /// It is one from before, by Back or Forward.
    pub returning: Cell<bool>,
    /// The last address in the history, so one page isn't there twice.
    visit: RefCell<String>,
    /// What the engine last said about the connection.
    connection: RefCell<String>,
    /// Its `https` was VANTA's guess, so `http` may be tried once.
    pub guessed: Cell<bool>,
    /// What it shows now is the engine's own page about what went wrong.
    pub failed: Cell<bool>,
    /// It has shown something, so "about:blank" is no longer just the empty start.
    begun: Cell<bool>,
    /// Where the tab has been.
    pub trail: Trail,
    /// The tab whose page opened it, and may still hold on to it.
    from: Option<Id>,
    /// Something in it wants the whole screen, a video for example.
    pub full: Cell<bool>,
    /// How far down it was when it was last asked what it is doing.
    pub scrolled: Cell<[f64; 2]>,
    /// The shortcut that waits for what the page does with its key.
    pub asked_key: RefCell<Option<(u32, Sender<bool>)>>,
}

/// A message of `page.js`. Anything else a page posts is not for VANTA.
#[derive(Deserialize)]
#[serde(tag = "vanta", rename_all = "lowercase")]
enum Heard {
    Page(Said),
    Key { key: u32, used: bool },
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
struct Said {
    camera: bool,
    microphone: bool,
    call: bool,
    media: bool,
    typed: bool,
    floating: bool,
    notify: bool,
    pdf: bool,
    color: Option<String>,
}

/// A page that another page opens: its view must be handed to the engine before anything loads in it.
pub struct NewWindow {
    from: Id,
    args: ICoreWebView2NewWindowRequestedEventArgs,
    deferral: ICoreWebView2Deferral,
}

impl Drop for NewWindow {
    fn drop(&mut self) {
        unsafe {
            // Without a view of ours the engine would open a bare window of its own.
            _ = self.args.SetHandled(true);
            _ = self.deferral.Complete();
        }
    }
}

pub const SEARCH: &str = "vanta://search/";

/// Opens the page of a tab that should have one. `address` is loaded, unless the page belongs to another page's call.
pub async fn open(tab: &str, window: HWND, profile: Profile, address: &str, by: Option<NewWindow>) -> Result<Rc<Page>> {
    let engine = app().engine().context("The browser engine isn't running")?;
    let view = Rc::new(View::new(&engine, window, &profile, false).await?);
    unsafe {
        let settings: ICoreWebView2Settings8 = view.core.Settings()?.cast()?;
        settings.SetAreHostObjectsAllowed(false)?;
    }
    let page = Rc::new(Page {
        tab: tab.into(),
        view: view.clone(),
        profile,
        parent: Cell::new(window.0 as isize),
        said: RefCell::default(),
        leaving: RefCell::default(),
        finder: OnceCell::new(),
        finding: Cell::default(),
        sent: RefCell::default(),
        search: RefCell::default(),
        live: RefCell::default(),
        fresh: Cell::default(),
        returning: Cell::default(),
        visit: RefCell::default(),
        connection: RefCell::default(),
        guessed: Cell::default(),
        failed: Cell::default(),
        begun: Cell::new(by.is_some()),
        asked_key: RefCell::default(),
        trail: Trail::new(app().ways.borrow_mut().remove(tab), address),
        from: by.as_ref().map(|new| new.from.clone()),
        full: Cell::default(),
        scrolled: Cell::default(),
    });
    listen(&page)?;
    page.follow_forms()?;
    downloads::follow_folder(&page.view)?;
    if let Some(at) = window::find(window) {
        view.scale(at.screen_scale())?;
    }
    view.show(false)?;
    if page.profile.private {
        app().keep_ghost(unsafe { view.core.Profile()?.cast()? });
    }
    let script = wide(SCRIPT);
    wait!(AddScriptToExecuteOnDocumentCreatedCompletedHandler, |done| {
        view.core.AddScriptToExecuteOnDocumentCreated(script.ptr(), &done)
    })?;
    view.devtools("Security.enable", json!({})).await?;
    if let Some(new) = &by {
        unsafe { new.args.SetNewWindow(&view.core)? };
    }
    // Filters of requests come after that: one from before may never be asked. This one is for what documents and their own
    // workers ask VANTA for; the map has one.
    unsafe {
        view.core.AddWebResourceRequestedFilterWithRequestSourceKinds(
            windows::core::w!("vanta:*"),
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_DOCUMENT,
        )?;
    }
    // The engine goes on with the page of another one when `by` is dropped.
    if by.is_none() {
        page.go(address)?;
    }
    Ok(page)
}

impl Page {
    /// Whether the engine keeps passwords and what is typed into forms. In a Ghost window it never does.
    pub fn follow_forms(&self) -> Result<()> {
        let (passwords, forms) = {
            let settings = app().settings.borrow();
            (settings.get(&privacy::PASSWORDS), settings.get(&privacy::FORMS))
        };
        let keeps = !self.profile.private;
        unsafe {
            let settings: ICoreWebView2Settings8 = self.view.core.Settings()?.cast()?;
            settings.SetIsPasswordAutosaveEnabled(keeps && passwords)?;
            settings.SetIsGeneralAutofillEnabled(keeps && forms)?;
        }
        Ok(())
    }

    pub async fn leave_full_screen(&self) -> Result<()> {
        if self.full.get() && !self.view.is_closed() {
            self.view.eval_apart("document.exitFullscreen().catch(() => 0)", false).await?;
        }
        Ok(())
    }

    /// It never showed anything, not even what the page that opened it may have written there.
    fn is_blank(&self) -> bool {
        let nothing = |said: &str| matches!(said, "" | "about:blank");
        nothing(&self.view.source()) && nothing(&text(|t| unsafe { self.view.core.DocumentTitle(t) }))
    }

    pub fn is_in(&self, window: &Window) -> bool {
        self.parent.get() == window.handle.0 as isize
    }

    pub fn window(&self) -> Option<Rc<Window>> {
        app().window_of(&self.tab)
    }

    /// The tab is in another window now.
    pub fn move_to(&self, window: &Window) -> Result<()> {
        let before = self.parent.replace(window.handle.0 as isize);
        if before != window.handle.0 as isize {
            // The compositor refuses a page that is still drawn in another window.
            if let Some(before) = window::find(HWND(before as _)) {
                before.arrange()?;
            }
            unsafe { self.view.controller.SetParentWindow(window.handle)? };
        }
        Ok(())
    }

    /// Everything but `Load` and `Unload`, which are the app's.
    pub fn perform(self: &Rc<Self>, step: PageDo) -> Result<()> {
        let core = &self.view.core;
        unsafe {
            match step {
                PageDo::Load(url) | PageDo::Go(url) => self.go(&url)?,
                PageDo::Back => self.step(true)?,
                PageDo::Forward => self.step(false)?,
                PageDo::Reload { hard: false } => core.Reload()?,
                PageDo::Reload { hard: true } => {
                    let page = self.clone();
                    exec::spawn(exec::PROGRAM, async move {
                        if let Err(error) = page.view.devtools("Page.reload", json!({ "ignoreCache": true })).await {
                            log::error("reloading a page", &error);
                        }
                    });
                }
                PageDo::Stop => core.Stop()?,
                PageDo::Mute(on) => core.SetIsMuted(on)?,
                PageDo::Zoom(zoom) => self.view.controller.SetZoomFactor(zoom)?,
                PageDo::Wake => core.Resume()?,
                PageDo::Sleep => self.sleep(),
                PageDo::Unload => {}
            }
        }
        Ok(())
    }

    pub fn go(&self, url: &str) -> Result<()> {
        *self.sent.borrow_mut() = address::search_page(url);
        self.view.navigate(url)
    }

    /// It is showing VANTA Search now.
    pub fn searches(&self) -> bool {
        address::search_page(&self.view.source()).is_some()
    }

    /// Whether it may go to this `vanta:` address: when VANTA sends it there, from the search page itself, and back to where
    /// it was. A website can't.
    fn may_search(&self, url: &str, kind: COREWEBVIEW2_NAVIGATION_KIND) -> bool {
        let Some(url) = address::search_page(url) else { return false };
        self.sent.borrow_mut().take_if(|sent| *sent == url).is_some()
            || kind != COREWEBVIEW2_NAVIGATION_KIND_NEW_DOCUMENT
            || self.searches()
    }

    fn sleep(self: &Rc<Self>) {
        let page = self.clone();
        exec::spawn(exec::PROGRAM, async move {
            let core = page.view.core.clone();
            // A page on the screen can't sleep.
            let slept = wait!(TrySuspendCompletedHandler, |done| core.TrySuspend(&done)).unwrap_or(false);
            let wanted = app().life(&page.tab) == Some(Life::Asleep);
            if slept && !wanted {
                _ = unsafe { core.Resume() };
            } else if !slept && wanted {
                app().update(&page.tab, |t| t.life = Life::Awake);
            }
        });
    }

    /// Asks the page to close, as its own "Leave site?" question wants it. True when it agreed within a second; later
    /// agreement closes the tab by itself. A page that doesn't answer at all hangs or is already asking, and then the
    /// person who closes it means it.
    pub async fn may_close(self: &Rc<Self>) -> bool {
        // One that sleeps can't be asked.
        _ = unsafe { self.view.core.Resume() };
        let answers = exec::within(Duration::from_secs(1), self.view.eval("0")).await;
        if !matches!(answers, Some(Ok(_))) {
            return true;
        }
        let (sender, agreed) = exec::answer();
        *self.leaving.borrow_mut() = Some(sender);
        if self.view.devtools("Page.close", json!({})).await.is_err() {
            return true;
        }
        let soon = matches!(exec::within(Duration::from_secs(1), agreed).await, Some(Ok(())));
        // From now on nobody waits for it.
        self.leaving.take();
        soon
    }

    /// What it is doing, for the rules about sleeping.
    pub async fn facts(&self) -> Facts {
        // What frames said stays true until they say something else, as long as the page still runs at all.
        let answer = exec::within(Duration::from_secs(1), self.view.eval("[scrollX, scrollY]")).await;
        let answers = matches!(answer, Some(Ok(_)));
        if let Some(Ok(Ok(scrolled))) = answer.map(|said| said.map(serde_json::from_value)) {
            self.scrolled.set(scrolled);
        }
        if answers && let Err(error) = self.look_back().await {
            log::error("asking where a tab has been", &error);
        }
        let mut tied = self.holds_opener().await;
        for page in app().all_pages().iter().filter(|p| p.from.as_ref() == Some(&self.tab)) {
            tied = tied || page.holds_opener().await;
        }
        let said = self.said.borrow();
        let any = |is: fn(&Said) -> bool| said.values().any(is);
        Facts {
            playing: any(|s| s.media) || flag(|f| unsafe { self.view.core.IsDocumentPlayingAudio(f) }),
            call: any(|s| s.call || s.camera || s.microphone),
            typed: any(|s| s.typed),
            downloading: self.downloading(),
            floating: any(|s| s.floating),
            notifies: any(|s| s.notify),
            pdf: any(|s| s.pdf),
            tied,
            unsure: !answers,
            ..Default::default()
        }
    }

    /// Its page can still reach the page that opened it, which is open.
    async fn holds_opener(&self) -> bool {
        let open = self.from.as_ref().is_some_and(|from| app().page(from).is_some());
        open && !matches!(exec::within(Duration::from_secs(1), self.view.eval("!!window.opener")).await, Some(Ok(serde_json::Value::Bool(false))))
    }

    pub fn downloading(&self) -> bool {
        app().downloads.from(self)
    }

    /// Marks the words everywhere on the page and goes to the first place.
    pub async fn find(self: &Rc<Self>, words: &str, match_case: bool, whole_word: bool) -> Result<()> {
        if words.is_empty() {
            return self.stop_finding();
        }
        const OLD: &str = "Windows' browser engine is too old for this. Update “Microsoft Edge WebView2 Runtime”.";
        let engine = app().engine().context("The browser engine isn't running")?;
        let finder = match self.finder.get() {
            Some(finder) => finder.clone(),
            None => {
                let finder = unsafe { self.view.core.cast::<ICoreWebView2_28>().context(OLD)?.Find()? };
                let (events, me) = (&self.view.events, Rc::downgrade(self));
                let here = me.clone();
                on!(events, finder, add_MatchCountChanged, remove_MatchCountChanged, FindMatchCountChangedEventHandler, |_| {
                    here.upgrade().context("the page is closed")?.tell_found();
                });
                on!(events, finder, add_ActiveMatchIndexChanged, remove_ActiveMatchIndexChanged, FindActiveMatchIndexChangedEventHandler, |_| {
                    me.upgrade().context("the page is closed")?.tell_found();
                });
                _ = self.finder.set(finder.clone());
                finder
            }
        };
        let words = wide(words);
        let options = unsafe {
            let options = engine.environment.cast::<ICoreWebView2Environment15>().context(OLD)?.CreateFindOptions()?;
            options.SetFindTerm(words.ptr())?;
            options.SetIsCaseSensitive(match_case)?;
            options.SetShouldMatchWord(whole_word)?;
            options.SetShouldHighlightAllMatches(true)?;
            options.SetSuppressDefaultFindDialog(true)?;
            options
        };
        self.finding.set(true);
        // One that is replaced by the next letter may never answer.
        let begun = async { wait!(FindStartCompletedHandler -> (), |done| finder.Start(&options, &done)) };
        exec::within(Duration::from_secs(1), begun).await.unwrap_or(Ok(()))?;
        // The same number as before is an answer too.
        self.tell_found();
        Ok(())
    }

    /// To the next place, or the one before.
    pub fn find_on(&self, next: bool) -> Result<()> {
        let finder = self.finder.get().filter(|_| self.finding.get()).context("Nothing is being looked for on this page.")?;
        unsafe { if next { finder.FindNext()? } else { finder.FindPrevious()? } };
        Ok(())
    }

    pub fn stop_finding(&self) -> Result<()> {
        if let Some(finder) = self.finder.get().filter(|_| self.finding.replace(false)) {
            unsafe { finder.Stop()? };
            self.tell_found();
        }
        Ok(())
    }

    fn tell_found(&self) {
        let (mut count, mut at) = (0, 0);
        if let Some(finder) = self.finder.get().filter(|_| self.finding.get()) {
            _ = unsafe { finder.MatchCount(&mut count).and_then(|()| finder.ActiveMatchIndex(&mut at)) };
        }
        if let Some(window) = self.window() {
            window.send("find.state", &InPage { tab: self.tab.clone(), count: count.max(0) as u32, at: at.max(0) as u32 });
        }
    }

    /// It shows another address, which goes into the history once.
    fn arrived(&self, url: &str, typed: bool) {
        let key = address::page_key(url);
        if self.visit.replace(key.clone()) != key {
            app().visited(self, url.into(), typed);
        }
    }

    fn hear(&self, frame: u32, message: &str) {
        match serde_json::from_str(message) {
            Ok(Heard::Page(said)) => {
                let color = said.color.clone().filter(|c| is_color(c));
                self.said.borrow_mut().insert(frame, said);
                let (camera, microphone) = {
                    let said = self.said.borrow();
                    (said.values().any(|s| s.camera), said.values().any(|s| s.microphone))
                };
                app().update(&self.tab, |t| {
                    (t.camera, t.microphone) = (camera, microphone);
                    if frame == 0 {
                        t.color = color;
                    }
                });
            }
            Ok(Heard::Key { key, used }) => {
                let asked = self.asked_key.borrow_mut().take_if(|(asked, _)| *asked == key);
                if let Some((_, answer)) = asked {
                    answer.send(used);
                }
            }
            Err(_) => {}
        }
    }
}

fn is_color(text: &str) -> bool {
    text.len() == 7 && text.starts_with('#') && text[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// A name for people, from a page that may call itself anything.
fn title_of(title: &str) -> String {
    title.chars().filter(|c| !c.is_control()).take(300).collect()
}

fn listen(page: &Rc<Page>) -> Result<()> {
    let (events, core, tab) = (&page.view.events, &page.view.core, page.tab.clone());
    let here = || Rc::downgrade(page);
    // The listeners belong to the view, so they must not keep the page that owns it.
    fn still(page: &Weak<Page>) -> Result<Rc<Page>> {
        page.upgrade().context("the page is closed")
    }

    let me = here();
    on!(events, core, add_SourceChanged, remove_SourceChanged, SourceChangedEventHandler, |args| {
        let page = still(&me)?;
        let url = page.view.source();
        if args.is_some_and(|a| !flag(|f| unsafe { a.IsNewDocument(f) })) {
            page.arrived(&url, false);
        }
        if url != "about:blank" || page.begun.get() {
            page.begun.set(true);
            // The engine speaks about the connection before the address has changed.
            let security = security_of(&url, &page.connection.borrow());
            app().update(&page.tab, |t| (t.url, t.security) = (url, security));
        }
    });
    let me = here();
    on!(events, core, add_DocumentTitleChanged, remove_DocumentTitleChanged, DocumentTitleChangedEventHandler, |_| {
        let page = still(&me)?;
        let title = title_of(&text(|t| unsafe { page.view.core.DocumentTitle(t) }));
        if page.begun.get() && !title.is_empty() {
            if !page.profile.private {
                let (url, title) = (page.view.source(), title.clone());
                app().keep("keeping a page's title", move |db| store::history::title(db, &url, &title));
            }
            app().update(&page.tab, |t| t.title = title);
        }
    });
    let me = here();
    on!(events, core, add_HistoryChanged, remove_HistoryChanged, HistoryChangedEventHandler, |_| {
        let page = still(&me)?;
        page.tell_steps();
    });
    let me = here();
    on!(events, core, add_NavigationStarting, remove_NavigationStarting, NavigationStartingEventHandler, |args| {
        let page = still(&me)?;
        let (mut kind, mut number) = (COREWEBVIEW2_NAVIGATION_KIND::default(), 0);
        if let Some(args) = args {
            unsafe { args.NavigationId(&mut number)? };
            unsafe { args.cast::<ICoreWebView2NavigationStartingEventArgs3>()?.NavigationKind(&mut kind)? };
            let url = text(|t| unsafe { args.Uri(t) });
            let sent = page.sent.borrow().is_some();
            if url.starts_with("vanta:") && !page.may_search(&url, kind) {
                unsafe { args.SetCancel(true)? };
                return Ok(());
            }
            *page.search.borrow_mut() = address::search_page(&url);
            // A `!` shortcut in the page's own field. What VANTA sends here has been looked at already.
            let typed = url.starts_with("vanta:") && !sent && kind == COREWEBVIEW2_NAVIGATION_KIND_NEW_DOCUMENT;
            if let Some(to) = typed.then(|| search::leaves(&page, &url)).flatten() {
                unsafe { args.SetCancel(true)? };
                exec::spawn(exec::PROGRAM, async move {
                    if let Err(error) = page.go(&to) {
                        log::error("following a shortcut", &error);
                    }
                });
                return Ok(());
            }
        }
        let step = page.step_begins(number);
        page.fresh.set(kind == COREWEBVIEW2_NAVIGATION_KIND_NEW_DOCUMENT && !step);
        page.returning.set(kind == COREWEBVIEW2_NAVIGATION_KIND_BACK_OR_FORWARD);
        app().update(&page.tab, |t| (t.loading, t.stage, t.trouble) = (true, Some(Stage::Asked), None));
    });
    on!(events, core, add_FrameNavigationStarting, remove_FrameNavigationStarting, NavigationStartingEventHandler, |args| {
        let Some(args) = args else { return Ok(()) };
        if text(|t| unsafe { args.Uri(t) }).starts_with("vanta:") {
            unsafe { args.SetCancel(true)? };
        }
    });
    let me = here();
    on!(events, core, add_WebResourceRequested, remove_WebResourceRequested, WebResourceRequestedEventHandler, |args| {
        let Some(args) = args else { return Ok(()) };
        let page = still(&me)?;
        let url = text(|t| unsafe { args.Request()?.Uri(t) });
        let mut context = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
        unsafe { args.ResourceContext(&mut context)? };
        let coming = page.search.borrow().clone();
        let document = context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT;
        let ours = if document {
            coming.is_some() && coming == address::search_page(&url)
        } else {
            coming.is_some() || page.searches()
        };
        // A website gets no answer at all, so it can't even tell that there is one.
        if ours {
            search::serve(&page, &args, &url, document)?;
        }
    });
    let me = here();
    on!(events, core, add_DOMContentLoaded, remove_DOMContentLoaded, DOMContentLoadedEventHandler, |_| {
        let page = still(&me)?;
        app().update(&page.tab, |t| t.stage = Some(Stage::Readable));
        let place = app().places.borrow_mut().remove(&page.tab);
        if let Some((_, [x, y])) = place.filter(|(url, _)| page.view.source() == *url) {
            exec::spawn(exec::PROGRAM, async move {
                if let Err(error) = page.view.eval_apart(&format!("({BACK_DOWN})({x}, {y})"), false).await {
                    log::error("scrolling to where a page was", &error);
                }
            });
        }
    });
    let me = here();
    on!(events, core, add_ContentLoading, remove_ContentLoading, ContentLoadingEventHandler, |args| {
        let page = still(&me)?;
        // A new document: what the old one was doing is over.
        page.said.borrow_mut().clear();
        search::arrived(&page);
        if page.finding.replace(false) {
            page.tell_found();
        }
        page.failed.set(args.as_ref().is_some_and(|a| flag(|f| unsafe { a.IsErrorPage(f) })));
        if let Some(args) = args {
            let mut number = 0;
            unsafe { args.NavigationId(&mut number)? };
            page.step_arrives(number);
        }
        app().first_page();
        app().update(&page.tab, |t| (t.stage, t.camera, t.microphone, t.color) = (Some(Stage::Answered), false, false, None));
        if page.fresh.take() && !page.failed.get() {
            let sent = app().arrivals.borrow_mut().remove(&page.tab);
            // The first page of a tab that nobody sent anywhere is the one it had the last time.
            let restored = sent.is_none() && page.visit.borrow().is_empty();
            if restored {
                *page.visit.borrow_mut() = address::page_key(&page.view.source());
            } else {
                page.arrived(&page.view.source(), sent == Some(true));
            }
        }
    });
    let me = here();
    on!(events, core, add_NavigationCompleted, remove_NavigationCompleted, NavigationCompletedEventHandler, |args| {
        let page = still(&me)?;
        let ok = args.as_ref().is_none_or(|a| flag(|f| unsafe { a.IsSuccess(f) }));
        let (mut why, mut answer, mut number) = (COREWEBVIEW2_WEB_ERROR_STATUS::default(), 0, 0);
        if let Some(args) = &args {
            unsafe {
                args.NavigationId(&mut number)?;
                args.WebErrorStatus(&mut why)?;
                args.cast::<ICoreWebView2NavigationCompletedEventArgs2>()?.HttpStatusCode(&mut answer)?;
            }
        }
        page.step_ends(number, ok);
        let guessed = page.guessed.replace(false);
        let unreachable = matches!(
            why,
            COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT
                | COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED
                | COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET
                | COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT
                | COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN
        );
        if !ok && guessed && unreachable && answer == 0
            && let Some(rest) = page.view.source().strip_prefix("https://")
        {
            let plain = format!("http://{rest}");
            exec::spawn(exec::PROGRAM, async move {
                if let Err(error) = page.view.navigate(&plain) {
                    log::error("trying http", &error);
                }
            });
            return Ok(());
        }
        // A website that answers, even with "not found", says itself what is wrong.
        let trouble = if page.failed.get() && answer == 0 { failure(why) } else { None };
        if trouble == Some(Trouble::Unreachable) {
            // Often the engine gives no reason here, not even for a refused connection. Its own page does.
            exec::spawn(exec::PROGRAM, async move {
                let said = page.view.eval_apart(r#"(document.body.innerText + document.documentElement.innerHTML).match(/\bERR_[A-Z_]+/)?.[0] ?? """#, false);
                let said = exec::within(Duration::from_secs(1), said).await.and_then(Result::ok);
                let said = said.as_ref().and_then(|s| s.as_str()).unwrap_or_default();
                log::line(&format!("a page couldn't be loaded: {said:?} ({})", why.0));
                if page.failed.get() {
                    app().update(&page.tab, |t| (t.loading, t.stage, t.trouble) = (false, Some(Stage::Complete), Some(named(said))));
                }
            });
            return Ok(());
        }
        let url = page.view.source();
        let security = security_of(&url, &page.connection.borrow());
        app().update(&page.tab, |t| {
            (t.loading, t.stage, t.trouble) = (false, Some(Stage::Complete), trouble);
            // An answer without a page, or a file, leaves what was there. Then the address must be that one's again.
            if !ok && page.begun.get() {
                (t.url, t.security) = (url, security);
            }
        });
    });
    let me = here();
    on!(events, core, add_FaviconChanged, remove_FaviconChanged, FaviconChangedEventHandler, |_| {
        let page = still(&me)?;
        exec::spawn(exec::PROGRAM, async move {
            if let Err(error) = take_icon(&page).await {
                log::error("reading a site's icon", &error);
            }
        });
    });
    let me = here();
    on!(
        events, core, add_IsDocumentPlayingAudioChanged, remove_IsDocumentPlayingAudioChanged,
        IsDocumentPlayingAudioChangedEventHandler, |_| {
            let page = still(&me)?;
            let on = flag(|f| unsafe { page.view.core.IsDocumentPlayingAudio(f) });
            app().update(&page.tab, |t| t.audible = on);
        }
    );
    let me = here();
    on!(events, page.view.controller, add_ZoomFactorChanged, remove_ZoomFactorChanged, ZoomFactorChangedEventHandler, |_| {
        let page = still(&me)?;
        let mut zoom = 1.0;
        unsafe { page.view.controller.ZoomFactor(&mut zoom)? };
        app().update(&page.tab, |t| t.zoom = zoom);
    });
    let me = here();
    on!(
        events, core, add_ContainsFullScreenElementChanged, remove_ContainsFullScreenElementChanged,
        ContainsFullScreenElementChangedEventHandler, |_| {
            let page = still(&me)?;
            page.full.set(flag(|f| unsafe { page.view.core.ContainsFullScreenElement(f) }));
            if let Some(window) = page.window() {
                // Resizing the window in the middle of the engine's own event would come back in here.
                let inner = window.clone();
                window.spawn("a page's full screen", async move { inner.full_screen_of(&page).await });
            }
        }
    );
    let me = here();
    on!(events, core, add_WindowCloseRequested, remove_WindowCloseRequested, WindowCloseRequestedEventHandler, |_| {
        let page = still(&me)?;
        match page.leaving.take() {
            Some(waiting) => waiting.send(()),
            None => app().close_now(vec![page.tab.clone()]),
        }
    });
    let me = here();
    on!(events, core, add_NewWindowRequested, remove_NewWindowRequested, NewWindowRequestedEventHandler, |args| {
        if let Some(args) = args {
            ask_new_window(&*still(&me)?, args)?;
        }
    });
    let id = tab.clone();
    on!(events, core, add_ProcessFailed, remove_ProcessFailed, ProcessFailedEventHandler, |args| {
        let Some(args) = args else { return Ok(()) };
        let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
        unsafe { args.ProcessFailedKind(&mut kind)? };
        app().process_failed(kind, Some(&id));
    });
    let me = here();
    on!(events, core, add_DownloadStarting, remove_DownloadStarting, DownloadStartingEventHandler, |args| {
        let Some(args) = args else { return Ok(()) };
        let page = still(&me)?;
        downloads::starting(Some(page.clone()), page.profile.private, args)?;
        if page.is_blank() {
            exec::spawn(exec::PROGRAM, async move { app().close_spent(&page.tab) });
        }
    });
    let me = here();
    on!(events, core, add_ContextMenuRequested, remove_ContextMenuRequested, ContextMenuRequestedEventHandler, |args| {
        let Some(args) = args else { return Ok(()) };
        page_menu::opening(&still(&me)?, &args)?;
    });
    let me = here();
    on!(events, core, add_WebMessageReceived, remove_WebMessageReceived, WebMessageReceivedEventHandler, |args| {
        let Some(args) = args else { return Ok(()) };
        let (page, message) = (still(&me)?, text(|t| unsafe { args.WebMessageAsJson(t) }));
        if address::search_page(&text(|t| unsafe { args.Source(t) })).is_some()
            && let Ok(request) = serde_json::from_str::<Request>(&message)
        {
            exec::spawn(exec::PROGRAM, async move {
                let (id, area) = (request.id, request.area.clone());
                let done = areas::search::run(&page, request).await;
                // By now another page may be there, and the answer isn't for it.
                if page.searches() {
                    interface::reply(&page.view, id, &area, done);
                }
            });
            return Ok(());
        }
        page.hear(0, &message);
    });
    let me = here();
    on!(events, core, add_FrameCreated, remove_FrameCreated, FrameCreatedEventHandler, |args| {
        let Some(args) = args else { return Ok(()) };
        follow_frame(&me, &unsafe { args.Frame()? })?;
    });
    // The engine's own word on whether the connection is safe, mixed content and bad certificates included.
    let security = unsafe { core.GetDevToolsProtocolEventReceiver(windows::core::w!("Security.visibleSecurityStateChanged"))? };
    let me = here();
    on!(
        events, security, add_DevToolsProtocolEventReceived, remove_DevToolsProtocolEventReceived,
        DevToolsProtocolEventReceivedEventHandler, |args| {
            let Some(args) = args else { return Ok(()) };
            let page = still(&me)?;
            let said: Value = serde_json::from_str(&text(|t| unsafe { args.ParameterObjectAsJson(t) }))?;
            let state = said["visibleSecurityState"]["securityState"].as_str().unwrap_or_default();
            let security = security_of(&page.view.source(), state);
            *page.connection.borrow_mut() = state.into();
            app().update(&page.tab, |t| t.security = security);
        }
    );
    let handle = page.clone();
    let page = Rc::downgrade(&handle);
    input::follow(&handle.view, Target::Page(tab), move || page.upgrade()?.window())
}

/// Hears what a frame says, and the frames in it. The listeners go with the frame, which goes with its page.
fn follow_frame(page: &Weak<Page>, frame: &ICoreWebView2Frame) -> Result<()> {
    let frame: ICoreWebView2Frame5 = frame.cast()?;
    let (mut id, mut token) = (0, 0);
    let (hears, leaves, inside) = (page.clone(), page.clone(), page.clone());
    unsafe {
        frame.FrameId(&mut id)?;
        let heard = webview2_com::FrameWebMessageReceivedEventHandler::create(Box::new(move |_, args| {
            if let (Some(args), Some(page)) = (args, hears.upgrade()) {
                page.hear(id, &text(|t| args.WebMessageAsJson(t)));
            }
            Ok(())
        }));
        frame.add_WebMessageReceived(&heard, &mut token)?;
        let gone = webview2_com::FrameDestroyedEventHandler::create(Box::new(move |_, _| {
            if let Some(page) = leaves.upgrade() {
                page.said.borrow_mut().remove(&id);
            }
            Ok(())
        }));
        frame.add_Destroyed(&gone, &mut token)?;
        // An engine from before 2025 doesn't tell of them.
        if let Ok(frame) = frame.cast::<ICoreWebView2Frame7>() {
            let more = webview2_com::FrameChildFrameCreatedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args
                    && let Err(error) = follow_frame(&inside, &args.Frame()?)
                {
                    log::error("following a frame in a frame", &error);
                }
                Ok(())
            }));
            frame.add_FrameCreated(&more, &mut token)?;
        }
    }
    Ok(())
}

fn security_of(url: &str, state: &str) -> Security {
    let web = url.starts_with("http:") || url.starts_with("https:") || url.starts_with("ws");
    match state {
        _ if !web => Security::Local,
        // The last word may still be about the page before.
        "secure" if !url.starts_with("http:") => Security::Secure,
        "insecure-broken" => Security::Broken,
        _ => Security::NotSecure,
    }
}

async fn take_icon(page: &Rc<Page>) -> Result<()> {
    let core = page.view.core.clone();
    if text(|t| unsafe { core.FaviconUri(t) }).is_empty() {
        app().update(&page.tab, |t| t.icon = None);
        return Ok(());
    }
    let stream: Option<IStream> = wait!(GetFaviconCompletedHandler, |done| core.GetFavicon(COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG, &done))?;
    let bytes = stream.map(|s| read(&s)).transpose()?.unwrap_or_default();
    let icon = if bytes.is_empty() { None } else { Some(app().keep_icon(page, bytes)) };
    if let Some(icon) = icon.clone().filter(|_| !page.profile.private) {
        let url = page.view.source();
        app().keep("keeping a page's icon", move |db| store::history::icon(db, &url, &icon));
    }
    app().update(&page.tab, |t| t.icon = icon);
    Ok(())
}

/// The whole stream, up to the size no icon has.
fn read(stream: &IStream) -> Result<Vec<u8>> {
    let mut all = Vec::new();
    let mut part = vec![0u8; 16 << 10];
    while all.len() < 1 << 20 {
        let mut got = 0;
        unsafe { stream.Read(part.as_mut_ptr().cast(), part.len() as u32, Some(&mut got)).ok()? };
        if got == 0 {
            break;
        }
        all.extend_from_slice(&part[..got as usize]);
    }
    Ok(all)
}

/// A link that opens elsewhere, `window.open` or a pop-up.
fn ask_new_window(page: &Page, args: ICoreWebView2NewWindowRequestedEventArgs) -> Result<()> {
    unsafe {
        if !flag(|f| args.IsUserInitiated(f)) {
            // Nobody clicked for it.
            args.SetHandled(true)?;
            return Ok(());
        }
        let url = text(|t| args.Uri(t));
        if page.searches() {
            // What the search page opens is a tab like any other, and has no hold on the page it came from.
            args.SetHandled(true)?;
            let Some(window) = page.window() else { return Ok(()) };
            let what = Open { url, opener: Some(page.tab.clone()), background: window.input.wants_background(), place: None };
            exec::spawn(exec::PROGRAM, async move {
                if let Err(error) = app().open_page(&window.id, what) {
                    log::error("opening a result", &error);
                }
            });
            return Ok(());
        }
        if url.starts_with("vanta:") {
            args.SetHandled(true)?;
            return Ok(());
        }
        let features = args.WindowFeatures()?;
        let (mut w, mut h) = (0, 0);
        let sized = flag(|f| features.HasSize(f));
        if sized {
            features.Width(&mut w)?;
            features.Height(&mut h)?;
        }
        let size = sized.then_some((w as f64, h as f64));
        let new = NewWindow { from: page.tab.clone(), deferral: args.GetDeferral()?, args };
        let opener = page.tab.clone();
        // The engine waits for the answer, which starts from the loop: making a view inside its event would hang.
        exec::spawn(exec::PROGRAM, async move { app().page_opens(&opener, size, new) });
    }
    Ok(())
}

/// What a page's trouble looks like to the book.
pub fn trouble(kind: COREWEBVIEW2_PROCESS_FAILED_KIND) -> Option<Trouble> {
    match kind {
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED => Some(Trouble::Crashed),
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE => Some(Trouble::Frozen),
        _ => None,
    }
}

/// Why a page couldn't load. About a certificate the engine's own page has the last word, since only there a person can
/// see what is wrong with it.
fn failure(why: COREWEBVIEW2_WEB_ERROR_STATUS) -> Option<Trouble> {
    match why {
        COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_COMMON_NAME_IS_INCORRECT
        | COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED
        | COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_IS_INVALID
        | COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_REVOKED
        | COREWEBVIEW2_WEB_ERROR_STATUS_CLIENT_CERTIFICATE_CONTAINS_ERRORS
        | COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED => None,
        COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED => Some(Trouble::Offline),
        COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED => Some(Trouble::NoSuchSite),
        COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT
        | COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_ABORTED
        | COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET
        | COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE => Some(Trouble::Refused),
        COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT => Some(Trouble::TimedOut),
        _ => Some(Trouble::Unreachable),
    }
}

/// The same by the engine's own names.
fn named(error: &str) -> Trouble {
    match error {
        "ERR_CONNECTION_REFUSED" | "ERR_CONNECTION_RESET" | "ERR_CONNECTION_CLOSED" | "ERR_CONNECTION_ABORTED" | "ERR_CONNECTION_FAILED"
        | "ERR_EMPTY_RESPONSE" | "ERR_ADDRESS_UNREACHABLE" => Trouble::Refused,
        "ERR_TIMED_OUT" | "ERR_CONNECTION_TIMED_OUT" => Trouble::TimedOut,
        "ERR_NAME_NOT_RESOLVED" => Trouble::NoSuchSite,
        "ERR_INTERNET_DISCONNECTED" => Trouble::Offline,
        _ => Trouble::Unreachable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bad_certificate_is_left_to_the_engine() {
        assert_eq!(failure(COREWEBVIEW2_WEB_ERROR_STATUS_CERTIFICATE_EXPIRED), None);
        assert_eq!(failure(COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED), Some(Trouble::NoSuchSite));
        assert_eq!(failure(COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN), Some(Trouble::Unreachable));
        assert_eq!([named("ERR_CONNECTION_REFUSED"), named(""), named("ERR_SOMETHING_NEW")], [Trouble::Refused, Trouble::Unreachable, Trouble::Unreachable]);
    }

    #[test]
    fn what_a_page_says_is_only_believed_in_its_own_form() {
        let said = |text: &str| serde_json::from_str::<Heard>(text);
        assert!(matches!(said(r#"{"vanta":"page","typed":true}"#), Ok(Heard::Page(s)) if s.typed && !s.call));
        assert!(matches!(said(r#"{"vanta":"key","key":82,"used":false}"#), Ok(Heard::Key { key: 82, used: false })));
        assert!(said(r#"{"vanta":"close"}"#).is_err());
        assert!(said(r#""hello""#).is_err());
        assert!(is_color("#a0b1c2") && !is_color("#a0b1c") && !is_color("red;}</s") && !is_color("#é12345"));
        assert_eq!(title_of("a\nb\u{0}"), "ab");
    }

    #[test]
    fn a_connection_is_what_the_engine_says_it_is() {
        assert_eq!(security_of("https://a.example/", "secure"), Security::Secure);
        assert_eq!(security_of("https://a.example/", "insecure-broken"), Security::Broken);
        assert_eq!(security_of("http://a.example/", "neutral"), Security::NotSecure);
        assert_eq!(security_of("file:///C:/a.html", "neutral"), Security::Local);
    }
}

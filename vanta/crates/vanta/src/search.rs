//! VANTA Search in the program: its engine, what the person decided about it, and the search each page shows. The engine runs on
//! threads of its own and opens its index at the first search, so starting VANTA costs nothing. Ghost windows have a desk of their
//! own, in memory only, that goes with the last of them.
use crate::{
    app::{app, now},
    areas::address::from_here,
    com::text,
    exec::{self, Inbox, PROGRAM, Receiver, Sender},
    interface, log,
    pages::{Page, SEARCH},
    sealed, wallpaper,
    window::{self, Window},
};
use anyhow::{Context, Error, Result, ensure};
use serde::Serialize;
use serde_json::{Map, json};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap},
    path::PathBuf,
    rc::{Rc, Weak},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use vanta_core::{
    address::{self, Engines, VANTA, parse_suggestions},
    api::{
        Id, Outgoing,
        address::{Suggestion, SuggestionKind},
        search::{Results, Safe, Search as Asked, SearchBoot, SearchKind},
        settings::Values,
        tabs::TabsCmd,
    },
    settings::{self, Settings},
    store::search as store,
};
use vanta_search::{
    mine::Mine,
    page::{self, Usual},
    run::{Engine, Running, You},
    shortcuts,
    source::{Fetch, Request},
    sources::{self, Setup, net::Client},
};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::core::w;

#[cfg(feature = "qa")]
pub mod qa;

/// The index, in VANTA's folder; the map (`page::MAP`) lies beside it. Nothing fetches them yet: where they come from is the owner's
/// decision, and this is the place for it. Whatever brings them writes new files beside them, calls `begin_anew`, and renames.
const INDEX: &str = r"Search\vanta-index.db";
/// So long the page's first frame waits for its results. Later ones it asks for itself.
const QUICK: Duration = Duration::from_millis(300);
/// So long the list under a field waits for what the index offers.
const AT_ONCE: Duration = Duration::from_millis(100);
/// Nobody outside is asked before the typing rests this long.
const RESTS: Duration = Duration::from_millis(150);
/// The names of keys among the kept parts begin like this.
const KEY: &str = "key ";

/// Ordinary windows' desk and the Ghost windows'.
#[derive(Default)]
pub struct Search {
    ordinary: Rc<Desk>,
    ghost: RefCell<Option<Rc<Desk>>>,
    /// The person's keys for outside services by the id of the source, as Windows sealed them.
    keys: RefCell<HashMap<Id, String>>,
    /// Where tests have the index, and the local site that answers in place of every source. Without one the real ones are asked.
    #[cfg(feature = "qa")]
    stand_in: RefCell<Option<(PathBuf, String)>>,
}

#[derive(Default)]
pub struct Desk {
    ghost: bool,
    pub mine: RefCell<Mine>,
    /// What was set in a Ghost window, on top of the settings.
    values: RefCell<Values>,
    /// And whether there was an index when it was made.
    engine: RefCell<Option<(Arc<Engine>, bool)>>,
    /// Outlives the engine: it knows how often everybody was asked lately.
    client: RefCell<Option<Arc<Client>>>,
    /// Ends what was asked outside for the letters before.
    typing: RefCell<Arc<AtomicBool>>,
    /// Bookmarks made on the results page by their address, for its undo.
    pub marked: RefCell<HashMap<String, Id>>,
}

impl Search {
    /// From what was kept. A part that can't be read is left alone.
    pub fn load(parts: BTreeMap<String, String>) -> Search {
        let (mut mine, mut keys) = (Map::new(), HashMap::new());
        for (name, text) in parts {
            if let Some(id) = name.strip_prefix(KEY) {
                keys.insert(id.into(), text);
                continue;
            }
            let mut with = mine.clone();
            with.insert(name.clone(), serde_json::from_str(&text).unwrap_or_default());
            match serde_json::from_value::<Mine>(with.clone().into()) {
                Ok(_) => mine = with,
                Err(error) => log::line(&format!("search: {name} was left alone: {error}")),
            }
        }
        let mine = serde_json::from_value(mine.into()).unwrap_or_default();
        Search { ordinary: Rc::new(Desk { mine: RefCell::new(mine), ..Desk::default() }), keys: RefCell::new(keys), ..Search::default() }
    }

    pub fn desk(&self, ghost: bool) -> Rc<Desk> {
        if !ghost {
            return self.ordinary.clone();
        }
        let new = || Rc::new(Desk { ghost: true, mine: self.ordinary.mine.clone(), ..Desk::default() });
        self.ghost.borrow_mut().get_or_insert_with(new).clone()
    }

    /// The last Ghost window is gone.
    pub fn forget_ghost(&self) {
        self.ghost.take();
    }

    /// Keeps a key, or removes it when it is empty.
    pub fn set_key(&self, source: &str, key: &str) -> Result<()> {
        ensure!(sources::keyed::ids().iter().any(|id| id == source), "VANTA has no source of that name that takes a key.");
        let mut who: Vec<Id> = self.keys.borrow().keys().filter(|id| *id != source).cloned().collect();
        if !key.trim().is_empty() {
            let sealed = sealed::seal(key.trim())?;
            self.keys.borrow_mut().insert(source.into(), sealed.clone());
            let part = (format!("{KEY}{source}"), Some(sealed));
            app().keep("keeping a key", move |db| store::save(db, &[part]));
            who.push(source.into());
        }
        who.sort();
        let change = app().settings.borrow_mut().set(settings::search::KEYS.name, &json!(who)).map_err(Error::msg)?;
        app().take_settings(change);
        self.begin_anew();
        Ok(())
    }

    /// Keys that the setting doesn't name any more are gone, also when it was reset.
    fn forget_keys(&self, named: &serde_json::Value) {
        let named: Vec<Id> = serde_json::from_value(named.clone()).unwrap_or_default();
        let gone: Vec<Id> = self.keys.borrow().keys().filter(|id| !named.contains(id)).cloned().collect();
        self.keys.borrow_mut().retain(|id, _| named.contains(id));
        let parts: Vec<_> = gone.iter().map(|id| (format!("{KEY}{id}"), None)).collect();
        app().keep("removing a key", move |db| store::save(db, &parts));
    }

    #[cfg(feature = "qa")]
    pub fn stand_in(&self, index: PathBuf, site: String) {
        *self.stand_in.borrow_mut() = Some((index, site));
        self.begin_anew();
    }

    /// Where the index is, or would be.
    fn index(&self) -> PathBuf {
        #[cfg(feature = "qa")]
        if let Some((index, _)) = &*self.stand_in.borrow() {
            return index.clone();
        }
        app().folder.join(INDEX)
    }

    /// The next search makes its engine again: something it is made of has changed.
    fn begin_anew(&self) {
        self.ordinary.engine.take();
        if let Some(ghost) = &*self.ghost.borrow() {
            ghost.engine.take();
        }
    }

    /// Settings changed: open results pages hear of what they can show.
    pub fn settings_changed(&self, values: &Values) {
        if let Some(named) = values.get(settings::search::KEYS.name) {
            self.forget_keys(named);
        }
        if values.keys().any(|key| NOT_THE_PAGES.contains(&key.as_str())) {
            self.begin_anew();
        }
        let values = for_the_page(values);
        for page in app().all_pages().iter().filter(|_| !values.is_empty()) {
            tell(page, "settings.changed", &values);
        }
    }
}

/// How the person reaches outside services is for the program alone.
const NOT_THE_PAGES: [&str; 3] = [settings::search::CONTACT.name, settings::search::SERVICE.name, settings::search::KEYS.name];

/// Whether the results page may change it.
pub fn is_the_pages(key: &str) -> bool {
    // What the address bar searches with is none of its business either.
    key.starts_with("search.") && !key.starts_with("search.engine") && !NOT_THE_PAGES.contains(&key)
}

/// Only what the page needs to dress itself and to search.
fn for_the_page(values: &Values) -> Values {
    let wanted = |key: &str| is_the_pages(key) || key.starts_with("appearance.") || key.starts_with("accessibility.");
    values.iter().filter(|(key, _)| wanted(key)).map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// An event for the page, when it is the results page.
pub fn tell(page: &Page, name: &str, data: &impl Serialize) {
    if !page.searches() {
        return;
    }
    let sent = serde_json::to_value(data).and_then(|data| serde_json::to_string(&Outgoing::Event { ev: name, data }));
    if let Err(error) = sent.map_err(Error::from).and_then(|json| page.view.post(&json)) {
        log::error("sending an event to the results page", &error);
    }
}

impl Desk {
    /// The person's settings with this window's Space's own, and what was set in a Ghost window, on top.
    pub fn settings(&self, window: &Window) -> Settings {
        let settings = app().settings.borrow();
        let space = app().book.borrow().space_of(&window.id).map(|s| s.values.clone()).unwrap_or_default();
        settings.over(&space).over(&self.values.borrow())
    }

    pub fn engine(&self) -> Arc<Engine> {
        let index = app().search.index();
        let there = index.exists();
        if let Some((engine, _)) = self.engine.borrow().as_ref().filter(|(_, had)| *had == there) {
            return engine.clone();
        }
        let setup = {
            let settings = app().settings.borrow();
            let keys = app().search.keys.borrow();
            let open = |(id, text): (&Id, &String)| match sealed::open(text) {
                Ok(key) => Some((id.clone(), key)),
                // Sealed on another computer or for another person: it has to be given again.
                Err(error) => {
                    log::error(&format!("the key for {id}"), &error);
                    None
                }
            };
            Setup {
                contact: settings.get(&settings::search::CONTACT),
                keys: keys.iter().filter_map(open).collect(),
                service: settings.get(&settings::search::SERVICE),
            }
        };
        let engine = Arc::new(Engine::new(there.then_some(index.as_path()), sources::all(&setup), self.client()));
        *self.engine.borrow_mut() = Some((engine.clone(), there));
        engine
    }

    /// The only way out. No cookies, no sign-ins, https only, and every source with its limits.
    pub fn client(&self) -> Arc<dyn Fetch> {
        #[cfg(feature = "qa")]
        if let Some((_, site)) = app().search.stand_in.borrow().as_ref().filter(|(_, site)| !site.is_empty()) {
            return Arc::new(qa::StandIn(site.clone()));
        }
        self.client.borrow_mut().get_or_insert_with(Arc::default).clone()
    }

    pub fn you(&self, settings: &Settings, search: &Asked) -> You {
        let arabic = match settings.get(&settings::search::PAGE_LANGUAGE).as_str() {
            "ar" => true,
            "en" => false,
            _ => page::is_arabic(&search.text),
        };
        self.mine.borrow().you(search, settings.get(&settings::search::SOURCES_OFF), arabic)
    }

    /// Does something to what the person decided, and keeps what that changed, except for a Ghost window.
    pub fn change<T>(&self, work: impl FnOnce(&mut Mine) -> T) -> Result<T> {
        if self.ghost {
            return Ok(work(&mut self.mine.borrow_mut()));
        }
        let parts = || serde_json::to_value(&*self.mine.borrow());
        let before = parts()?;
        let done = work(&mut self.mine.borrow_mut());
        let after = parts()?;
        let named = after.as_object().into_iter().flatten();
        let changed: Vec<_> = named.filter(|(name, part)| before[name.as_str()] != **part).map(|(name, part)| (name.clone(), Some(part.to_string()))).collect();
        if !changed.is_empty() {
            app().keep("keeping what was decided about searching", move |db| store::save(db, &changed));
        }
        Ok(done)
    }

    /// Changes a setting for the results page. In a Ghost window it lasts as long as Ghost windows are open.
    pub fn set(&self, window: &Window, key: &str, value: &serde_json::Value) -> Result<()> {
        ensure!(is_the_pages(key), "The search page can't change that.");
        if !self.ghost {
            let change = app().settings.borrow_mut().set(key, value).map_err(Error::msg)?;
            app().take_settings(change);
            return Ok(());
        }
        let change = self.settings(window).set(key, value).map_err(Error::msg)?;
        for page in app().all_pages().iter().filter(|page| page.profile.private) {
            tell(page, "settings.changed", &change.values);
        }
        self.values.borrow_mut().extend(change.values);
        Ok(())
    }
}

pub fn usual(settings: &Settings) -> Usual {
    let given = |text: String| Some(text).filter(|t| !t.is_empty());
    Usual {
        language: given(settings.get(&settings::search::LANGUAGE)),
        region: given(settings.get(&settings::search::REGION)),
        near: given(settings.get(&settings::search::NEAR)),
        safe: match settings.get(&settings::search::SAFE).as_str() {
            "strict" => Safe::Strict,
            "off" => Safe::Off,
            _ => Safe::Moderate,
        },
    }
}

/// The search a page shows, for as long as it shows it. Dropping it ends it.
pub struct Live {
    /// The page's address, so the search of the page that is coming doesn't end with the page that goes.
    pub address: String,
    search: Asked,
    pub running: Arc<Running>,
    newest: RefCell<Option<Results>>,
    /// Who waits for the first results. Missing once nothing more comes.
    waiting: RefCell<Option<Vec<Sender<()>>>>,
    /// The page knows of it and hears what comes. Before that it hasn't drawn itself.
    claimed: Cell<bool>,
}

/// Brings results over from the engine's thread, and says when there won't be any more.
struct Teller(Inbox<Option<Results>>);

impl Teller {
    fn tell(&self, results: Results) {
        self.0.push(Some(results));
    }
}

impl Drop for Teller {
    fn drop(&mut self) {
        self.0.push(None);
    }
}

/// Starts a search in place of the one this page had.
fn begin(page: &Rc<Page>, window: &Rc<Window>, address: String, search: Asked) -> Rc<Live> {
    let desk = app().search.desk(window.ghost);
    let you = desk.you(&desk.settings(window), &search);
    let news = Inbox::default();
    let teller = Teller(news.clone());
    let running = Arc::new(desk.engine().start(search.clone(), you, move |results| teller.tell(results)));
    let live = Rc::new(Live { address, search, running, newest: RefCell::default(), waiting: RefCell::new(Some(vec![])), claimed: Cell::default() });
    if let Some(before) = page.live.replace(Some(live.clone())) {
        before.running.stop();
    }
    exec::spawn(PROGRAM, listen(Rc::downgrade(page), window.clone(), Rc::downgrade(&live), news));
    live
}

async fn listen(page: Weak<Page>, window: Rc<Window>, live: Weak<Live>, news: Inbox<Option<Results>>) {
    let mut personal = None;
    while let Some(mut results) = news.take().await {
        let (Some(page), Some(live)) = (page.upgrade(), live.upgrade()) else { return };
        if !window.ghost {
            if personal.is_none() {
                personal = Some(personal_matches(&window, &live.search).await);
            }
            results.personal = personal.clone().unwrap_or_default();
            mark_visited(&mut results).await;
        }
        *live.newest.borrow_mut() = Some(results.clone());
        live.waiting.borrow_mut().iter_mut().for_each(Vec::clear);
        let shown = page.live.borrow().as_ref().is_some_and(|now| Rc::ptr_eq(now, &live));
        if live.claimed.get() && shown {
            tell(&page, "search.results", &results);
        }
    }
    if let Some(live) = live.upgrade() {
        live.waiting.take();
    }
}

/// Open tabs, bookmarks and pages from before that have the words. They are looked up and shown here and told to nobody.
async fn personal_matches(window: &Rc<Window>, search: &Asked) -> Vec<Suggestion> {
    if search.kind != SearchKind::Web || search.page > 1 {
        return vec![];
    }
    let settings = app().settings.borrow().clone();
    let found = from_here(window, search.text.clone(), false, &[], &settings).await;
    let found = found.inspect_err(|error| log::error("looking through tabs and history", error)).unwrap_or_default();
    let places = [SuggestionKind::Tab, SuggestionKind::Bookmark, SuggestionKind::History];
    found.items.into_iter().filter(|i| places.contains(&i.kind) && is_web(&i.url)).take(5).collect()
}

pub fn is_web(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

async fn mark_visited(results: &mut Results) {
    let urls: Vec<String> = results.items.iter().map(|i| i.url.clone()).collect();
    let been = app().stored(move |db| store::visited(db, &urls)).await;
    let been = been.inspect_err(|error| log::error("looking through the history", error)).unwrap_or_default();
    results.items.iter_mut().for_each(|item| item.visited = been.contains(&item.url));
}

impl Live {
    /// The newest results, or the first ones as soon as they come.
    async fn results(&self) -> Result<Results> {
        if self.newest.borrow().is_none() {
            let (sender, first) = exec::answer();
            if let Some(waiting) = self.waiting.borrow_mut().as_mut() {
                waiting.push(sender);
            }
            _ = first.await;
        }
        self.newest.borrow().clone().context("The search was stopped.")
    }

    /// It is the one the page asks for. A span like “the last 7 days” ends now, and now is a moment later for the page.
    fn is(&self, asked: &Asked) -> bool {
        let begins = |s: &Asked| s.from.unwrap_or(0.0);
        let whole = |s: &Asked| Asked { from: None, ..s.clone() };
        (begins(&self.search) - begins(asked)).abs() < 60_000.0 && whole(&self.search) == whole(asked)
    }
}

/// Answers the page's `Run`, with the search that was begun for its first frame when it is that one. What comes later is told.
pub async fn run(page: &Rc<Page>, window: &Rc<Window>, search: Asked) -> Result<Results> {
    let begun = page.live.borrow().clone().filter(|live| !live.claimed.get() && live.is(&search));
    let live = begun.unwrap_or_else(|| begin(page, window, address::search_page(&page.view.source()).unwrap_or_default(), search));
    let results = live.results().await?;
    live.claimed.set(true);
    Ok(results)
}

/// Answers what the results page loads: itself, the files of its own, and the map.
pub fn serve(page: &Rc<Page>, args: &ICoreWebView2WebResourceRequestedEventArgs, url: &str, document: bool) -> Result<()> {
    let environment = app().engine().context("The browser engine isn't running")?.environment.clone();
    let heads = page::headers(sources::PICTURES);
    let policy = heads.into_iter().find(|(name, _)| *name == "Content-Security-Policy").map(|(_, policy)| policy).unwrap_or_default();
    let name = url.strip_prefix(SEARCH).and_then(|rest| rest.split(['?', '#']).next()).unwrap_or_default();
    let map = name == page::MAP;
    if !map && !(document && name.is_empty()) {
        return interface::respond(&environment, args, &policy, interface::file(url, SEARCH, "search.html"));
    }
    let deferral = unsafe { args.GetDeferral()? };
    let part = text(|t| unsafe { args.Request()?.Headers()?.GetHeader(w!("Range"), t) });
    let (page, args, url, returning) = (page.clone(), args.clone(), url.to_string(), page.returning.get());
    exec::spawn(PROGRAM, async move {
        let done = if map {
            // The whole file at once is never what the page wants.
            let (file, part) = (app().search.index().with_file_name(page::MAP), if part.is_empty() { "bytes=".into() } else { part });
            let (status, more, bytes) = exec::thread(move || wallpaper::read(&file, &part)).await.unwrap_or_else(|_| (404, String::new(), vec![]));
            interface::respond_with(&environment, &args, &policy, status, &more, &bytes)
        } else {
            let html = first_frame(&page, &url, returning).await;
            html.and_then(|html| interface::respond(&environment, &args, &policy, Some(("text/html; charset=utf-8", html.as_bytes()))))
        };
        if let Err(error) = done {
            log::error("showing the results page", &error);
        }
        _ = unsafe { deferral.Complete() };
    });
    Ok(())
}

/// Another page is there now. The search of the one before is over.
pub fn arrived(page: &Page) {
    let here = address::search_page(&page.view.source());
    page.live.borrow_mut().take_if(|live| Some(&live.address) != here.as_ref());
}

/// The results page for this address, with what there is to show already in it. `returning`: the page has its results from before.
async fn first_frame(page: &Rc<Page>, address: &str, returning: bool) -> Result<String> {
    let (_, built) = interface::file(SEARCH, SEARCH, "search.html").context("VANTA was built without its results page")?;
    let window = page.window().context("The page is closed")?;
    let desk = app().search.desk(window.ghost);
    let settings = desk.settings(&window);
    let search = page::read(query_of(address), &usual(&settings), now());
    let asked = Instant::now();
    let (you, engine) = (desk.you(&settings, &search), desk.engine());
    // The first time it counts what is in the index. The page asks for them itself when that takes long.
    let sources = exec::thread(move || engine.sources(&you));
    let mut results = None;
    if !returning && !search.text.trim().is_empty() {
        let live = begin(page, &window, address::search_page(address).unwrap_or_default(), search);
        results = exec::within(QUICK, live.results()).await.and_then(Result::ok);
    }
    let sources = exec::within(QUICK.saturating_sub(asked.elapsed()), sources).await.and_then(Result::ok).unwrap_or_default();
    let (space, spaces) = if window.ghost { Default::default() } else {
        let book = app().book.borrow();
        let here = book.space_of(&window.id).map(|s| s.id.clone()).unwrap_or_default();
        (here, book.spaces().iter().map(|s| (s.id.clone(), s.name.clone())).collect())
    };
    let boot = SearchBoot {
        results,
        sources,
        settings: for_the_page(&settings.all()),
        fixed: vec![],
        space,
        spaces,
        engines: Engines::from(&settings).all().iter().filter(|e| e.id != VANTA).cloned().collect(),
        lenses: desk.mine.borrow().offered(),
    };
    Ok(page::fill(std::str::from_utf8(built)?, &boot))
}

/// The part of an address after the `?`.
pub fn query_of(address: &str) -> &str {
    address.split_once('?').map_or("", |(_, query)| query).split('#').next().unwrap_or_default()
}

/// Where words with a `!` shortcut lead, and what to call that: another site's own search, or one of VANTA's views. The keywords of
/// the search engines are `address::read`'s, and a `?` in front always searches.
pub fn shortcut(text: &str, window: &Window) -> Option<(String, String)> {
    if !text.contains('!') || text.trim_start().starts_with('?') {
        return None;
    }
    let desk = app().search.desk(window.ghost);
    let settings = desk.settings(window);
    if !settings.get(&settings::search::SHORTCUTS) || Engines::from(&settings).pick(text).1 != text.trim() {
        return None;
    }
    let (own, arabic) = (desk.mine.borrow().own_shortcuts(), page::is_arabic(text));
    let to = page::leads(text, &own, arabic)?;
    let title = shortcuts::take(text, &own, arabic).map(|(s, words)| if words.is_empty() { s.title } else { format!("{}: {words}", s.title) });
    Some((title.unwrap_or_else(|| text.trim().into()), if to.starts_with('?') { format!("{SEARCH}{to}") } else { to }))
}

/// The same command with the address that the typed `!` shortcut leads to.
pub fn led(window: &str, cmd: &TabsCmd) -> Option<TabsCmd> {
    let window = window::by_id(window)?;
    let to = |text: &str| shortcut(text, &window).map(|(_, url)| url);
    Some(match cmd {
        TabsCmd::Navigate { tab, url } => TabsCmd::Navigate { tab: tab.clone(), url: to(url)? },
        TabsCmd::Open { url: Some(url), background, place } => TabsCmd::Open { url: Some(to(url)?), background: *background, place: place.clone() },
        _ => return None,
    })
}

/// Where a `!` shortcut leads that was typed on the results page itself.
pub fn leaves(page: &Page, url: &str) -> Option<String> {
    let search = page::read(query_of(url), &Usual::default(), now());
    shortcut(&search.text, &*page.window()?).map(|(_, url)| url)
}

/// What the index knows that begins like this, when VANTA Search is what the words are for. Nothing leaves the computer.
pub async fn offers(window: &Window, text: &str, settings: &Settings) -> Vec<String> {
    let engines = Engines::from(settings);
    let (engine, words) = engines.pick(text);
    if engine.id != VANTA || words.is_empty() {
        return vec![];
    }
    let desk = app().search.desk(window.ghost);
    let (engine, words) = (desk.engine(), words.to_string());
    let you = desk.you(settings, &Asked { text: words.clone(), ..Asked::default() });
    exec::within(AT_ONCE, exec::thread(move || engine.suggest(&words, &you))).await.and_then(Result::ok).unwrap_or_default()
}

/// What the search engine offers for these letters. It gets to see them, so only when the person allowed that, and never from a
/// Ghost window. Nothing comes when more was typed meanwhile.
pub fn offers_outside(window: &Window, text: &str, settings: &Settings) -> Option<Receiver<Option<Vec<String>>>> {
    let desk = app().search.desk(window.ghost);
    let stop = Arc::<AtomicBool>::default();
    desk.typing.replace(stop.clone()).store(true, Ordering::Relaxed);
    let engines = Engines::from(settings);
    let (asked, words) = engines.may_suggest(text).filter(|_| !window.ghost)?;
    let (own, url, id, words) = (asked.id == VANTA, engines.suggest_url(text), asked.id.clone(), words.to_string());
    if !own && url.is_none() {
        return None;
    }
    let search = Asked { text: words.clone(), ..Asked::default() };
    let (engine, client, you) = (desk.engine(), desk.client(), desk.you(settings, &search));
    let language = usual(settings).language.or_else(|| page::is_arabic(&words).then(|| "ar".into()));
    Some(exec::thread(move || {
        std::thread::sleep(RESTS);
        if stop.load(Ordering::Relaxed) {
            return None;
        }
        let found = match url {
            Some(url) => parse_suggestions(&String::from_utf8_lossy(&client.fetch(&id, &Request::get(url), &stop).ok()?)),
            None => engine.suggest_outside(&words, language.as_deref(), &you, &stop),
        };
        (!found.is_empty() && !stop.load(Ordering::Relaxed)).then_some(found)
    }))
}

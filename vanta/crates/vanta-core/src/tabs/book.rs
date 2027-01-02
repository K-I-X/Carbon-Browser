//! The book itself and the commands on tabs.
use super::{
    Changes, GHOST, GONE, Saved, Table,
    changes::{PageDo, has_page},
    rest::Known,
};
use crate::{
    address::{Engines, Go, is_drawn, page_key, read, security, show_text},
    api::{
        Id, Millis,
        spaces::Space,
        tabs::{ClosedItem, ClosedKind, Folder, Life, Place, Split, Tab, TabsCmd, TabsState, Trouble},
    },
    new_id,
    settings::{self, Settings},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    rc::Rc,
};

const NEW_TAB: &str = "vanta://newtab";
/// How many closed things are remembered.
const CLOSED: usize = 50;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Window {
    pub id: Id,
    #[serde(skip)]
    pub ghost: bool,
    /// The Space it shows.
    pub space: Id,
    /// Its tabs in order, every Space's.
    pub tabs: Vec<Id>,
    /// The tab each Space shows here. A Space without tabs to show isn't in it.
    pub active: BTreeMap<Id, Id>,
    /// Where it is on the screen. Only the program knows what is in here.
    pub place: Value,
}

impl Window {
    /// The tab being used in it.
    pub fn shown(&self) -> Option<&Id> {
        self.active.get(&self.space)
    }
}

/// Something that was closed in one go, with all it takes to bring it back.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Closed {
    pub id: Id,
    pub at: Millis,
    pub kind: ClosedKind,
    pub window: Option<Window>,
    pub space: Option<Space>,
    pub folders: Vec<Folder>,
    pub splits: Vec<Split>,
    /// Each with its place among its window's tabs.
    pub tabs: Vec<(usize, Tab)>,
    pub active: Option<Id>,
    /// For a Space: its place among the others, and the windows that showed it.
    pub space_at: Option<usize>,
    pub shown_in: Vec<Id>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct State {
    pub windows: Vec<Window>,
    pub tabs: HashMap<Id, Tab>,
    pub folders: Vec<Folder>,
    pub splits: Vec<Split>,
    pub spaces: Vec<Space>,
    /// Oldest first.
    pub closed: Vec<Rc<Closed>>,
    /// The tab whose link opened each tab, until the person goes somewhere else by hand.
    pub openers: HashMap<Id, Id>,
    /// For a tab the person opened by hand: where they were. Closing it goes back there.
    pub back_to: HashMap<Id, Id>,
}

impl State {
    pub fn window(&self, id: &str) -> Option<&Window> {
        self.windows.iter().find(|w| w.id == id)
    }
}

pub struct Book {
    pub(super) state: State,
    pub(super) facts: HashMap<Id, Known>,
    /// When each tab's sound stopped.
    pub(super) sounded: HashMap<Id, Millis>,
    /// The newest `last_active` given out.
    latest: Millis,
    pub(super) steps: Vec<(Id, PageDo)>,
    pub(super) guessed: Vec<Id>,
    pub(super) unsaved: HashSet<(Table, Id)>,
}

/// Who asks, and when.
pub struct Ask<'a> {
    /// The window the command came from.
    pub window: &'a str,
    pub now: Millis,
    pub settings: &'a Settings,
}

#[derive(Debug)]
pub struct Done {
    /// The reply to the command.
    pub reply: Value,
    pub changes: Changes,
}

/// A tab that the program opens by itself: a link, a page that opens another.
#[derive(Debug, Clone, Default)]
pub struct Open {
    /// A finished address. For a page that another page opens it is `about:blank`, whatever address that page asked for: the
    /// tab shows where it is, and until the engine gets somewhere the other page can write into it what it likes.
    pub url: String,
    /// The tab it was opened from. The new one goes next to it, in the same folder.
    pub opener: Option<Id>,
    pub background: bool,
    pub place: Option<Place>,
}

impl Book {
    /// From what was saved. Anything odd in it is put right, so a damaged session still opens.
    pub fn restore(saved: Saved, now: Millis) -> Book {
        let raw = State {
            tabs: saved.tabs.into_iter().filter(|t| !t.id.is_empty()).map(|t| (t.id.clone(), t)).collect(),
            windows: saved.windows,
            folders: saved.folders,
            splits: saved.splits,
            spaces: saved.spaces,
            closed: saved.closed.into_iter().map(Rc::new).collect(),
            ..State::default()
        };
        let mut book = Book {
            state: raw.clone(),
            facts: HashMap::new(),
            sounded: HashMap::new(),
            latest: 0.0,
            steps: vec![],
            guessed: vec![],
            unsaved: HashSet::new(),
        };
        book.repair(now);
        book.note_unsaved(&raw);
        book
    }

    // ---- Looking ----

    pub fn tab(&self, id: &str) -> Option<&Tab> {
        self.state.tabs.get(id)
    }

    pub fn tabs(&self) -> impl Iterator<Item = &Tab> {
        self.state.tabs.values()
    }

    pub fn window(&self, id: &str) -> Option<&Window> {
        self.state.window(id)
    }

    pub fn windows(&self) -> &[Window] {
        &self.state.windows
    }

    pub fn spaces(&self) -> &[Space] {
        &self.state.spaces
    }

    /// The Space a window shows. A Ghost window shows none.
    pub fn space_of(&self, window: &str) -> Option<&Space> {
        let space = &self.window(window)?.space;
        self.state.spaces.iter().find(|s| s.id == *space)
    }

    /// The whole picture of one window, for `tabs.state` and `Boot`.
    pub fn state(&self, window: &str) -> TabsState {
        let Some(w) = self.window(window) else { return TabsState::default() };
        let here = |s: &&Split| s.tabs.first().and_then(|t| self.tab(t)).is_some_and(|t| t.window == w.id);
        TabsState {
            tabs: w.tabs.iter().filter_map(|id| self.tab(id)).cloned().collect(),
            folders: self.state.folders.iter().filter(|f| f.window == w.id).cloned().collect(),
            splits: self.state.splits.iter().filter(here).cloned().collect(),
            space: w.space.clone(),
            active: w.shown().cloned(),
        }
    }

    /// The tabs of a window's current Space that aren't snoozed, in order.
    pub fn listed(&self, window: &str) -> Vec<&Tab> {
        self.window(window).map_or(vec![], |w| self.listed_in(w, &w.space))
    }

    pub(super) fn listed_in(&self, window: &Window, space: &str) -> Vec<&Tab> {
        let tabs = window.tabs.iter().filter_map(|id| self.tab(id));
        tabs.filter(|t| t.space == space && t.snoozed_until.is_none()).collect()
    }

    /// The same tabs, most recently used first. For Ctrl+Tab.
    pub fn recent(&self, window: &str) -> Vec<Id> {
        let mut tabs = self.listed(window);
        tabs.sort_by(|a, b| b.last_active.total_cmp(&a.last_active));
        tabs.into_iter().map(|t| t.id.clone()).collect()
    }

    /// The tabs on the screen: each window's tab, and the ones it shares a split with.
    pub fn on_screen(&self) -> HashSet<&Id> {
        let shown = self.state.windows.iter().filter_map(Window::shown);
        shown.flat_map(|id| self.split_of(id).map_or(vec![id], |s| s.tabs.iter().collect())).collect()
    }

    pub(super) fn split_of(&self, tab: &str) -> Option<&Split> {
        self.state.splits.iter().find(|s| s.tabs.iter().any(|t| t == tab))
    }

    /// Groups of tabs in a window that show the same page.
    pub fn duplicates(&self, window: &str) -> Vec<Vec<Id>> {
        let mut by_page: HashMap<String, Vec<&Tab>> = HashMap::new();
        let tabs = self.window(window).into_iter().flat_map(|w| &w.tabs).filter_map(|id| self.tab(id));
        for tab in tabs.filter(|t| t.snoozed_until.is_none() && t.url != NEW_TAB && !t.url.is_empty()) {
            by_page.entry(page_key(&tab.url)).or_default().push(tab);
        }
        let mut groups: Vec<_> = by_page.into_values().filter(|g| g.len() > 1).collect();
        for group in &mut groups {
            group.sort_by(|a, b| b.last_active.total_cmp(&a.last_active));
        }
        groups.sort_by(|a, b| b[0].last_active.total_cmp(&a[0].last_active));
        groups.into_iter().map(|g| g.into_iter().map(|t| t.id.clone()).collect()).collect()
    }

    pub fn closed(&self) -> Vec<ClosedItem> {
        let item = |c: &Rc<Closed>| {
            let first = c.active.as_ref().and_then(|a| c.tabs.iter().find(|(_, t)| t.id == *a)).or(c.tabs.first()).map(|(_, t)| t);
            let named = match c.kind {
                ClosedKind::Folder => c.folders.first().map(|f| &f.name),
                ClosedKind::Space => c.space.as_ref().map(|s| &s.name),
                _ => None,
            };
            let title = named.or(first.map(|t| t.name.as_ref().unwrap_or(&t.title))).cloned().unwrap_or_default();
            ClosedItem {
                id: c.id.clone(),
                at: c.at,
                kind: c.kind,
                title,
                url: first.map(|t| t.url.clone()).unwrap_or_default(),
                icon: first.and_then(|t| t.icon.clone()),
                tabs: c.tabs.len() as u32,
            }
        };
        self.state.closed.iter().rev().map(item).collect()
    }

    // ---- Changing ----

    /// Does a command. An `Err` is a sentence for the person, and then nothing changed. What is left for the program to
    /// do with web pages is in `changes.pages`.
    pub fn apply(&mut self, cmd: &TabsCmd, ask: &Ask) -> Result<Done, String> {
        self.change(ask.now, |b| b.run(cmd, ask))
    }

    /// Opens a tab and replies with its id.
    pub fn open(&mut self, what: &Open, ask: &Ask) -> Result<Done, String> {
        self.change(ask.now, |b| b.add(what, ask).map(Value::from))
    }

    /// For what the page reports: its title, address, icon, sound and so on. Where the tab is can't be changed here.
    pub fn update(&mut self, tab: &str, now: Millis, set: impl FnOnce(&mut Tab)) -> Changes {
        let mut changes = Changes::default();
        let Some(was) = self.state.tabs.get(tab) else { return changes };
        let mut next = was.clone();
        set(&mut next);
        let Tab { id, window, space, folder, pinned, snoozed_until, .. } = was.clone();
        next = Tab { id, window, space, folder, pinned, snoozed_until, ..next };
        if next == *was {
            return changes;
        }
        if was.audible && !next.audible {
            self.sounded.insert(next.id.clone(), now);
        }
        let ghost = self.window(&next.window).is_some_and(|w| w.ghost);
        if !ghost && super::changes::kept(was) != super::changes::kept(&next) {
            self.unsaved.insert((Table::Tabs, next.id.clone()));
        }
        changes.tabs.insert(next.id.clone());
        self.state.tabs.insert(next.id.clone(), next);
        changes
    }

    /// Runs `work`, puts the book in order, and says what changed. When `work` fails everything is as before.
    pub(super) fn change(&mut self, now: Millis, work: impl FnOnce(&mut Book) -> Result<Value, String>) -> Result<Done, String> {
        let before = self.state.clone();
        match work(self) {
            Ok(reply) => {
                self.tidy();
                self.wake_shown(&before, now);
                Ok(Done { reply, changes: self.compare(&before) })
            }
            Err(why) => {
                self.state = before;
                self.steps.clear();
                self.guessed.clear();
                Err(why)
            }
        }
    }

    /// The same for a change that can't fail.
    pub(super) fn change_surely(&mut self, now: Millis, work: impl FnOnce(&mut Book)) -> Changes {
        let done = self.change(now, |b| {
            work(b);
            Ok(Value::Null)
        });
        done.map(|d| d.changes).unwrap_or_default()
    }

    /// Later than every time given out before, so the order of use is never in doubt.
    fn stamp(&mut self, now: Millis) -> Millis {
        self.latest = if now > self.latest { now } else { self.latest + 1.0 };
        self.latest
    }

    /// Wakes every tab on the screen, and notes when tabs were last used.
    fn wake_shown(&mut self, before: &State, now: Millis) {
        let shown: Vec<Id> = self.on_screen().into_iter().cloned().collect();
        for id in shown {
            if let Some(tab) = self.state.tabs.get_mut(&id).filter(|t| !is_held(t)) {
                tab.life = Life::Awake;
            }
        }
        let pairs: Vec<(Option<Id>, Option<Id>)> = self
            .state
            .windows
            .iter()
            .map(|w| (before.window(&w.id).and_then(Window::shown).cloned(), w.shown().cloned()))
            .filter(|(was, is)| was != is)
            .collect();
        // The tab that was left was in use until this moment, so its time starts now too.
        for id in pairs.into_iter().flat_map(|(was, is)| [was, is]).flatten() {
            let stamp = self.stamp(now);
            if let Some(tab) = self.state.tabs.get_mut(&id) {
                tab.last_active = stamp;
            }
        }
    }

    fn run(&mut self, cmd: &TabsCmd, ask: &Ask) -> Result<Value, String> {
        match cmd {
            TabsCmd::Open { url, background, place } => {
                let from = self.window(ask.window).and_then(Window::shown).cloned();
                let (url, guessed) = self.address(url.as_deref().unwrap_or_default(), ask)?;
                let id = self.add(&Open { url, opener: None, background: *background, place: place.clone() }, ask)?;
                if let Some(from) = from.filter(|_| !background) {
                    self.state.back_to.insert(id.clone(), from);
                }
                self.guessed.extend(guessed.then(|| id.clone()));
                Ok(id.into())
            }
            TabsCmd::Navigate { tab, url } => {
                self.known(tab)?;
                let (url, guessed) = self.address(url, ask)?;
                self.guessed.extend(guessed.then(|| tab.clone()));
                let t = self.tab_mut(tab)?;
                t.trouble = None;
                if t.life == Life::Unloaded {
                    (t.security, t.url) = (security(&url, ""), url);
                    t.life = Life::Awake;
                } else {
                    t.life = Life::Awake;
                    let vanta = is_drawn(&url);
                    // The engine says when it gets to a website; nobody else says it for VANTA's own pages.
                    if vanta {
                        *t = Tab { security: security(&url, ""), url: url.clone(), title: title(&url), icon: None, color: None, loading: false, ..t.clone() };
                    }
                    self.steps.push((tab.clone(), PageDo::Go(url)));
                }
                Ok(Value::Null)
            }
            TabsCmd::Activate { tab } => {
                self.known(tab)?;
                self.forget_openers(tab);
                self.show(tab);
                Ok(Value::Null)
            }
            TabsCmd::Close { tabs } => {
                let tabs = self.existing(tabs)?;
                self.close(&tabs, ClosedKind::Tabs, ask.now);
                Ok(Value::Null)
            }
            TabsCmd::Reopen { closed } => self.reopen(closed.as_deref(), ask),
            TabsCmd::Duplicate { tab } => {
                let was = self.known(tab)?.clone();
                let copy = Tab { id: new_id(), life: Life::Awake, snoozed_until: None, ..super::changes::kept(&was) };
                let id = copy.id.clone();
                self.insert(copy, self.after(tab));
                self.state.openers.insert(id.clone(), tab.clone());
                self.show(&id);
                Ok(id.into())
            }
            TabsCmd::Move { tabs, place } => {
                let tabs = self.existing(tabs)?;
                self.move_to(&tabs, place)?;
                Ok(Value::Null)
            }
            TabsCmd::Detach { tabs, .. } => {
                let tabs = self.existing(tabs)?;
                let Tab { window, space, pinned, .. } = self.known(&tabs[0])?.clone();
                let id = self.new_window(self.is_ghost(&window), &space);
                let place = Place { window: Some(id.clone()), space: Some(space), pinned, ..Place::default() };
                self.move_to(&tabs, &place)?;
                Ok(id.into())
            }
            TabsCmd::Back { tab } => self.step(tab, PageDo::Back),
            TabsCmd::Forward { tab } => self.step(tab, PageDo::Forward),
            TabsCmd::Reload { tab, hard } => self.step(tab, PageDo::Reload { hard: *hard }),
            TabsCmd::Stop { tab } => self.step(tab, PageDo::Stop),
            TabsCmd::Mute { tab, on } => {
                self.tab_mut(tab)?.muted = *on;
                Ok(Value::Null)
            }
            TabsCmd::Pin { tab, on } => {
                if self.known(tab)?.pinned != *on {
                    self.leave_splits(std::slice::from_ref(tab));
                    let t = self.tab_mut(tab)?;
                    (t.pinned, t.folder) = (*on, None);
                }
                Ok(Value::Null)
            }
            TabsCmd::Rename { tab, name } => {
                self.tab_mut(tab)?.name = short(name.as_deref());
                Ok(Value::Null)
            }
            TabsCmd::SetIcon { tab, icon } => {
                self.tab_mut(tab)?.custom_icon = short(icon.as_deref());
                Ok(Value::Null)
            }
            TabsCmd::Zoom { tab, zoom } => {
                let zoom = Some(*zoom).filter(|z| z.is_finite() && *z > 0.0).ok_or("That isn't a size.")?;
                // The engine's own limits.
                self.tab_mut(tab)?.zoom = zoom.clamp(0.25, 5.0);
                Ok(Value::Null)
            }
            TabsCmd::Sleep { tabs } => self.sleep_now(tabs, ask.now),
            TabsCmd::Snooze { tabs, until } => {
                let tabs = self.existing(tabs)?;
                match until {
                    Some(until) if !(until.is_finite() && *until > ask.now) => {
                        return Err("Pick a time that is still to come.".into());
                    }
                    Some(until) => {
                        self.choose_next(&tabs);
                        self.leave_splits(&tabs);
                        for id in &tabs {
                            let t = self.tab_mut(id)?;
                            t.snoozed_until = Some(*until);
                            if t.life == Life::Awake && has_page(t) {
                                t.life = Life::Asleep;
                            }
                        }
                    }
                    None => {
                        for id in &tabs {
                            self.tab_mut(id)?.snoozed_until = None;
                        }
                        self.show(&tabs[0]);
                    }
                }
                Ok(Value::Null)
            }
            TabsCmd::SaveFolder { folder } => self.save_folder(folder, ask),
            TabsCmd::RemoveFolder { folder, close_tabs } => self.remove_folder(folder, *close_tabs, ask.now),
            TabsCmd::MoveFolder { folder, place } => self.move_folder(folder, place),
            TabsCmd::Split { split } => self.save_split(split),
            TabsCmd::Unsplit { split } => {
                let at = self.state.splits.iter().position(|s| s.id == *split).ok_or("That split is already gone.")?;
                self.state.splits.remove(at);
                Ok(Value::Null)
            }
            TabsCmd::Closed => Ok(if self.is_ghost(ask.window) { json!([]) } else { json!(self.closed()) }),
            TabsCmd::Duplicates => Ok(json!(self.duplicates(ask.window))),
        }
    }

    pub(super) fn is_ghost(&self, window: &str) -> bool {
        self.window(window).is_some_and(|w| w.ghost)
    }

    pub(super) fn known(&self, tab: &str) -> Result<&Tab, String> {
        self.tab(tab).ok_or_else(|| GONE.into())
    }

    pub(super) fn tab_mut(&mut self, tab: &str) -> Result<&mut Tab, String> {
        self.state.tabs.get_mut(tab).ok_or_else(|| GONE.into())
    }

    /// The ones that are still there, each once. Fails when none is.
    pub(super) fn existing(&self, tabs: &[Id]) -> Result<Vec<Id>, String> {
        let mut seen = HashSet::new();
        let tabs: Vec<Id> = tabs.iter().filter(|id| self.tab(id).is_some() && seen.insert(*id)).cloned().collect();
        if tabs.is_empty() { Err(GONE.into()) } else { Ok(tabs) }
    }

    /// What was typed as an address, searched for with the engine of the Space that asks. Also says whether its https is
    /// a guess.
    fn address(&self, typed: &str, ask: &Ask) -> Result<(String, bool), String> {
        let engines = match self.space_of(ask.window) {
            Some(space) if !space.values.is_empty() => Engines::from(&ask.settings.over(&space.values)),
            _ => Engines::from(ask.settings),
        };
        match read(typed, &engines) {
            Go::To { url, guessed } => Ok((url, guessed)),
            Go::Search { url, .. } => Ok((url, false)),
            Go::Refused(why) => Err(why),
        }
    }

    fn step(&mut self, tab: &str, step: PageDo) -> Result<Value, String> {
        let t = self.tab_mut(tab)?;
        t.trouble = None;
        match (t.life, &step) {
            (Life::Unloaded, PageDo::Stop) => {}
            // It loads anew when it wakes, which is all that can be done for it.
            (Life::Unloaded, _) => t.life = Life::Awake,
            _ => {
                t.life = Life::Awake;
                if has_page(t) || matches!(step, PageDo::Back | PageDo::Forward) {
                    self.steps.push((tab.into(), step));
                }
            }
        }
        Ok(Value::Null)
    }

    fn add(&mut self, what: &Open, ask: &Ask) -> Result<Id, String> {
        let folder = what.place.as_ref().and_then(|p| self.folder(p.folder.as_deref()?));
        let window = match (&what.opener, &what.place) {
            (Some(opener), None) => self.known(opener)?.window.clone(),
            _ if folder.is_some() => folder.map(|f| f.window.clone()).unwrap_or_default(),
            (_, Some(Place { window: Some(window), .. })) => window.clone(),
            _ => ask.window.into(),
        };
        let space = self.window(&window).ok_or("That window is already closed.")?.space.clone();
        let mut tab = Tab {
            id: new_id(),
            title: title(&what.url),
            url: what.url.clone(),
            security: security(&what.url, ""),
            life: Life::Awake,
            zoom: 1.0,
            last_active: self.stamp(ask.now),
            window,
            space,
            ..Tab::default()
        };
        let id = tab.id.clone();
        let before = match (&what.opener, &what.place) {
            (Some(opener), None) => {
                let from = self.known(opener)?;
                (tab.space, tab.folder) = (from.space.clone(), from.folder.clone());
                self.after_links_of(opener)
            }
            _ if what.place.is_none() && ask.settings.get(&settings::tabs::NEW_TAB) == "next" => {
                let current = self.window(&tab.window).and_then(Window::shown).cloned();
                tab.folder = current.as_ref().and_then(|c| self.tab(c)).and_then(|t| t.folder.clone());
                current.and_then(|c| self.after(&c))
            }
            _ => None,
        };
        self.insert(tab, before);
        if let Some(place) = &what.place {
            self.move_to(std::slice::from_ref(&id), &Place { window: None, ..place.clone() })?;
        }
        if let Some(opener) = &what.opener {
            self.state.openers.insert(id.clone(), opener.clone());
        }
        if !what.background {
            self.show(&id);
        }
        Ok(id)
    }

    /// Puts a new tab in its window's list, before another or at the end.
    fn insert(&mut self, tab: Tab, before: Option<Id>) {
        if let Some(w) = self.state.windows.iter_mut().find(|w| w.id == tab.window) {
            let at = before.and_then(|b| w.tabs.iter().position(|t| *t == b)).unwrap_or(w.tabs.len());
            w.tabs.insert(at, tab.id.clone());
        }
        self.state.tabs.insert(tab.id.clone(), tab);
    }

    /// The tab that follows this one in its window, whatever Space it is in.
    fn after(&self, tab: &str) -> Option<Id> {
        let window = self.window(&self.tab(tab)?.window)?;
        window.tabs.iter().skip_while(|t| *t != tab).nth(1).cloned()
    }

    /// The tab to put a new link of `opener` before: after the links it opened already, so they stand in the order they
    /// were clicked.
    fn after_links_of(&self, opener: &str) -> Option<Id> {
        let from = self.tab(opener)?;
        let tabs = &self.window(&from.window)?.tabs;
        let start = tabs.iter().position(|t| t == opener)? + 1;
        // A pinned tab's links can't stand next to it: they come first among the others.
        let loose = |id: &&Id| self.tab(id).is_some_and(|t| t.space == from.space && !t.pinned);
        let start = if from.pinned { tabs.iter().position(|t| loose(&t)).unwrap_or(tabs.len()).max(start) } else { start };
        let came_from = |id: &Id| {
            let mut up = self.state.openers.get(id);
            // A ring of openers can't form, but a wrong one must not hang VANTA.
            for _ in 0..100 {
                match up {
                    Some(o) if o == opener => return true,
                    Some(o) => up = self.state.openers.get(o),
                    None => return false,
                }
            }
            false
        };
        tabs[start..].iter().find(|t| !came_from(t)).cloned()
    }

    /// Makes it the tab of its window.
    pub(super) fn show(&mut self, tab: &str) {
        let Some(t) = self.state.tabs.get_mut(tab) else { return };
        t.snoozed_until = None;
        let (id, space, window) = (t.id.clone(), t.space.clone(), t.window.clone());
        if let Some(w) = self.state.windows.iter_mut().find(|w| w.id == window) {
            w.space = space.clone();
            w.active.insert(space, id);
        }
    }

    /// Going to an unrelated tab by hand ends the thread that started at an opener.
    fn forget_openers(&mut self, to: &str) {
        let Some(window) = self.tab(to).and_then(|t| self.window(&t.window)) else { return };
        let Some(from) = window.shown() else { return };
        let of = |id: &str| self.state.openers.get(id).map(String::as_str);
        let related = from == to || of(to) == Some(from) || of(from) == Some(to) || of(to).is_some() && of(to) == of(from);
        if !related {
            let here: HashSet<Id> = window.tabs.iter().cloned().collect();
            self.state.openers.retain(|tab, _| !here.contains(tab));
            self.state.back_to.retain(|tab, _| !here.contains(tab));
        }
    }

    /// Before these tabs leave their place: when one of them is shown there, another takes over.
    pub(super) fn choose_next(&mut self, leaving: &[Id]) {
        let leaving: HashSet<&Id> = leaving.iter().collect();
        let mut next = vec![];
        for w in &self.state.windows {
            for (space, active) in w.active.iter().filter(|(_, a)| leaving.contains(a)) {
                if let Some(tab) = self.next_after(w, space, active, &leaving) {
                    next.push((w.id.clone(), space.clone(), tab));
                }
            }
        }
        for (window, space, tab) in next {
            if let Some(w) = self.state.windows.iter_mut().find(|w| w.id == window) {
                w.active.insert(space, tab);
            }
        }
    }

    fn next_after(&self, window: &Window, space: &str, tab: &Id, leaving: &HashSet<&Id>) -> Option<Id> {
        let stays = |id: &&Id| !leaving.contains(id);
        // The rest of the split is on the screen already.
        if let Some(other) = self.split_of(tab).and_then(|s| s.tabs.iter().find(stays)) {
            return Some(other.clone());
        }
        let list = self.listed_in(window, space);
        let at = list.iter().position(|t| t.id == *tab)?;
        // From near to far, the right side first.
        let right = list[at + 1..].iter();
        let near: Vec<&&Tab> = right.chain(list[..at].iter().rev()).filter(|t| !leaving.contains(&t.id)).collect();
        let pick = |fits: &dyn Fn(&Tab) -> bool| near.iter().find(|t| fits(t)).map(|t| t.id.clone());
        if let Some(from) = self.state.back_to.get(tab).and_then(|from| pick(&|t| t.id == *from)) {
            return Some(from);
        }
        let opener = self.state.openers.get(tab);
        let opener_of = |t: &Tab| self.state.openers.get(&t.id);
        let folder = &self.tab(tab)?.folder;
        // Links opened from this tab, then the other links of the page it came from, then that page.
        pick(&|t| opener_of(t) == Some(tab))
            .or_else(|| opener.and_then(|o| pick(&|t| opener_of(t) == Some(o))))
            .or_else(|| opener.and_then(|o| pick(&|t| t.id == *o)))
            .or_else(|| folder.as_ref().and_then(|_| pick(&|t| t.folder == *folder)))
            .or_else(|| pick(&|t| !self.is_tucked_away(t)))
            .or_else(|| pick(&|_| true))
    }

    /// In a folder that is closed, or whose parent is.
    fn is_tucked_away(&self, tab: &Tab) -> bool {
        self.path(tab.folder.as_deref()).iter().any(|f| self.folder(f).is_some_and(|f| f.collapsed))
    }

    /// Takes tabs out of their splits, except where a whole split goes together.
    pub(super) fn leave_splits(&mut self, tabs: &[Id]) {
        for split in &mut self.state.splits {
            if !split.tabs.iter().all(|t| tabs.contains(t)) {
                split.tabs.retain(|t| !tabs.contains(t));
            }
        }
    }

    /// Closes tabs and remembers them as one thing.
    pub(super) fn close(&mut self, tabs: &[Id], kind: ClosedKind, now: Millis) {
        let closed = self.remember(tabs, kind, now);
        self.choose_next(tabs);
        self.remove(tabs);
        self.push_closed(closed);
    }

    /// What it takes to bring these tabs back. Ghost tabs and empty new tabs are left out.
    pub(super) fn remember(&self, tabs: &[Id], kind: ClosedKind, now: Millis) -> Closed {
        let worth = |t: &&Tab| !self.is_ghost(&t.window) && t.url != NEW_TAB && t.url != "about:blank" && !t.url.is_empty();
        let place = |t: &Tab| {
            let at = self.window(&t.window).and_then(|w| w.tabs.iter().position(|id| *id == t.id)).unwrap_or(0);
            (at, super::changes::kept(t))
        };
        let mut kept: Vec<(usize, Tab)> = tabs.iter().filter_map(|id| self.tab(id)).filter(worth).map(place).collect();
        kept.sort_by_key(|(at, _)| *at);
        let whole = |s: &&Split| s.tabs.iter().all(|t| kept.iter().any(|(_, k)| k.id == *t));
        let splits = self.state.splits.iter().filter(whole).cloned().collect();
        let active = self.state.windows.iter().filter_map(Window::shown).find(|a| tabs.contains(a)).cloned();
        Closed { id: new_id(), at: now, kind, splits, tabs: kept, active, ..Closed::default() }
    }

    pub(super) fn push_closed(&mut self, closed: Closed) {
        // An empty folder is easily made again; a Space has a look of its own.
        if closed.tabs.is_empty() && closed.kind != ClosedKind::Space {
            return;
        }
        self.state.closed.push(Rc::new(closed));
        let extra = self.state.closed.len().saturating_sub(CLOSED);
        self.state.closed.drain(..extra);
    }

    pub(super) fn remove(&mut self, tabs: &[Id]) {
        let gone: HashSet<&Id> = tabs.iter().collect();
        for w in &mut self.state.windows {
            w.tabs.retain(|t| !gone.contains(t));
        }
        for id in tabs {
            self.state.tabs.remove(id);
            self.facts.remove(id);
            self.sounded.remove(id);
            self.state.back_to.remove(id);
            // What it opened counts as opened by whoever opened it.
            let above = self.state.openers.remove(id);
            let children: Vec<Id> = self.state.openers.iter().filter(|(_, o)| *o == id).map(|(t, _)| t.clone()).collect();
            for child in children {
                match &above {
                    Some(above) => _ = self.state.openers.insert(child, above.clone()),
                    None => _ = self.state.openers.remove(&child),
                }
            }
        }
    }

    fn reopen(&mut self, which: Option<&str>, ask: &Ask) -> Result<Value, String> {
        if self.is_ghost(ask.window) {
            return Err("A Ghost window doesn't keep what you close in it.".into());
        }
        let at = match which {
            Some(id) => self.state.closed.iter().position(|c| c.id == id),
            None => self.state.closed.len().checked_sub(1),
        };
        let at = at.ok_or("There is nothing to bring back.")?;
        let closed = (*self.state.closed.remove(at)).clone();
        let Closed { space, window, folders, splits, tabs, active, space_at, shown_in, .. } = closed;
        // Undo puts a Space back as it was, which is in the background when nobody was in it. Picked from the list, it is shown.
        let undone = space.as_ref().filter(|_| which.is_none() && space_at.is_some()).map(|s| s.id.clone());
        if let Some(space) = space.filter(|s| self.state.spaces.iter().all(|known| known.id != s.id)) {
            let end = self.state.spaces.len();
            self.state.spaces.insert(space_at.unwrap_or(end).min(end), space);
        }
        // A window comes back under a new id: the old one was a real window, and that is gone.
        let back = window.map(|w| {
            let id = self.new_window(false, &w.space);
            if let Some(new) = self.state.windows.iter_mut().find(|n| n.id == id) {
                new.place = w.place;
            }
            (w.id, id)
        });
        let window_now = |book: &Book, was: &str| match &back {
            Some((old, new)) if old == was => new.clone(),
            _ if book.window(was).is_some_and(|w| !w.ghost) => was.to_string(),
            _ => ask.window.to_string(),
        };
        for mut folder in folders.into_iter().filter(|f| self.folder(&f.id).is_none()).collect::<Vec<_>>() {
            folder.window = window_now(self, &folder.window);
            self.state.folders.push(folder);
        }
        let mut shown = active.filter(|a| tabs.iter().any(|(_, t)| t.id == *a)).or(tabs.last().map(|(_, t)| t.id.clone()));
        for (at, mut tab) in tabs {
            if self.tab(&tab.id).is_some() {
                shown = shown.filter(|s| *s != tab.id);
                continue;
            }
            tab.window = window_now(self, &tab.window);
            (tab.life, tab.snoozed_until) = (Life::Unloaded, None);
            // Its Space may be gone by now.
            if self.state.spaces.iter().all(|s| s.id != tab.space) {
                tab.space = self.window(&tab.window).map(|w| w.space.clone()).unwrap_or_default();
            }
            let before = self.window(&tab.window).and_then(|w| w.tabs.get(at)).cloned();
            self.insert(tab, before);
        }
        self.state.splits.extend(splits);
        if let Some(space) = undone {
            let home = shown.as_ref().and_then(|t| self.tab(t)).map(|t| t.window.clone());
            for w in &mut self.state.windows {
                if let Some(tab) = shown.clone().filter(|_| home.as_ref() == Some(&w.id)) {
                    w.active.insert(space.clone(), tab);
                }
                if shown_in.contains(&w.id) {
                    w.space = space.clone();
                }
            }
        } else if let Some(tab) = &shown {
            self.show(tab);
        }
        Ok(shown.into())
    }

    /// Moves tabs to a place. A place without a window or Space means the tabs' own, or the window's current one.
    fn move_to(&mut self, tabs: &[Id], place: &Place) -> Result<(), String> {
        let first = self.known(&tabs[0])?.clone();
        let folder = place.folder.as_ref().map(|id| self.folder(id).cloned().ok_or("That folder is already gone.")).transpose()?;
        if let Some(f) = &folder
            && (place.window.as_ref().is_some_and(|w| *w != f.window) || place.space.as_ref().is_some_and(|s| *s != f.space))
        {
            return Err("That folder is somewhere else.".into());
        }
        let window = folder.as_ref().map(|f| f.window.clone()).or(place.window.clone()).unwrap_or_else(|| first.window.clone());
        let target = self.window(&window).ok_or("That window is already closed.")?;
        let own = if window == first.window { first.space.clone() } else { target.space.clone() };
        let space = folder.as_ref().map(|f| f.space.clone()).or(place.space.clone()).unwrap_or(own);
        self.relocate(tabs, &window, &space, place.before.as_ref())?;
        for id in tabs {
            let t = self.tab_mut(id)?;
            // A pinned tab stands in front of the folders, never in one.
            (t.pinned, t.folder) = (place.pinned && folder.is_none(), place.folder.clone());
        }
        Ok(())
    }

    /// Moves tabs to a window and Space, in front of another tab or to the end, without touching their folders.
    pub(super) fn relocate(&mut self, tabs: &[Id], window: &str, space: &str, before: Option<&Id>) -> Result<(), String> {
        let target = self.window(window).ok_or("That window is already closed.")?;
        let ghost = target.ghost;
        if !(ghost && space == GHOST || !ghost && self.state.spaces.iter().any(|s| s.id == space)) {
            return Err(if ghost { "A Ghost window has no Spaces." } else { "That Space is already gone." }.into());
        }
        // Moving between them would carry a page from the private session into the normal one, or back.
        if tabs.iter().filter_map(|t| self.tab(t)).any(|t| self.is_ghost(&t.window) != ghost) {
            return Err("Ghost tabs stay in Ghost windows.".into());
        }
        // In front of a tab that moves along means in front of the next one that doesn't.
        let before = before.and_then(|b| target.tabs.iter().skip_while(|t| *t != b).find(|t| !tabs.contains(t)).cloned());
        let arrives: Vec<Id> = tabs.iter().filter(|t| self.tab(t).is_some_and(|t| t.window != window)).cloned().collect();
        let leaves: Vec<Id> =
            tabs.iter().filter(|t| self.tab(t).is_some_and(|t| t.window != window || t.space != space)).cloned().collect();
        let was_shown = self.state.windows.iter().flat_map(|w| w.active.values()).find(|a| leaves.contains(a)).cloned();
        self.choose_next(&leaves);
        self.leave_splits(tabs);
        for w in &mut self.state.windows {
            w.tabs.retain(|t| !tabs.contains(t));
        }
        for id in tabs {
            let t = self.tab_mut(id)?;
            (t.window, t.space) = (window.into(), space.into());
        }
        if let Some(w) = self.state.windows.iter_mut().find(|w| w.id == window) {
            let at = before.and_then(|b| w.tabs.iter().position(|t| *t == b)).unwrap_or(w.tabs.len());
            w.tabs.splice(at..at, tabs.iter().cloned());
            if let Some(shown) = &was_shown {
                w.active.insert(space.into(), shown.clone());
            }
        }
        // A tab dragged into another window is what the person looks at next.
        if !arrives.is_empty() {
            self.show(was_shown.as_ref().unwrap_or(&tabs[0]));
        }
        Ok(())
    }

    fn save_split(&mut self, split: &Split) -> Result<Value, String> {
        let old = self.state.splits.iter().find(|s| s.id == split.id).cloned();
        if old.is_none() && !split.id.is_empty() {
            return Err("That split is already gone.".into());
        }
        let tabs = self.existing(&split.tabs)?;
        if tabs.len() != split.tabs.len() || !(2..=4).contains(&tabs.len()) {
            return Err("A split shows two to four different tabs.".into());
        }
        let first = self.known(&tabs[0])?.clone();
        for id in &tabs {
            self.tab_mut(id)?.snoozed_until = None;
        }
        self.state.splits.retain(|s| s.id != split.id);
        for other in &mut self.state.splits {
            other.tabs.retain(|t| !tabs.contains(t));
        }
        if old.as_ref().is_none_or(|o| o.tabs != tabs) {
            // All of them stand together where the first one is.
            let place = Place {
                window: Some(first.window.clone()),
                space: Some(first.space.clone()),
                folder: first.folder.clone(),
                before: self.after(&first.id),
                pinned: first.pinned,
            };
            self.move_to(&tabs[1..], &place)?;
        }
        let id = if split.id.is_empty() { new_id() } else { split.id.clone() };
        self.state.splits.push(Split { id: id.clone(), tabs: tabs.clone(), ..split.clone() });
        let shown = self.window(&first.window).and_then(Window::shown);
        if old.is_none() && !shown.is_some_and(|s| tabs.contains(s)) {
            self.show(&tabs[0]);
        }
        Ok(id.into())
    }

    // ---- Windows ----

    pub(super) fn new_window(&mut self, ghost: bool, space: &str) -> Id {
        let space = match (ghost, self.state.spaces.iter().find(|s| s.id == space).or(self.state.spaces.first())) {
            (true, _) | (_, None) => GHOST.to_string(),
            (false, Some(space)) => space.id.clone(),
        };
        let id = new_id();
        self.state.windows.push(Window { id: id.clone(), ghost, space, ..Window::default() });
        id
    }

    /// A new window without tabs. `space` is the one to show; without it, the first.
    pub fn open_window(&mut self, ghost: bool, space: Option<&str>, now: Millis) -> (Id, Changes) {
        let mut id = Id::new();
        let changes = self.change_surely(now, |b| id = b.new_window(ghost, space.unwrap_or_default()));
        (id, changes)
    }

    /// Closes a window and its tabs. They can be reopened together, and its snoozed tabs move to another window. Don't
    /// call this for the last normal window: then VANTA is closing, and the book as it is now is what it starts with.
    pub fn close_window(&mut self, id: &str, now: Millis) -> Changes {
        self.change_surely(now, |b| b.take_window(id, now))
    }

    fn take_window(&mut self, id: &str, now: Millis) {
        let Some(window) = self.window(id).cloned() else { return };
        let other = self.state.windows.iter().find(|w| w.id != id && !w.ghost).map(|w| w.id.clone());
        let snoozed: Vec<Id> = window.tabs.iter().filter(|t| self.tab(t).is_some_and(|t| t.snoozed_until.is_some())).cloned().collect();
        if let Some(other) = other.filter(|_| !window.ghost) {
            for id in &snoozed {
                if let Some(t) = self.state.tabs.get_mut(id) {
                    t.window = other.clone();
                }
            }
            for w in &mut self.state.windows {
                w.tabs.retain(|t| !snoozed.contains(t));
                if w.id == other {
                    w.tabs.extend(snoozed.iter().cloned());
                }
            }
        }
        let tabs = self.window(id).map(|w| w.tabs.clone()).unwrap_or_default();
        let folders = self.state.folders.iter().filter(|f| f.window == id).cloned().collect();
        let closed = self.remember(&tabs, ClosedKind::Window, now);
        self.remove(&tabs);
        self.state.windows.retain(|w| w.id != id);
        if !window.ghost {
            self.push_closed(Closed { window: Some(Window { tabs: vec![], ..window }), folders, ..closed });
        }
    }

    /// For a start that doesn't continue where the person left off: the saved windows become closed ones, so they can be
    /// brought back. When tabs are snoozed, one new window waits with them in the book. It isn't in `windows_opened`,
    /// because no window is on the screen yet.
    pub fn set_session_aside(&mut self, now: Millis) -> Changes {
        let mut changes = self.change_surely(now, |b| {
            let old: Vec<Id> = b.state.windows.iter().map(|w| w.id.clone()).collect();
            if b.tabs().any(|t| t.snoozed_until.is_some()) {
                b.new_window(false, "");
            }
            for id in old {
                b.take_window(&id, now);
            }
        });
        changes.windows_opened.clear();
        changes
    }

    /// Where the window is on the screen, in the program's own words.
    pub fn set_place(&mut self, window: &str, place: Value) {
        if let Some(w) = self.state.windows.iter_mut().find(|w| w.id == window)
            && w.place != place
        {
            w.place = place;
            if !w.ghost {
                self.unsaved.insert((Table::Windows, w.id.clone()));
            }
        }
    }

    // ---- Snoozing ----

    /// When the next snoozed tab comes back.
    pub fn next_wake(&self) -> Option<Millis> {
        self.tabs().filter_map(|t| t.snoozed_until).min_by(f64::total_cmp)
    }

    /// Brings back every tab whose time has come. They are in `changes.woken`.
    pub fn wake_due(&mut self, now: Millis) -> Changes {
        let due = |t: &Tab| t.snoozed_until.is_some_and(|until| until <= now);
        let mut woken: Vec<Id> = self.tabs().filter(|t| due(t)).map(|t| t.id.clone()).collect();
        woken.sort();
        if woken.is_empty() {
            return Changes::default();
        }
        let mut changes = self.change_surely(now, |b| {
            for id in &woken {
                let stamp = b.stamp(now);
                if let Some(t) = b.state.tabs.get_mut(id) {
                    // Counts as used now, or it would be unloaded for having been away so long.
                    (t.snoozed_until, t.last_active) = (None, stamp);
                }
            }
        });
        changes.woken = woken;
        changes
    }

    /// VANTA or its engine ended again and again, and a page on the screen may be why: none of them loads before somebody
    /// asks for it. Until then they look like pages that stopped working, which have a key to load them again.
    pub fn hold(&mut self, now: Millis) -> Changes {
        self.change_surely(now, |b| {
            let shown: Vec<Id> = b.on_screen().into_iter().cloned().collect();
            for id in shown {
                if let Some(t) = b.state.tabs.get_mut(&id).filter(|t| has_page(t)) {
                    (t.life, t.trouble) = (Life::Unloaded, Some(Trouble::Crashed));
                }
            }
        })
    }

    /// The Spaces that are signed in separately, also those that can still be brought back. The engine's data of any other
    /// can go.
    pub fn apart(&self) -> HashSet<&Id> {
        let closed = self.state.closed.iter().filter_map(|c| c.space.as_ref());
        self.state.spaces.iter().chain(closed).filter(|s| s.isolated).map(|s| &s.id).collect()
    }

    /// Starts the session that was restored: every window's tab loads.
    pub fn begin(&mut self, now: Millis) -> Changes {
        self.change_surely(now, |_| {})
    }

    /// Times from a clock that was ahead would keep tabs awake until it gets there again.
    pub(super) fn trust_times(&mut self, now: Millis) {
        for t in self.state.tabs.values_mut() {
            t.last_active = if t.last_active.is_finite() { t.last_active.min(now) } else { 0.0 };
            self.latest = self.latest.max(t.last_active);
        }
    }
}

/// See `Book::hold`.
fn is_held(tab: &Tab) -> bool {
    tab.life == Life::Unloaded && tab.trouble == Some(Trouble::Crashed)
}

/// What a tab is called until its page says.
pub(super) fn title(url: &str) -> String {
    if url == NEW_TAB {
        return "New tab".into();
    }
    // `vanta://settings/tabs` is one of VANTA's own pages, and its first part is the page's name.
    let mut name = url.strip_prefix("vanta://").and_then(|rest| rest.split(['/', '?', '#']).next()).unwrap_or_default().chars();
    name.next().map_or_else(|| show_text(url), |first| first.to_uppercase().chain(name).collect())
}

pub(super) fn short(text: Option<&str>) -> Option<String> {
    let text: String = text?.trim().chars().filter(|c| !c.is_control()).take(200).collect();
    (!text.is_empty()).then_some(text)
}

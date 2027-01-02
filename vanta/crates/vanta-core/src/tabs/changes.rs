//! What a change did. It is found by comparing the book before and after, so nothing can be forgotten.
use super::{
    Closed, Window,
    book::{Book, State},
};
use crate::{
    address::{is_drawn, security},
    api::{
        Id,
        spaces::Space,
        tabs::{Folder, Life, Split, Tab},
    },
};
use serde::Serialize;
use std::{collections::BTreeSet, rc::Rc};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Changes {
    /// Send these windows their whole `tabs.state`.
    pub layout: BTreeSet<Id>,
    /// Send `tabs.tab` for these: something inside the tab changed, and its window isn't in `layout`.
    pub tabs: BTreeSet<Id>,
    /// Tabs that are new, and tabs that are gone: their page has to be destroyed.
    pub opened: Vec<Id>,
    pub closed: Vec<Id>,
    /// Windows that show another tab now, or none.
    pub active: Vec<(Id, Option<Id>)>,
    pub empty: Vec<Empty>,
    pub windows_opened: Vec<Id>,
    pub windows_closed: Vec<Id>,
    /// Send `spaces.changed`.
    pub spaces: bool,
    /// The list of closed things is different.
    pub closed_list: bool,
    /// What to do to web pages, in this order.
    pub pages: Vec<(Id, PageDo)>,
    /// Of those, the tabs whose `https` was a guess: when it can't be reached, `http` may be tried.
    pub guessed: Vec<Id>,
    /// Snoozed tabs that came back by themselves, to tell the person about.
    pub woken: Vec<Id>,
}

/// The window's current Space has no tab to show any more.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Empty {
    pub window: Id,
    /// Nor does any other Space in this window.
    pub all: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PageDo {
    /// Make the page and load this. The tab's `zoom` and `muted` apply to it.
    Load(String),
    /// Go here in the page there is, or make one. The interface draws a `vanta://` address itself.
    Go(String),
    Back,
    Forward,
    Reload {
        hard: bool,
    },
    Stop,
    Mute(bool),
    Zoom(f64),
    /// Freeze it. If the engine refuses, `update` the tab's `life` back to `Awake`.
    Sleep,
    Wake,
    /// Destroy the page and keep the tab.
    Unload,
}

/// The session as the store has it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Saved {
    pub windows: Vec<Window>,
    pub tabs: Vec<Tab>,
    pub folders: Vec<Folder>,
    pub splits: Vec<Split>,
    pub spaces: Vec<Space>,
    pub closed: Vec<Closed>,
    /// What couldn't be read, for the log.
    pub problems: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Table {
    Windows,
    Tabs,
    Folders,
    Splits,
    Spaces,
    Closed,
}

/// The rows to write since the last time. Ghost windows are never in it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Unsaved {
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub table: Table,
    pub id: Id,
    /// Its place in the list, for the kinds that have an order.
    pub position: i64,
    /// `None` deletes it.
    pub data: Option<String>,
}

/// A tab without what only matters while it runs.
pub(super) fn kept(tab: &Tab) -> Tab {
    Tab {
        life: Life::Unloaded,
        loading: false,
        can_back: false,
        can_forward: false,
        audible: false,
        camera: false,
        microphone: false,
        trouble: None,
        blocked: None,
        stage: None,
        // That is found out again with every load.
        security: security(&tab.url, ""),
        ..tab.clone()
    }
}

pub(super) fn has_page(tab: &Tab) -> bool {
    !is_drawn(&tab.url)
}

impl Book {
    pub(super) fn compare(&mut self, before: &State) -> Changes {
        let now = &self.state;
        let mut c = Changes::default();
        let old = |id: &str| before.windows.iter().find(|w| w.id == id);

        for w in &now.windows {
            let was = old(&w.id);
            if was.is_none() {
                c.windows_opened.push(w.id.clone());
            }
            if was.is_none_or(|was| was.tabs != w.tabs || was.space != w.space || was.shown() != w.shown()) {
                c.layout.insert(w.id.clone());
            }
            if was.and_then(Window::shown) != w.shown() {
                c.active.push((w.id.clone(), w.shown().cloned()));
            }
            let moved = was.is_some_and(|was| was.space != w.space || was.shown() != w.shown());
            if w.shown().is_none() && moved {
                c.empty.push(Empty { window: w.id.clone(), all: w.active.is_empty() });
            }
        }
        c.windows_closed = before.windows.iter().filter(|w| now.window(&w.id).is_none()).map(|w| w.id.clone()).collect();

        for (id, tab) in &now.tabs {
            let Some(was) = before.tabs.get(id) else { continue };
            let place = |t: &Tab| (t.window.clone(), t.space.clone(), t.folder.clone(), t.pinned);
            if place(was) != place(tab) {
                c.layout.extend([was.window.clone(), tab.window.clone()]);
            }
        }
        let folder_windows = |a: &[Folder], b: &[Folder]| -> Vec<Id> {
            a.iter().enumerate().filter(|(n, f)| b.get(*n) != Some(f)).map(|(_, f)| f.window.clone()).collect()
        };
        c.layout.extend(folder_windows(&now.folders, &before.folders));
        c.layout.extend(folder_windows(&before.folders, &now.folders));
        for (one, other) in [(now, before), (before, now)] {
            let changed = one.splits.iter().filter(|s| !other.splits.contains(s));
            c.layout.extend(changed.filter_map(|s| one.tabs.get(s.tabs.first()?)).map(|t| t.window.clone()));
        }
        c.layout.retain(|id| now.window(id).is_some());

        // In the order they stand in their windows, so the host makes pages in that order too.
        for tab in now.windows.iter().flat_map(|w| &w.tabs).filter_map(|id| now.tabs.get(id)) {
            let was = before.tabs.get(&tab.id);
            if was.is_none() {
                c.opened.push(tab.id.clone());
            } else if was != Some(tab) && !c.layout.contains(&tab.window) {
                c.tabs.insert(tab.id.clone());
            }
            let life = was.map_or(Life::Unloaded, |was| was.life);
            let mut add = |step| c.pages.push((tab.id.clone(), step));
            // Only what has a page can sleep, and it has to wake before it can be left for one of VANTA's own.
            if (life, tab.life) == (Life::Asleep, Life::Awake) {
                add(PageDo::Wake);
            } else if has_page(tab) {
                match (life, tab.life) {
                    (Life::Unloaded, Life::Awake) => add(PageDo::Load(tab.url.clone())),
                    (Life::Awake, Life::Asleep) => add(PageDo::Sleep),
                    (Life::Awake | Life::Asleep, Life::Unloaded) => add(PageDo::Unload),
                    _ => {}
                }
            }
            if let Some(was) = was.filter(|_| life != Life::Unloaded && tab.life != Life::Unloaded) {
                if was.muted != tab.muted {
                    add(PageDo::Mute(tab.muted));
                }
                if was.zoom != tab.zoom {
                    add(PageDo::Zoom(tab.zoom));
                }
            }
        }
        c.closed = before.tabs.keys().filter(|id| !now.tabs.contains_key(*id)).cloned().collect();
        c.closed.sort();
        c.pages.append(&mut self.steps);
        c.guessed = std::mem::take(&mut self.guessed);
        c.spaces = now.spaces != before.spaces;
        c.closed_list = now.closed.len() != before.closed.len() || !now.closed.iter().zip(&before.closed).all(|(a, b)| Rc::ptr_eq(a, b));
        self.note_unsaved(before);
        c
    }

    /// Notes which rows are different now.
    pub(super) fn note_unsaved(&mut self, before: &State) {
        let now = &self.state;
        let mut rows: Vec<(Table, Id)> = vec![];
        for (one, other) in [(now, before), (before, now)] {
            let real = |window: &str| one.window(window).is_some_and(|w| !w.ghost);
            fn differ<'a, T: PartialEq>(a: &'a [T], b: &'a [T]) -> impl Iterator<Item = &'a T> {
                a.iter().enumerate().filter(|(n, x)| b.get(*n) != Some(x)).map(|(_, x)| x)
            }
            rows.extend(differ(&one.spaces, &other.spaces).map(|s| (Table::Spaces, s.id.clone())));
            rows.extend(differ(&one.windows, &other.windows).filter(|w| !w.ghost).map(|w| (Table::Windows, w.id.clone())));
            rows.extend(differ(&one.folders, &other.folders).filter(|f| real(&f.window)).map(|f| (Table::Folders, f.id.clone())));
            let saved = |s: &&Split| s.tabs.first().and_then(|t| one.tabs.get(t)).is_some_and(|t| real(&t.window));
            rows.extend(differ(&one.splits, &other.splits).filter(saved).map(|s| (Table::Splits, s.id.clone())));
            let closed = one.closed.iter().filter(|c| !other.closed.iter().any(|o| Rc::ptr_eq(c, o)));
            rows.extend(closed.map(|c| (Table::Closed, c.id.clone())));
            let tabs = one.tabs.values().filter(|t| real(&t.window));
            let changed = tabs.filter(|t| match other.tabs.get(&t.id) {
                Some(o) => *t != o && kept(t) != kept(o),
                None => true,
            });
            rows.extend(changed.map(|t| (Table::Tabs, t.id.clone())));
        }
        self.unsaved.extend(rows);
    }

    /// What has to be written since the last call, or `None` when nothing has. When writing fails, give it back to
    /// `keep_unsaved`.
    pub fn unsaved(&mut self) -> Option<Unsaved> {
        // Plain structs of text and numbers: there is nothing in them that JSON can't hold.
        #[allow(clippy::expect_used)]
        fn json<T: Serialize>(what: &T) -> String {
            serde_json::to_string(what).expect("a row is plain data")
        }
        fn row<T: Serialize>(list: &[T], is: impl Fn(&T) -> bool) -> Option<(i64, String)> {
            let at = list.iter().position(is)?;
            Some((at as i64, json(&list[at])))
        }
        let now = &self.state;
        let real = |window: &str| now.window(window).is_some_and(|w| !w.ghost);
        let rows = self.unsaved.iter().map(|(table, id)| {
            let found = match table {
                Table::Windows => row(&now.windows, |w| w.id == *id && !w.ghost),
                Table::Folders => row(&now.folders, |f| f.id == *id && real(&f.window)),
                Table::Spaces => row(&now.spaces, |s| s.id == *id),
                Table::Splits => {
                    row(&now.splits, |s| s.id == *id && s.tabs.first().and_then(|t| now.tabs.get(t)).is_some_and(|t| real(&t.window)))
                }
                Table::Closed => now.closed.iter().find(|c| c.id == *id).map(|c| (0, json(&**c))),
                Table::Tabs => now.tabs.get(id).filter(|t| real(&t.window)).map(|t| (0, json(&kept(t)))),
            };
            let (position, data) = found.map_or((0, None), |(position, data)| (position, Some(data)));
            Row { table: *table, id: id.clone(), position, data }
        });
        let rows: Vec<Row> = rows.collect();
        self.unsaved.clear();
        (!rows.is_empty()).then_some(Unsaved { rows })
    }

    /// Those rows weren't written after all. They are made again from what is true by then.
    pub fn keep_unsaved(&mut self, unsaved: &Unsaved) {
        self.unsaved.extend(unsaved.rows.iter().map(|r| (r.table, r.id.clone())));
    }
}

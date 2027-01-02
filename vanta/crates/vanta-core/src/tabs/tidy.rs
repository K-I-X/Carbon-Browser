//! The rules the book always keeps. Commands say what the person meant; this puts everything in its place afterwards, so
//! no command, and no damaged file, can leave a tree that makes no sense.
//!
//! - There is a Space. Every normal window shows one; a Ghost window shows none.
//! - Every tab stands in exactly one window's list and in a Space that exists.
//! - In a Space the pinned tabs come first, and the tabs of a folder (with the folders in it) stand together.
//! - A folder's parent is in the same window and Space, and no folder is inside itself.
//! - A split has two to four tabs that stand together in the same place.
//! - Where a Space has tabs to show in a window, one of them is its active tab.
use super::{Book, GHOST, changes::has_page};
use crate::{
    api::{
        Id, Millis,
        spaces::Space,
        tabs::{Life, Split, SplitShape, Tab},
    },
    new_id,
};
use std::collections::{BTreeMap, HashMap, HashSet};

impl Book {
    pub(super) fn tidy(&mut self) {
        self.tidy_folders();
        self.tidy_tabs();
        self.tidy_splits();
        self.tidy_order();
        self.tidy_active();
    }

    /// For what comes from a file: ids that are there twice, tabs without a window and everything else that can be wrong.
    pub(super) fn repair(&mut self, now: Millis) {
        fn once<T>(list: &mut Vec<T>, id: impl Fn(&T) -> &Id) {
            let mut seen = HashSet::new();
            list.retain(|x| !id(x).is_empty() && seen.insert(id(x).clone()));
        }
        let s = &mut self.state;
        once(&mut s.windows, |w| &w.id);
        once(&mut s.folders, |f| &f.id);
        once(&mut s.splits, |x| &x.id);
        once(&mut s.spaces, |x| &x.id);
        once(&mut s.closed, |c| &c.id);
        s.spaces.retain(|x| x.id != GHOST);
        s.closed.sort_by(|a, b| a.at.total_cmp(&b.at));
        if s.spaces.is_empty() {
            s.spaces.push(Space { id: new_id(), name: "Personal".into(), ..Space::default() });
        }
        for w in &mut s.windows {
            w.ghost = false;
        }
        // A tab is where it says it is. When that window is missing, where a window says it has it.
        let real: HashSet<Id> = s.windows.iter().map(|w| w.id.clone()).collect();
        for w in &s.windows {
            for id in &w.tabs {
                if let Some(tab) = s.tabs.get_mut(id).filter(|t| !real.contains(&t.window)) {
                    tab.window = w.id.clone();
                }
            }
        }
        let homeless: Vec<Id> = s.tabs.values().filter(|t| !real.contains(&t.window)).map(|t| t.id.clone()).collect();
        if !homeless.is_empty() {
            if s.windows.is_empty() {
                s.windows.push(super::Window { id: new_id(), ..Default::default() });
            }
            for id in homeless {
                let window = s.windows[0].id.clone();
                if let Some(tab) = s.tabs.get_mut(&id) {
                    tab.window = window;
                }
            }
        }
        for t in s.tabs.values_mut() {
            t.life = if has_page(t) { Life::Unloaded } else { Life::Awake };
            if !(0.25..=5.0).contains(&t.zoom) {
                t.zoom = 1.0;
            }
        }
        self.trust_times(now);
        self.tidy();
        // A window without tabs is nothing to come back to.
        self.state.windows.retain(|w| !w.tabs.is_empty());
        self.tidy();
    }

    fn tidy_folders(&mut self) {
        let s = &mut self.state;
        let windows: HashMap<&str, bool> = s.windows.iter().map(|w| (w.id.as_str(), w.ghost)).collect();
        let first = s.spaces[0].id.clone();
        s.folders.retain(|f| windows.contains_key(f.window.as_str()));
        for f in &mut s.folders {
            let ghost = windows[f.window.as_str()];
            if ghost {
                f.space = GHOST.into();
            } else if s.spaces.iter().all(|x| x.id != f.space) {
                f.space = first.clone();
            }
        }
        // Cut the ties to a parent that is missing or somewhere else, then every ring that is left.
        let place: HashMap<Id, (Id, Id)> = s.folders.iter().map(|f| (f.id.clone(), (f.window.clone(), f.space.clone()))).collect();
        for f in &mut s.folders {
            if f.parent.as_ref().is_some_and(|p| place.get(p) != Some(&(f.window.clone(), f.space.clone()))) {
                f.parent = None;
            }
        }
        for n in 0..s.folders.len() {
            let parents: HashMap<&str, Option<&str>> = s.folders.iter().map(|f| (f.id.as_str(), f.parent.as_deref())).collect();
            let mut up = s.folders[n].parent.as_deref();
            let mut steps = 0;
            while let Some(id) = up.filter(|id| *id != s.folders[n].id && steps <= s.folders.len()) {
                up = parents.get(id).copied().flatten();
                steps += 1;
            }
            if up.is_some() {
                s.folders[n].parent = None;
            }
        }
    }

    fn tidy_tabs(&mut self) {
        let s = &mut self.state;
        let windows: HashMap<&str, (bool, &str)> = s.windows.iter().map(|w| (w.id.as_str(), (w.ghost, w.space.as_str()))).collect();
        let folders: HashMap<&str, (&str, &str)> =
            s.folders.iter().map(|f| (f.id.as_str(), (f.window.as_str(), f.space.as_str()))).collect();
        let spaces: HashSet<&str> = s.spaces.iter().map(|x| x.id.as_str()).collect();
        for t in s.tabs.values_mut() {
            let Some((ghost, shown)) = windows.get(t.window.as_str()) else { continue };
            if *ghost {
                t.space = GHOST.into();
            } else if !spaces.contains(t.space.as_str()) {
                t.space = if spaces.contains(shown) { shown.to_string() } else { s.spaces[0].id.clone() };
            }
            let fits = t.folder.as_ref().is_some_and(|f| folders.get(f.as_str()) == Some(&(t.window.as_str(), t.space.as_str())));
            if t.pinned || !fits {
                t.folder = None;
            }
        }
    }

    fn tidy_splits(&mut self) {
        let s = &mut self.state;
        let mut taken = HashSet::new();
        for split in &mut s.splits {
            let place = |t: &Tab| (t.window.clone(), t.space.clone(), t.folder.clone(), t.pinned);
            let mut first = None;
            split.tabs.retain(|id| {
                let Some(tab) = s.tabs.get(id).filter(|t| t.snoozed_until.is_none()) else { return false };
                *first.get_or_insert_with(|| place(tab)) == place(tab) && taken.insert(id.clone())
            });
            split.tabs.truncate(4);
            fit(split);
        }
        s.splits.retain(|split| split.tabs.len() >= 2);
    }

    fn tidy_order(&mut self) {
        let mut orders = vec![];
        for w in &self.state.windows {
            let mut seen = HashSet::new();
            let mut list: Vec<&Tab> = w.tabs.iter().filter(|id| seen.insert(*id)).filter_map(|id| self.tab(id)).filter(|t| t.window == w.id).collect();
            if list.len() < self.state.tabs.len() {
                // Tabs that no list has (only after damage), in an order that is the same every time.
                let mut lost: Vec<&Tab> = self.tabs().filter(|t| t.window == w.id && !seen.contains(&t.id)).collect();
                lost.sort_by(|a, b| a.id.cmp(&b.id));
                list.extend(lost);
            }
            let space = |t: &Tab| self.state.spaces.iter().position(|s| s.id == t.space);
            list.sort_by_key(|t| (space(t), !t.pinned));
            let mut paths: HashMap<Option<&Id>, Vec<Id>> = HashMap::new();
            for t in &list {
                paths.entry(t.folder.as_ref()).or_insert_with(|| self.path(t.folder.as_deref()));
            }
            let splits: HashMap<&Id, &Split> = self.state.splits.iter().flat_map(|s| s.tabs.iter().map(move |t| (t, s))).collect();
            let mut order = Vec::with_capacity(list.len());
            let same_block = |a: &&Tab, b: &&Tab| a.space == b.space && a.pinned == b.pinned;
            for block in list.chunk_by(same_block) {
                together(block, 0, &paths, &splits, &mut order);
            }
            orders.push(order);
        }
        for (w, order) in self.state.windows.iter_mut().zip(orders) {
            w.tabs = order;
        }
    }

    fn tidy_active(&mut self) {
        let mut fixed = vec![];
        for w in &self.state.windows {
            let space = match (w.ghost, self.state.spaces.iter().any(|s| s.id == w.space)) {
                (true, _) => GHOST.to_string(),
                (false, true) => w.space.clone(),
                // Of a window that lost its Space, show one where it has tabs.
                (false, false) => w.tabs.first().and_then(|t| self.tab(t)).map_or(self.state.spaces[0].id.clone(), |t| t.space.clone()),
            };
            let mut shown: BTreeMap<Id, &Tab> = BTreeMap::new();
            for tab in w.tabs.iter().filter_map(|id| self.tab(id)).filter(|t| t.snoozed_until.is_none()) {
                let best = shown.entry(tab.space.clone()).or_insert(tab);
                let is_active = |t: &Tab| w.active.get(&t.space) == Some(&t.id);
                // Without a valid choice, the one used last.
                if !is_active(best) && (is_active(tab) || tab.last_active > best.last_active) {
                    *best = tab;
                }
            }
            let active: BTreeMap<Id, Id> = shown.into_iter().map(|(space, tab)| (space, tab.id.clone())).collect();
            fixed.push((space, active));
        }
        for (w, (space, active)) in self.state.windows.iter_mut().zip(fixed) {
            (w.space, w.active) = (space, active);
        }
    }
}

/// Gives the split a shape for its number of pages, and dividers that leave every page some room.
fn fit(split: &mut Split) {
    split.shape = match (split.tabs.len(), split.shape) {
        (4, _) => SplitShape::Grid,
        (3, SplitShape::Grid) => SplitShape::MainLeft,
        (2, SplitShape::Grid | SplitShape::MainLeft) => SplitShape::Columns,
        (_, shape) => shape,
    };
    let in_a_row = split.tabs.len() == 3 && split.shape != SplitShape::MainLeft;
    let even: &[f64] = if in_a_row { &[1.0 / 3.0, 2.0 / 3.0] } else { &[0.5, 0.5] };
    let wanted = if split.tabs.len() == 2 { 1 } else { 2 };
    split.at.truncate(wanted);
    for at in &mut split.at {
        *at = if at.is_finite() { at.clamp(0.1, 0.9) } else { 0.5 };
    }
    split.at.extend(&even[split.at.len()..wanted]);
    if in_a_row && split.at[1] - split.at[0] < 0.1 {
        split.at = even.to_vec();
    }
}

/// Puts tabs of one folder, and of one split, next to each other, where the first of them is. `depth` is how many folders
/// deep this is.
fn together<'a>(tabs: &[&'a Tab], depth: usize, paths: &HashMap<Option<&Id>, Vec<Id>>, splits: &HashMap<&'a Id, &'a Split>, order: &mut Vec<Id>) {
    enum Group<'a> {
        Folder(Vec<&'a Tab>),
        Split(&'a Split),
        Tab(&'a Tab),
    }
    let mut groups: Vec<Group> = vec![];
    let mut at: HashMap<&Id, usize> = HashMap::new();
    for &tab in tabs {
        let folder = paths.get(&tab.folder.as_ref()).and_then(|path| path.get(depth));
        match (folder, splits.get(&tab.id)) {
            (Some(folder), _) => match at.get(folder) {
                Some(&n) => {
                    if let Group::Folder(list) = &mut groups[n] {
                        list.push(tab);
                    }
                }
                None => {
                    at.insert(folder, groups.len());
                    groups.push(Group::Folder(vec![tab]));
                }
            },
            (None, Some(split)) => {
                if !at.contains_key(&split.id) {
                    at.insert(&split.id, groups.len());
                    groups.push(Group::Split(split));
                }
            }
            (None, None) => groups.push(Group::Tab(tab)),
        }
    }
    for group in groups {
        match group {
            Group::Folder(list) => together(&list, depth + 1, paths, splits, order),
            Group::Split(split) => order.extend(split.tabs.iter().cloned()),
            Group::Tab(tab) => order.push(tab.id.clone()),
        }
    }
}

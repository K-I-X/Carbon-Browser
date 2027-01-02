use super::{changes::kept, *};
use crate::{
    api::{
        Id,
        spaces::{Space, SpacesCmd},
        tabs::{ClosedKind, Folder, Life, Place, Security, Split, SplitShape, Tab, TabsCmd, Trouble},
    },
    settings::Settings,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};

const HOUR: f64 = 3_600_000.0;

/// A book with one window, a clock that moves a second with every command, and short ways to say things.
struct Desk {
    book: Book,
    now: f64,
    window: Id,
    settings: Settings,
}

impl Desk {
    fn new() -> Desk {
        let mut book = Book::restore(Saved::default(), 1000.0);
        let (window, _) = book.open_window(false, None, 1000.0);
        Desk { book, now: 1000.0, window, settings: Settings::default() }
    }
    fn with<T>(&mut self, work: impl FnOnce(&mut Book, &Ask) -> T) -> T {
        self.now += 1000.0;
        work(&mut self.book, &Ask { window: &self.window, now: self.now, settings: &self.settings })
    }
    fn try_to(&mut self, cmd: TabsCmd) -> Result<Done, String> {
        self.with(|b, ask| b.apply(&cmd, ask))
    }
    fn run(&mut self, cmd: TabsCmd) -> Done {
        let what = format!("{cmd:?}");
        self.try_to(cmd).unwrap_or_else(|why| panic!("{what}: {why}"))
    }
    fn open(&mut self, url: &str) -> Id {
        id(self.run(TabsCmd::Open { url: Some(format!("https://{url}/")), background: false, place: None }))
    }
    fn link(&mut self, from: &str, url: &str) -> Id {
        let what = Open { url: format!("https://{url}/"), opener: Some(from.into()), background: true, place: None };
        id(self.with(|b, ask| b.open(&what, ask)).unwrap())
    }
    fn go(&mut self, tab: &str) {
        self.run(TabsCmd::Activate { tab: tab.into() });
    }
    fn close(&mut self, tabs: &[&Id]) -> Done {
        self.run(TabsCmd::Close { tabs: tabs.iter().map(|t| t.to_string()).collect() })
    }
    fn folder(&mut self, name: &str, parent: Option<&Id>) -> Id {
        id(self.run(TabsCmd::SaveFolder { folder: Folder { name: name.into(), parent: parent.cloned(), ..Folder::default() } }))
    }
    fn put(&mut self, tabs: &[&Id], place: Place) {
        self.run(TabsCmd::Move { tabs: tabs.iter().map(|t| t.to_string()).collect(), place });
    }
    fn split(&mut self, tabs: &[&Id]) -> Id {
        id(self.run(TabsCmd::Split { split: Split { tabs: tabs.iter().map(|t| t.to_string()).collect(), ..Split::default() } }))
    }
    fn space(&mut self, name: &str) -> Id {
        let cmd = SpacesCmd::Save { space: Space { name: name.into(), ..Space::default() } };
        id(self.with(|b, ask| b.apply_spaces(&cmd, ask)).unwrap())
    }
    fn switch(&mut self, space: &str) -> Changes {
        self.with(|b, ask| b.apply_spaces(&SpacesCmd::Switch { space: space.into() }, ask)).unwrap().changes
    }
    fn active(&self) -> Option<Id> {
        self.book.window(&self.window).unwrap().shown().cloned()
    }
    /// The window's sites in order, such as "a b c".
    fn order(&self) -> String {
        self.order_in(&self.window)
    }
    fn order_in(&self, window: &str) -> String {
        let site = |t: &Tab| t.url.trim_start_matches("https://").trim_end_matches('/').trim_end_matches(".com").to_string();
        self.book.state(window).tabs.iter().map(site).collect::<Vec<_>>().join(" ")
    }
}

fn id(done: Done) -> Id {
    done.reply.as_str().unwrap().into()
}
fn in_folder(folder: &Id) -> Place {
    Place { folder: Some(folder.clone()), ..Place::default() }
}

// ---- Opening, closing and what is next ----

#[test]
fn new_tabs_go_last_or_next_and_links_go_beside_their_page() {
    let mut d = Desk::new();
    let a = d.open("a.com");
    d.open("b.com");
    d.link(&a, "l1.com");
    d.link(&a, "l2.com");
    assert_eq!(d.order(), "a l1 l2 b", "in the order they were clicked");
    assert_eq!(d.active().unwrap(), d.book.state(&d.window).tabs[3].id, "a link in the background doesn't switch");
    d.settings.set("tabs.newTab", &json!("next")).unwrap();
    d.go(&a);
    d.open("n.com");
    assert_eq!(d.order(), "a n l1 l2 b");
}

#[test]
fn links_of_a_pinned_tab_stand_first_among_the_others() {
    let mut d = Desk::new();
    let p = d.open("p.com");
    d.run(TabsCmd::Pin { tab: p.clone(), on: true });
    let q = d.open("q.com");
    d.run(TabsCmd::Pin { tab: q, on: true });
    d.open("a.com");
    d.link(&p, "l1.com");
    d.link(&p, "l2.com");
    assert_eq!(d.order(), "p q l1 l2 a");
}

#[test]
fn closing_a_link_goes_to_its_sisters_and_then_to_the_page_it_came_from() {
    let mut d = Desk::new();
    let a = d.open("a.com");
    d.open("b.com");
    d.go(&a);
    let l1 = d.link(&a, "l1.com");
    let l2 = d.link(&a, "l2.com");
    d.go(&l1);
    d.close(&[&l1]);
    assert_eq!(d.active(), Some(l2.clone()));
    d.close(&[&l2]);
    assert_eq!(d.active(), Some(a), "not b, which is to the right");
}

#[test]
fn closing_a_page_goes_to_the_links_opened_from_it() {
    let mut d = Desk::new();
    d.open("x.com");
    let a = d.open("a.com");
    d.open("b.com");
    let l = d.link(&a, "l.com");
    d.go(&a);
    d.close(&[&a]);
    assert_eq!(d.active(), Some(l));
}

#[test]
fn a_new_tab_closed_again_goes_back_but_not_after_going_elsewhere() {
    let mut d = Desk::new();
    let (a, b) = (d.open("a.com"), d.open("b.com"));
    let c = d.open("c.com");
    d.go(&a);
    let n = d.open("n.com");
    d.close(&[&n]);
    assert_eq!(d.active(), Some(a.clone()), "where the person was");
    let n = d.open("n.com");
    d.go(&b);
    d.go(&n);
    d.close(&[&n]);
    assert_eq!(d.active(), Some(c), "the neighbour, since the thread was broken");
}

#[test]
fn without_an_opener_the_right_neighbour_is_next_then_the_left() {
    let mut d = Desk::new();
    let (a, b, c) = (d.open("a.com"), d.open("b.com"), d.open("c.com"));
    d.go(&a);
    d.go(&b);
    d.close(&[&b]);
    assert_eq!(d.active(), Some(c.clone()));
    d.close(&[&c]);
    assert_eq!(d.active(), Some(a.clone()));
    let done = d.close(&[&a]);
    assert_eq!(d.active(), None);
    assert_eq!(done.changes.empty, [Empty { window: d.window.clone(), all: true }]);
    assert_eq!(d.try_to(TabsCmd::Close { tabs: vec![a] }).unwrap_err(), "That tab is already closed.");
}

#[test]
fn closing_in_a_folder_stays_in_it_and_avoids_closed_folders() {
    let mut d = Desk::new();
    let (a, b, c, e) = (d.open("a.com"), d.open("b.com"), d.open("c.com"), d.open("e.com"));
    let f = d.folder("F", None);
    d.put(&[&a, &b], in_folder(&f));
    assert_eq!(d.order(), "c e a b");
    d.go(&c);
    d.go(&a);
    d.go(&b);
    d.close(&[&b]);
    assert_eq!(d.active(), Some(a.clone()));
    let folder = Folder { collapsed: true, ..d.book.state(&d.window).folders[0].clone() };
    d.run(TabsCmd::SaveFolder { folder });
    d.go(&c);
    d.go(&e);
    d.close(&[&e]);
    assert_eq!(d.active(), Some(c), "a is to the right, but out of sight");
}

#[test]
fn closing_several_at_once_skips_the_ones_that_go_too() {
    let mut d = Desk::new();
    let (a, b, c, e) = (d.open("a.com"), d.open("b.com"), d.open("c.com"), d.open("e.com"));
    d.go(&a);
    d.go(&b);
    let done = d.close(&[&b, &c]);
    assert_eq!(d.active(), Some(e.clone()));
    assert_eq!(done.changes.active, [(d.window.clone(), Some(e))]);
    assert_eq!(done.changes.closed.len(), 2);
}

// ---- Bringing back ----

#[test]
fn what_was_closed_together_comes_back_together_in_its_places() {
    let mut d = Desk::new();
    let (a, b, c, e) = (d.open("a.com"), d.open("b.com"), d.open("c.com"), d.open("e.com"));
    let f = d.folder("F", None);
    d.put(&[&b], in_folder(&f));
    d.put(&[&c, &e], Place::default());
    assert_eq!(d.order(), "a b c e");
    d.go(&b);
    d.close(&[&b, &c]);
    let list = d.book.closed();
    assert_eq!((list.len(), list[0].tabs, list[0].kind), (1, 2, ClosedKind::Tabs));
    let done = d.run(TabsCmd::Reopen { closed: None });
    assert_eq!(d.order(), "a b c e");
    assert_eq!(d.active(), Some(b.clone()));
    assert_eq!(d.book.tab(&b).unwrap().folder, Some(f));
    assert_eq!(done.changes.pages, [(b.clone(), PageDo::Load("https://b.com/".into()))], "the other one loads when it is opened");
    assert_eq!(d.try_to(TabsCmd::Reopen { closed: None }).unwrap_err(), "There is nothing to bring back.");
    let _ = a;
}

#[test]
fn empty_tabs_and_ghost_tabs_are_not_remembered() {
    let mut d = Desk::new();
    d.open("a.com");
    let n = id(d.run(TabsCmd::Open { url: None, background: false, place: None }));
    d.close(&[&n]);
    assert!(d.book.closed().is_empty());
    let (ghost, _) = d.book.open_window(true, None, d.now);
    d.window = ghost;
    let g = d.open("g.com");
    d.close(&[&g]);
    assert!(d.book.closed().is_empty());
    assert!(d.try_to(TabsCmd::Reopen { closed: None }).is_err());
}

#[test]
fn a_window_comes_back_whole() {
    let mut d = Desk::new();
    d.open("a.com");
    let first = d.window.clone();
    let (second, _) = d.book.open_window(false, None, d.now);
    d.window = second.clone();
    let (x, y, z) = (d.open("x.com"), d.open("y.com"), d.open("z.com"));
    let f = d.folder("F", None);
    d.put(&[&x], in_folder(&f));
    let s = d.split(&[&y, &z]);
    d.book.set_place(&second, json!({"x": 5}));
    d.go(&z);
    let changes = d.book.close_window(&second, d.now);
    assert_eq!(changes.windows_closed, std::slice::from_ref(&second));
    assert_eq!(d.book.windows().len(), 1);
    d.window = first;
    let done = d.run(TabsCmd::Reopen { closed: None });
    let back = done.changes.windows_opened[0].clone();
    assert_ne!(back, second);
    assert_eq!(d.order_in(&back), "y z x");
    let state = d.book.state(&back);
    assert_eq!((state.active, state.folders.len(), state.splits.len()), (Some(z), 1, 1));
    assert_eq!(state.splits[0].id, s);
    assert_eq!(d.book.window(&back).unwrap().place, json!({"x": 5}));
}

// ---- Folders ----

#[test]
fn folders_nest_and_keep_their_tabs_together() {
    let mut d = Desk::new();
    let (a, b, c) = (d.open("a.com"), d.open("b.com"), d.open("c.com"));
    let f = d.folder("F", None);
    let g = d.folder("G", Some(&f));
    d.put(&[&a], in_folder(&g));
    d.put(&[&c], in_folder(&f));
    assert_eq!(d.order(), "b a c");
    // Dropped between the two tabs of a folder, but not into it.
    d.put(&[&b], Place { before: Some(c.clone()), ..Place::default() });
    assert_eq!(d.order(), "a c b");
    let folder = |d: &Desk, id: &Id| d.book.state(&d.window).folders.iter().find(|f| f.id == *id).cloned();
    let inside_itself = TabsCmd::MoveFolder { folder: f.clone(), place: in_folder(&g) };
    assert_eq!(d.try_to(inside_itself).unwrap_err(), "A folder can't go inside itself.");
    d.run(TabsCmd::RemoveFolder { folder: f.clone(), close_tabs: false });
    assert_eq!(folder(&d, &g).unwrap().parent, None);
    assert_eq!((d.book.tab(&a).unwrap().folder.clone(), d.book.tab(&c).unwrap().folder.clone()), (Some(g.clone()), None));
    d.run(TabsCmd::RemoveFolder { folder: g.clone(), close_tabs: true });
    assert_eq!(d.order(), "c b");
    assert_eq!(d.book.closed()[0].title, "G");
    d.run(TabsCmd::Reopen { closed: None });
    assert_eq!(d.book.tab(&a).unwrap().folder, Some(g));
    assert_eq!(d.order(), "a c b");
}

#[test]
fn a_folder_moves_with_everything_in_it() {
    let mut d = Desk::new();
    let (a, b, c) = (d.open("a.com"), d.open("b.com"), d.open("c.com"));
    let f = d.folder("F", None);
    let g = d.folder("G", Some(&f));
    d.put(&[&b], in_folder(&f));
    d.put(&[&c], in_folder(&g));
    d.run(TabsCmd::MoveFolder { folder: f.clone(), place: Place { before: Some(a.clone()), ..Place::default() } });
    assert_eq!(d.order(), "b c a");
    let (other, _) = d.book.open_window(false, None, d.now);
    let done = d.run(TabsCmd::MoveFolder { folder: f.clone(), place: Place { window: Some(other.clone()), ..Place::default() } });
    assert_eq!((d.order(), d.order_in(&other)), ("a".into(), "b c".into()));
    assert_eq!(d.book.state(&other).folders.len(), 2);
    assert_eq!(done.changes.layout, [d.window.clone(), other.clone()].into());
    assert!(done.changes.opened.is_empty() && done.changes.closed.is_empty(), "the pages stay as they are");
    let work = d.space("Work");
    d.run(TabsCmd::MoveFolder { folder: g.clone(), place: Place { space: Some(work.clone()), ..Place::default() } });
    assert_eq!(d.book.tab(&c).unwrap().space, work);
    assert_eq!(d.book.tab(&c).unwrap().folder, Some(g));
}

#[test]
fn a_tab_cant_go_to_a_folder_of_another_window_by_mistake() {
    let mut d = Desk::new();
    let a = d.open("a.com");
    let f = d.folder("F", None);
    let (other, _) = d.book.open_window(false, None, d.now);
    let wrong = TabsCmd::Move { tabs: vec![a.clone()], place: Place { window: Some(other), folder: Some(f.clone()), ..Place::default() } };
    assert!(d.try_to(wrong).is_err());
    let gone = TabsCmd::Move { tabs: vec![a], place: in_folder(&"nope".into()) };
    assert_eq!(d.try_to(gone).unwrap_err(), "That folder is already gone.");
}

// ---- Pinning, moving, detaching ----

#[test]
fn pinned_tabs_come_first_and_leave_their_folder() {
    let mut d = Desk::new();
    let (a, b, c) = (d.open("a.com"), d.open("b.com"), d.open("c.com"));
    let f = d.folder("F", None);
    d.put(&[&c], in_folder(&f));
    d.run(TabsCmd::Pin { tab: c.clone(), on: true });
    d.run(TabsCmd::Pin { tab: b.clone(), on: true });
    assert_eq!(d.order(), "c b a");
    assert_eq!(d.book.tab(&c).unwrap().folder, None);
    d.run(TabsCmd::Pin { tab: c.clone(), on: false });
    assert_eq!(d.order(), "b c a");
    d.put(&[&a], Place { pinned: true, before: Some(b), ..Place::default() });
    assert_eq!(d.order(), "a b c");
}

#[test]
fn moving_to_another_window_shows_the_tab_there_and_the_next_one_here() {
    let mut d = Desk::new();
    let (a, b, c) = (d.open("a.com"), d.open("b.com"), d.open("c.com"));
    d.go(&a);
    d.go(&b);
    let done = d.run(TabsCmd::Detach { tabs: vec![b.clone()], x: None, y: None });
    let other = id(done);
    assert_eq!(d.active(), Some(c));
    assert_eq!(d.book.window(&other).unwrap().shown(), Some(&b));
    let done = d.run(TabsCmd::Move { tabs: vec![b.clone()], place: Place { window: Some(d.window.clone()), before: Some(a), ..Place::default() } });
    assert_eq!(d.order(), "b a c");
    assert_eq!(done.changes.empty, [Empty { window: other.clone(), all: true }]);
    assert!(done.changes.pages.is_empty(), "nothing loads again");
}

#[test]
fn several_tabs_move_in_order_even_in_front_of_one_of_them() {
    let mut d = Desk::new();
    let t: Vec<Id> = ["a", "b", "c", "e", "f"].map(|s| d.open(&format!("{s}.com"))).into();
    d.put(&[&t[0], &t[3]], Place { before: Some(t[3].clone()), ..Place::default() });
    assert_eq!(d.order(), "b c a e f");
}

#[test]
fn ghost_tabs_stay_in_ghost_windows() {
    let mut d = Desk::new();
    let a = d.open("a.com");
    let (ghost, _) = d.book.open_window(true, None, d.now);
    let move_in = TabsCmd::Move { tabs: vec![a], place: Place { window: Some(ghost.clone()), ..Place::default() } };
    assert!(d.try_to(move_in).is_err());
    d.window = ghost;
    let g = d.open("g.com");
    assert_eq!(d.book.tab(&g).unwrap().space, GHOST);
    let done = d.run(TabsCmd::Detach { tabs: vec![g.clone()], x: None, y: None });
    assert!(d.book.window(&id(done)).unwrap().ghost);
    assert!(d.with(|b, ask| b.apply_spaces(&SpacesCmd::Switch { space: b.spaces()[0].id.clone() }, ask)).is_err());
}

// ---- Splits ----

#[test]
fn a_split_stands_together_and_wakes_all_its_pages() {
    let mut d = Desk::new();
    let t: Vec<Id> = ["a", "b", "c", "e"].map(|s| d.open(&format!("{s}.com"))).into();
    d.go(&t[1]);
    let s = d.split(&[&t[3], &t[0], &t[1]]);
    assert_eq!(d.order(), "c e a b");
    assert_eq!(d.active(), Some(t[1].clone()), "it was on the screen already");
    let state = d.book.state(&d.window);
    assert_eq!((state.splits[0].shape, state.splits[0].at.len()), (SplitShape::Columns, 2));
    assert_eq!(d.book.on_screen().len(), 3);
    let four = Split { id: s.clone(), tabs: t.clone(), shape: SplitShape::Rows, at: vec![0.0, 5.0] };
    d.run(TabsCmd::Split { split: four });
    let state = d.book.state(&d.window);
    assert_eq!((state.splits[0].shape, state.splits[0].at.clone()), (SplitShape::Grid, vec![0.1, 0.9]));
    d.go(&t[2]);
    d.close(&[&t[2]]);
    assert!([&t[0], &t[1], &t[3]].contains(&&d.active().unwrap()), "the split stays on the screen");
    assert_eq!(d.book.state(&d.window).splits[0].tabs.len(), 3);
    d.run(TabsCmd::Unsplit { split: s });
    assert!(d.book.state(&d.window).splits.is_empty());
}

#[test]
fn leaving_a_split_takes_only_that_page_out() {
    let mut d = Desk::new();
    let t: Vec<Id> = ["a", "b", "c"].map(|s| d.open(&format!("{s}.com"))).into();
    d.split(&[&t[0], &t[1], &t[2]]);
    d.run(TabsCmd::Pin { tab: t[0].clone(), on: true });
    assert_eq!(d.book.state(&d.window).splits[0].tabs, t[1..]);
    d.run(TabsCmd::Detach { tabs: t[1..].to_vec(), x: None, y: None });
    assert_eq!(d.book.tabs().filter(|t| d.book.on_screen().contains(&t.id)).count(), 3, "moved together, they stay a split");
    d.run(TabsCmd::Snooze { tabs: vec![t[1].clone()], until: Some(1e15) });
    assert!(d.book.windows().iter().all(|w| d.book.state(&w.id).splits.is_empty()), "one page isn't a split");
    assert!(d.try_to(TabsCmd::Split { split: Split { tabs: vec![t[0].clone(); 2], ..Split::default() } }).is_err());
}

// ---- Spaces ----

#[test]
fn every_space_keeps_its_own_tab() {
    let mut d = Desk::new();
    let (a, b) = (d.open("a.com"), d.open("b.com"));
    let home = d.book.spaces()[0].id.clone();
    let work = d.space("Work");
    let changes = d.switch(&work);
    assert_eq!((d.active(), changes.empty), (None, vec![Empty { window: d.window.clone(), all: false }]));
    let w = d.open("w.com");
    assert_eq!(d.book.tab(&w).unwrap().space, work);
    d.switch(&home);
    assert_eq!(d.active(), Some(b.clone()));
    d.put(&[&b], Place { space: Some(work.clone()), ..Place::default() });
    assert_eq!(d.active(), Some(a), "the window stays where it is");
    d.switch(&work);
    assert_eq!(d.active(), Some(b), "and there the moved tab is waiting");
}

#[test]
fn a_removed_space_comes_back_with_its_tabs() {
    let mut d = Desk::new();
    d.open("a.com");
    let work = d.space("Work");
    d.switch(&work);
    let w = d.open("w.com");
    let f = d.folder("F", None);
    d.put(&[&w], in_folder(&f));
    let cmd = SpacesCmd::Remove { space: work.clone() };
    let changes = d.with(|b, ask| b.apply_spaces(&cmd, ask)).unwrap().changes;
    assert!(changes.spaces && changes.closed == [w.clone()]);
    assert_eq!(d.order(), "a");
    assert!(d.with(|b, ask| b.apply_spaces(&SpacesCmd::Remove { space: b.spaces()[0].id.clone() }, ask)).is_err(), "the only one");
    assert_eq!(d.book.closed()[0].title, "Work");
    d.run(TabsCmd::Reopen { closed: None });
    assert_eq!(d.book.spaces()[1].id, work);
    let tab = d.book.tab(&w).unwrap();
    assert_eq!((tab.space.as_str(), tab.folder.as_ref()), (work.as_str(), Some(&f)));
    assert_eq!(d.active(), Some(w));
}

#[test]
fn undo_puts_a_removed_space_back_where_it_was_and_stays_on_the_page() {
    let mut d = Desk::new();
    let home = d.book.spaces()[0].id.clone();
    let (work, night) = (d.space("Work"), d.space("Night sky"));
    d.switch(&work);
    let (w, _) = (d.open("w.com"), d.open("v.com"));
    d.go(&w);
    d.switch(&night);
    let n = d.open("n.com");
    let remove = |d: &mut Desk, space: &Id| d.with(|b, ask| b.apply_spaces(&SpacesCmd::Remove { space: space.clone() }, ask)).unwrap();
    let order = |d: &Desk| d.book.spaces().iter().map(|s| s.id.clone()).collect::<Vec<_>>();
    remove(&mut d, &work);
    d.run(TabsCmd::Reopen { closed: None });
    assert_eq!(order(&d), [home.clone(), work.clone(), night.clone()]);
    assert_eq!(d.active(), Some(n.clone()), "still on the page that was being read");
    d.switch(&work);
    assert_eq!(d.active(), Some(w.clone()), "and there the same tab is in front");
    // Removed while standing in it, the person is taken back into it.
    remove(&mut d, &work);
    assert_eq!(d.active(), Some(n));
    d.run(TabsCmd::Reopen { closed: None });
    assert_eq!((order(&d), d.active()), (vec![home, work, night], Some(w)));
}

#[test]
fn a_space_searches_with_its_own_engine_and_is_checked() {
    let mut d = Desk::new();
    d.open("a.com");
    let home = d.book.spaces()[0].clone();
    let save = |d: &mut Desk, space| d.with(|b, ask| b.apply_spaces(&SpacesCmd::Save { space }, ask)).map(|_| ());
    let values = |v: Value| -> BTreeMap<String, Value> { serde_json::from_value(v).unwrap() };
    save(&mut d, Space { values: values(json!({"search.engine": "duckduckgo"})), ..home.clone() }).unwrap();
    let t = id(d.run(TabsCmd::Open { url: Some("otters".into()), background: false, place: None }));
    assert_eq!(d.book.tab(&t).unwrap().url, "https://duckduckgo.com/?q=otters");
    for bad in [
        Space { name: " ".into(), ..home.clone() },
        Space { color: Some("red".into()), ..home.clone() },
        Space { values: values(json!({"no.such": 1})), ..home.clone() },
        Space { isolated: true, ..home.clone() },
        Space { id: "gone".into(), ..home.clone() },
    ] {
        assert!(save(&mut d, bad).is_err());
    }
}

// ---- Addresses ----

#[test]
fn going_somewhere_is_read_as_typed() {
    let mut d = Desk::new();
    let a = d.open("a.com");
    let done = d.run(TabsCmd::Navigate { tab: a.clone(), url: "example.com".into() });
    assert_eq!(done.changes.pages, [(a.clone(), PageDo::Go("https://example.com/".into()))]);
    assert_eq!(done.changes.guessed, std::slice::from_ref(&a));
    let done = d.run(TabsCmd::Navigate { tab: a.clone(), url: "vanta://settings".into() });
    assert_eq!(d.book.tab(&a).unwrap().url, "vanta://settings");
    assert!(done.changes.tabs.contains(&a));
    let refused = d.try_to(TabsCmd::Navigate { tab: a.clone(), url: "javascript:alert(1)".into() });
    assert!(refused.unwrap_err().contains("doesn't run code"));
    let done = d.run(TabsCmd::Open { url: Some("localhost:3000".into()), background: false, place: None });
    assert!(done.changes.guessed.is_empty());
}

#[test]
fn a_tab_says_nothing_about_a_page_that_hasnt_arrived() {
    let mut d = Desk::new();
    let a = d.open("a.com");
    assert_eq!(d.book.tab(&a).unwrap().security, Security::Unknown);
    d.book.update(&a, d.now, |t| (t.security, t.life) = (Security::Secure, Life::Unloaded));
    d.open("b.com");
    d.run(TabsCmd::Navigate { tab: a.clone(), url: "http://c.com".into() });
    assert_eq!(d.book.tab(&a).unwrap().security, Security::Unknown, "what was known is about another page");
    // As the program opens what a page asks for.
    let what = Open { url: "about:blank".into(), opener: Some(a), background: false, place: None };
    let n = id(d.with(|b, ask| b.open(&what, ask)).unwrap());
    let tab = d.book.tab(&n).unwrap();
    assert_eq!((tab.url.as_str(), tab.title.as_str(), tab.security), ("about:blank", "about:blank", Security::Unknown));
    d.run(TabsCmd::Navigate { tab: n.clone(), url: "vanta://settings".into() });
    assert_eq!(d.book.tab(&n).unwrap().security, Security::Local);
}

#[test]
fn after_crashes_in_a_row_pages_wait_until_they_are_asked_for() {
    let mut d = Desk::new();
    let (a, b) = (d.open("a.com"), d.open("b.com"));
    let mut saved = Saved { windows: d.book.windows().to_vec(), spaces: d.book.spaces().to_vec(), ..Saved::default() };
    saved.tabs = d.book.tabs().map(kept).collect();
    d.book = Book::restore(saved, d.now);
    let life = |d: &Desk, tab: &Id| d.book.tab(tab).map(|t| (t.life, t.trouble)).unwrap();
    d.book.hold(d.now);
    assert!(d.book.begin(d.now).pages.is_empty());
    assert_eq!(life(&d, &b), (Life::Unloaded, Some(Trouble::Crashed)));
    let done = d.run(TabsCmd::Activate { tab: a.clone() });
    assert_eq!(done.changes.pages, [(a.clone(), PageDo::Load("https://a.com/".into()))], "the others load as ever");
    assert!(d.run(TabsCmd::Activate { tab: b.clone() }).changes.pages.is_empty());
    let done = d.run(TabsCmd::Reload { tab: b.clone(), hard: false });
    assert_eq!(done.changes.pages, [(b.clone(), PageDo::Load("https://b.com/".into()))]);
    assert_eq!(life(&d, &b), (Life::Awake, None));
}

#[test]
fn a_space_that_can_come_back_keeps_its_sign_ins() {
    let mut d = Desk::new();
    d.open("a.com");
    let save = SpacesCmd::Save { space: Space { name: "Bank".into(), isolated: true, ..Space::default() } };
    let bank = id(d.with(|b, ask| b.apply_spaces(&save, ask)).unwrap());
    d.space("Work");
    assert_eq!(d.book.apart(), HashSet::from([&bank]));
    d.with(|b, ask| b.apply_spaces(&SpacesCmd::Remove { space: bank.clone() }, ask)).unwrap();
    assert_eq!(d.book.apart(), HashSet::from([&bank]), "it can be undone");
    for n in 0..50 {
        let t = d.open(&format!("{n}.com"));
        d.close(&[&t]);
    }
    assert!(d.book.apart().is_empty(), "it has left the list of what was closed");
}

#[test]
fn a_page_cant_move_its_tab() {
    let mut d = Desk::new();
    let a = d.open("a.com");
    let changes = d.book.update(&a, d.now, |t| {
        t.title = "Hello".into();
        (t.window, t.pinned, t.folder) = ("elsewhere".into(), true, Some("f".into()));
    });
    assert_eq!(changes, Changes { tabs: [a.clone()].into(), ..Changes::default() });
    let t = d.book.tab(&a).unwrap();
    assert_eq!((t.title.as_str(), t.window == d.window, t.pinned, t.folder.clone()), ("Hello", true, false, None));
    assert_eq!(d.book.update(&a, d.now, |_| {}), Changes::default());
    assert_eq!(d.book.update("gone", d.now, |t| t.title.clear()), Changes::default());
}

#[test]
fn the_same_page_open_twice_is_found() {
    let mut d = Desk::new();
    let a = d.open("a.com");
    let a2 = d.open("www.a.com");
    d.open("b.com");
    d.run(TabsCmd::Open { url: None, background: false, place: None });
    d.run(TabsCmd::Open { url: None, background: false, place: None });
    assert_eq!(d.book.duplicates(&d.window), [[a2, a]]);
}

#[test]
fn the_order_of_use_is_exact_even_within_one_moment() {
    let mut d = Desk::new();
    let (a, b, c) = (d.open("a.com"), d.open("b.com"), d.open("c.com"));
    for tab in [&b, &a, &c, &a] {
        let ask = Ask { window: &d.window, now: 5.0, settings: &d.settings };
        d.book.apply(&TabsCmd::Activate { tab: tab.clone() }, &ask).unwrap();
    }
    assert_eq!(d.book.recent(&d.window), [a, c, b]);
}

// ---- Snoozing and resting ----

#[test]
fn a_snoozed_tab_hides_and_comes_back() {
    let mut d = Desk::new();
    let (a, b) = (d.open("a.com"), d.open("b.com"));
    assert!(d.try_to(TabsCmd::Snooze { tabs: vec![b.clone()], until: Some(d.now - 5.0) }).is_err());
    let until = d.now + HOUR;
    let done = d.run(TabsCmd::Snooze { tabs: vec![b.clone()], until: Some(until) });
    assert_eq!(d.active(), Some(a.clone()));
    assert_eq!(done.changes.pages, [(b.clone(), PageDo::Sleep)]);
    assert_eq!((d.book.listed(&d.window).len(), d.book.next_wake()), (1, Some(until)));
    assert_eq!(d.book.wake_due(until - 1.0), Changes::default());
    let changes = d.book.wake_due(until);
    assert_eq!((changes.woken, d.book.next_wake(), d.active()), (vec![b.clone()], None, Some(a.clone())));
    // Snoozing the last one leaves the window empty, and closing that window must not lose it.
    let (other, _) = d.book.open_window(false, None, d.now);
    d.run(TabsCmd::Snooze { tabs: vec![a.clone(), b.clone()], until: Some(until + 5.0 * HOUR) });
    assert_eq!(d.active(), None);
    d.book.close_window(&d.window.clone(), d.now);
    assert_eq!(d.book.tab(&a).unwrap().window, other);
    d.window = other;
    d.go(&a);
    assert_eq!(d.book.tab(&a).unwrap().snoozed_until, None, "opening it wakes it");
}

#[test]
fn a_fresh_start_offers_the_old_windows_back_and_keeps_snoozed_tabs() {
    let mut d = Desk::new();
    let (a, b) = (d.open("a.com"), d.open("b.com"));
    d.run(TabsCmd::Snooze { tabs: vec![b.clone()], until: Some(d.now + HOUR) });
    d.book.set_session_aside(d.now);
    assert_eq!(d.book.windows().len(), 1);
    assert_eq!(d.book.tab(&b).unwrap().window, d.book.windows()[0].id);
    assert!(d.book.tab(&a).is_none());
    assert_eq!(d.book.closed()[0].kind, ClosedKind::Window);
    let mut d = Desk::new();
    d.open("a.com");
    d.book.set_session_aside(d.now);
    assert!(d.book.windows().is_empty(), "nothing waits, so there is nothing to show");
}

/// The sleeping rules with their defaults: a minute, then an hour.
struct Night {
    d: Desk,
    a: Id,
    policy: Policy,
}
impl Night {
    fn new() -> Night {
        let mut d = Desk::new();
        let a = d.open("a.com");
        d.open("front.com");
        let policy = Policy::from(&d.settings);
        Night { d, a, policy }
    }
    fn after(&mut self, hours: f64, facts: Facts) -> Life {
        let now = self.d.now + hours * HOUR;
        self.d.book.know(&self.a, facts, now);
        self.d.book.rest(&self.policy, now);
        self.d.book.tab(&self.a).unwrap().life
    }
}

#[test]
fn a_quiet_tab_sleeps_after_a_minute_and_unloads_after_an_hour() {
    let mut n = Night::new();
    assert_eq!(n.after(0.01, Facts::default()), Life::Awake);
    assert!(n.d.book.tired(&n.policy, n.d.now + 0.02 * HOUR) == [n.a.clone()]);
    assert_eq!(n.after(0.02, Facts::default()), Life::Asleep);
    assert_eq!(n.after(0.9, Facts::default()), Life::Asleep);
    assert_eq!(n.after(1.1, Facts::default()), Life::Unloaded);
    n.d.go(&n.a.clone());
    assert_eq!(n.d.book.tab(&n.a).unwrap().life, Life::Awake);
}

#[test]
fn the_hours_the_computer_sleeps_dont_count() {
    let mut n = Night::new();
    n.policy.woke = n.d.now + 8.0 * HOUR;
    assert_eq!(n.after(8.01, Facts::default()), Life::Awake);
    assert_eq!(n.after(8.9, Facts::default()), Life::Asleep);
    assert_eq!(n.after(9.1, Facts::default()), Life::Unloaded);
}

/// What a page is doing, and the fact that says so.
type Busy = (&'static str, fn(&mut Facts));

#[test]
fn nothing_sleeps_on_a_guess() {
    let mut n = Night::new();
    let now = n.d.now + HOUR;
    assert_eq!(n.d.book.rest(&n.policy, now), Changes::default(), "nobody asked the page");
    n.d.book.know(&n.a, Facts::default(), now - 60_000.0);
    assert_eq!(n.d.book.rest(&n.policy, now), Changes::default(), "a minute-old answer is no answer");
}

#[test]
fn a_tab_that_does_something_stays_awake() {
    let busy: [Busy; 8] = [
        ("playing", |f| f.playing = true),
        ("a call", |f| f.call = true),
        ("downloading", |f| f.downloading = true),
        ("floating", |f| f.floating = true),
        ("a device", |f| f.device = true),
        ("devtools", |f| f.devtools = true),
        ("ai", |f| f.ai = true),
        ("unsure", |f| f.unsure = true),
    ];
    for (what, set) in busy {
        let mut n = Night::new();
        n.policy.pressure = true;
        let mut facts = Facts::default();
        set(&mut facts);
        assert_eq!(n.after(9.0, facts), Life::Awake, "{what}");
        n.d.book.know(&n.a, facts, n.d.now);
        assert!(n.d.try_to(TabsCmd::Sleep { tabs: vec![n.a.clone()] }).unwrap_err().ends_with('.'), "{what}");
    }
}

#[test]
fn a_tab_that_would_lose_something_sleeps_but_is_never_unloaded() {
    let precious: [Busy; 4] = [
        ("tied to another", |f| f.tied = true),
        ("typed text", |f| f.typed = true), ("notifications", |f| f.notifies = true), ("a PDF", |f| f.pdf = true)];
    for (what, set) in precious {
        let mut n = Night::new();
        let mut facts = Facts::default();
        set(&mut facts);
        n.policy.pressure = true;
        assert_eq!(n.after(1.0, facts), Life::Asleep, "{what}");
        assert_eq!(n.after(100.0, facts), Life::Asleep, "{what}");
    }
    let mut n = Night::new();
    n.d.run(TabsCmd::Pin { tab: n.a.clone(), on: true });
    assert_eq!(n.after(100.0, Facts::default()), Life::Asleep, "pinned");
}

#[test]
fn sound_counts_for_a_minute_after_it_stops() {
    let mut n = Night::new();
    let a = n.a.clone();
    let now = n.d.now + 0.5 * HOUR;
    n.d.book.update(&a, now, |t| t.audible = true);
    assert_eq!(n.after(0.5, Facts::default()), Life::Awake);
    n.d.book.update(&a, now, |t| t.audible = false);
    assert_eq!(n.after(0.51, Facts::default()), Life::Awake);
    assert_eq!(n.after(0.52, Facts::default()), Life::Asleep, "one ding doesn't keep a tab awake for good");
}

#[test]
fn what_is_on_the_screen_or_kept_by_the_person_is_left_alone() {
    let mut n = Night::new();
    n.policy.keep = vec!["https://www.A.com/inbox".into()];
    assert_eq!(n.after(50.0, Facts::default()), Life::Awake);
    n.policy.keep = vec!["notа.com".into(), "aa.com".into(), "".into()];
    assert_eq!(n.after(0.5, Facts::default()), Life::Asleep);
    let mut n = Night::new();
    let front = n.d.active().unwrap();
    n.d.split(&[&front, &n.a.clone()]);
    n.policy.pressure = true;
    assert_eq!(n.after(50.0, Facts::default()), Life::Awake, "beside the current tab");
}

#[test]
fn when_memory_runs_out_the_oldest_go_first_and_only_a_few() {
    let mut d = Desk::new();
    let tabs: Vec<Id> = (0..8).map(|n| d.open(&format!("s{n}.com"))).collect();
    let mut policy = Policy::from(&d.settings);
    policy.pressure = true;
    let now = d.now + 2.0 * 60_000.0;
    for t in &tabs {
        d.book.know(t, Facts::default(), now);
    }
    let changes = d.book.rest(&policy, now);
    let gone: HashSet<_> = changes.pages.iter().filter(|(_, p)| *p == PageDo::Unload).map(|(t, _)| t.clone()).collect();
    assert_eq!(gone, tabs[..3].iter().cloned().collect());
    assert_eq!(changes.pages.iter().filter(|(_, p)| *p == PageDo::Sleep).count(), 4, "the rest sleeps, except the one in front");
}

#[test]
fn sleeping_can_be_turned_off() {
    let mut n = Night::new();
    n.d.settings.set("tabs.sleep", &json!(false)).unwrap();
    n.policy = Policy::from(&n.d.settings);
    assert_eq!(n.after(0.9, Facts::default()), Life::Awake);
    assert_eq!(n.after(5.0, Facts::default()), Life::Unloaded, "that is a setting of its own");
    n.d.go(&n.a.clone());
    n.d.open("other.com");
    n.d.settings.set("tabs.unload", &json!("never")).unwrap();
    n.policy = Policy::from(&n.d.settings);
    assert_eq!(n.after(500.0, Facts::default()), Life::Awake);
}

// ---- The rules, after anything at all ----

/// Written without looking at `tidy.rs`: what must be true of any book.
fn check(book: &Book) {
    let spaces: HashSet<&Id> = book.spaces().iter().map(|s| &s.id).collect();
    assert!(!spaces.is_empty() && spaces.len() == book.spaces().len());
    let mut listed = HashSet::new();
    for w in book.windows() {
        assert!(if w.ghost { w.space == GHOST } else { spaces.contains(&w.space) });
        let state = book.state(&w.id);
        let folders: HashMap<&Id, &Folder> = state.folders.iter().map(|f| (&f.id, f)).collect();
        let chain = |folder: Option<&Id>| {
            let mut chain: Vec<Id> = vec![];
            let mut folder = folder.cloned();
            while let Some(id) = folder {
                assert!(!chain.contains(&id), "a folder inside itself");
                folder = folders[&id].parent.clone();
                chain.push(id);
            }
            chain
        };
        for f in &state.folders {
            assert!(if w.ghost { f.space == GHOST } else { spaces.contains(&f.space) });
            if let Some(p) = &f.parent {
                assert_eq!(folders[p].space, f.space);
            }
            chain(Some(&f.id));
        }
        let mut seen_spaces: Vec<&Id> = vec![];
        for (n, t) in state.tabs.iter().enumerate() {
            assert!(listed.insert(t.id.clone()), "a tab in two places");
            assert_eq!(t.window, w.id);
            assert!(if w.ghost { t.space == GHOST } else { spaces.contains(&t.space) });
            if let Some(f) = &t.folder {
                assert!(!t.pinned && folders[f].space == t.space);
            }
            if seen_spaces.last() != Some(&&t.space) {
                assert!(!seen_spaces.contains(&&t.space), "a Space's tabs stand together");
                seen_spaces.push(&t.space);
            } else {
                assert!(!t.pinned || state.tabs[n - 1].pinned, "pinned tabs first");
            }
        }
        let positions = |is: &dyn Fn(&Tab) -> bool| -> Vec<usize> {
            state.tabs.iter().enumerate().filter(|(_, t)| is(t)).map(|(n, _)| n).collect()
        };
        for f in &state.folders {
            let at = positions(&|t| chain(t.folder.as_ref()).contains(&f.id));
            assert!(at.windows(2).all(|p| p[1] == p[0] + 1), "a folder's tabs stand together");
        }
        let mut in_split = HashSet::new();
        for s in &state.splits {
            assert!((2..=4).contains(&s.tabs.len()));
            assert_eq!(s.at.len(), if s.tabs.len() == 2 { 1 } else { 2 });
            assert!(s.at.iter().all(|a| (0.1..=0.9).contains(a)));
            assert_eq!(s.shape == SplitShape::Grid, s.tabs.len() == 4);
            let at = positions(&|t| s.tabs.contains(&t.id));
            assert_eq!(at.len(), s.tabs.len());
            assert!(at.windows(2).all(|p| p[1] == p[0] + 1), "a split's tabs stand together");
            for (n, id) in s.tabs.iter().enumerate() {
                let t = &state.tabs[at[n]];
                assert!(t.id == *id && t.snoozed_until.is_none() && in_split.insert(id.clone()));
                assert_eq!((&t.folder, t.pinned), (&state.tabs[at[0]].folder, state.tabs[at[0]].pinned));
            }
        }
        for space in state.tabs.iter().map(|t| &t.space).chain([&w.space]).collect::<HashSet<_>>() {
            let shown: Vec<&Id> = state.tabs.iter().filter(|t| t.space == *space && t.snoozed_until.is_none()).map(|t| &t.id).collect();
            match w.active.get(space) {
                Some(active) => assert!(shown.contains(&active)),
                None => assert!(shown.is_empty(), "a Space with tabs shows one"),
            }
        }
    }
    assert_eq!(listed.len(), book.tabs().count(), "no tab without a window");
    for id in book.on_screen() {
        assert_eq!(book.tab(id).unwrap().life, Life::Awake);
    }
}

/// What a well-behaved host knows when it only listens to `Changes`.
#[derive(Default)]
struct Mirror {
    windows: BTreeMap<Id, crate::api::tabs::TabsState>,
    /// Tabs with a page, and whether it sleeps.
    pages: BTreeMap<Id, bool>,
    rows: BTreeMap<(Table, Id), (i64, String)>,
}

impl Mirror {
    fn hear(&mut self, book: &mut Book, c: &Changes) {
        for w in &c.windows_closed {
            self.windows.remove(w).unwrap();
        }
        for w in c.windows_opened.iter().chain(&c.layout) {
            self.windows.insert(w.clone(), book.state(w));
        }
        for id in &c.tabs {
            assert!(!c.layout.contains(&book.tab(id).unwrap().window), "said twice");
            let tab = book.tab(id).unwrap().clone();
            let old = self.windows.get_mut(&tab.window).unwrap().tabs.iter_mut().find(|t| t.id == *id).unwrap();
            assert_ne!(*old, tab, "said without need");
            *old = tab;
        }
        for (tab, what) in &c.pages {
            match what {
                PageDo::Load(_) => assert!(self.pages.insert(tab.clone(), false).is_none(), "made twice"),
                PageDo::Go(url) if !self.pages.contains_key(tab) => {
                    if !url.starts_with("vanta:") {
                        self.pages.insert(tab.clone(), false);
                    }
                }
                PageDo::Sleep => assert!(!self.pages.insert(tab.clone(), true).unwrap()),
                PageDo::Wake => assert!(self.pages.insert(tab.clone(), false).unwrap()),
                PageDo::Unload => _ = self.pages.remove(tab).unwrap(),
                // These belong to the view around the page, which doesn't sleep.
                PageDo::Mute(_) | PageDo::Zoom(_) => {}
                _ => assert!(self.pages.get(tab).is_none_or(|asleep| !asleep), "{what:?} on a sleeping page"),
            }
        }
        for tab in &c.closed {
            self.pages.remove(tab);
        }
        for row in book.unsaved().map(|u| u.rows).unwrap_or_default() {
            let key = (row.table, row.id);
            match row.data {
                Some(data) => _ = self.rows.insert(key, (row.position, data)),
                None => _ = self.rows.remove(&key),
            }
        }
    }

    fn saved(&self) -> Saved {
        fn list<T: serde::de::DeserializeOwned>(rows: &BTreeMap<(Table, Id), (i64, String)>, table: Table) -> Vec<T> {
            let mut all: Vec<_> = rows.iter().filter(|((t, _), _)| *t == table).map(|(_, row)| row).collect();
            all.sort_by_key(|(position, _)| *position);
            all.iter().map(|(_, data)| serde_json::from_str(data).unwrap()).collect()
        }
        Saved {
            windows: list(&self.rows, Table::Windows),
            tabs: list(&self.rows, Table::Tabs),
            folders: list(&self.rows, Table::Folders),
            splits: list(&self.rows, Table::Splits),
            spaces: list(&self.rows, Table::Spaces),
            closed: list(&self.rows, Table::Closed),
            problems: vec![],
        }
    }
}

/// Numbers that look random and are the same every time.
struct Dice(u64);
impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides.max(1) as u64) as usize
    }
    fn coin(&mut self) -> bool {
        self.roll(2) == 0
    }
    /// One of them, or now and then something that doesn't exist.
    fn pick(&mut self, from: &[Id]) -> Id {
        if from.is_empty() || self.roll(40) == 0 { "no-such-thing".into() } else { from[self.roll(from.len())].clone() }
    }
    fn maybe(&mut self, from: &[Id]) -> Option<Id> {
        self.coin().then(|| self.pick(from))
    }
    fn some(&mut self, from: &[Id]) -> Vec<Id> {
        (0..=self.roll(4)).map(|_| self.pick(from)).collect()
    }
}

#[test]
fn no_sequence_of_commands_breaks_the_rules_and_every_change_is_told() {
    let (mut done, mut refused) = (0, 0);
    for seed in 1..=60u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut d = Desk::new();
        let mut mirror = Mirror::default();
        let first = d.window.clone();
        mirror.windows.insert(first.clone(), d.book.state(&first));
        mirror.hear(&mut d.book, &Changes::default());
        for _ in 0..250 {
            let windows: Vec<Id> = d.book.windows().iter().map(|w| w.id.clone()).collect();
            let spaces: Vec<Id> = d.book.spaces().iter().map(|s| s.id.clone()).collect();
            let tabs: Vec<Id> = windows.iter().flat_map(|w| d.book.window(w).unwrap().tabs.clone()).collect();
            let folders: Vec<Id> = windows.iter().flat_map(|w| d.book.state(w).folders).map(|f| f.id).collect();
            let splits: Vec<Id> = windows.iter().flat_map(|w| d.book.state(w).splits).map(|s| s.id).collect();
            d.window = windows[dice.roll(windows.len())].clone();
            let tab = dice.pick(&tabs);
            let place = Place {
                window: dice.maybe(&windows),
                space: dice.maybe(&spaces),
                folder: dice.maybe(&folders),
                before: dice.maybe(&tabs),
                pinned: dice.roll(4) == 0,
            };
            let url = ["a.com", "https://b.com/x", "otters", "vanta://settings", "", "javascript:x"][dice.roll(6)];
            let now = d.now;
            let command = match dice.roll(34) {
                0..=4 => TabsCmd::Open { url: Some(url.into()), background: dice.coin(), place: dice.coin().then_some(place) },
                5 => TabsCmd::Navigate { tab, url: url.into() },
                6..=8 => TabsCmd::Activate { tab },
                9 | 10 => TabsCmd::Close { tabs: dice.some(&tabs) },
                11 => TabsCmd::Reopen { closed: dice.maybe(&d.book.closed().iter().map(|c| c.id.clone()).collect::<Vec<_>>()) },
                12 => TabsCmd::Duplicate { tab },
                13..=15 => TabsCmd::Move { tabs: dice.some(&tabs), place },
                16 => TabsCmd::Detach { tabs: dice.some(&tabs), x: None, y: None },
                17 => [TabsCmd::Back { tab: tab.clone() }, TabsCmd::Reload { tab: tab.clone(), hard: true }, TabsCmd::Stop { tab }][dice.roll(3)].clone(),
                18 => [TabsCmd::Mute { tab: tab.clone(), on: dice.coin() }, TabsCmd::Zoom { tab, zoom: 2.0 }][dice.roll(2)].clone(),
                19 => TabsCmd::Pin { tab, on: dice.coin() },
                20 => TabsCmd::Rename { tab, name: dice.coin().then(|| "Name".into()) },
                21 => {
                    for t in &tabs {
                        d.book.know(t, Facts::default(), now);
                    }
                    TabsCmd::Sleep { tabs: dice.some(&tabs) }
                }
                22 => TabsCmd::Snooze { tabs: dice.some(&tabs), until: dice.coin().then_some(now + 9000.0) },
                23 | 24 => TabsCmd::SaveFolder {
                    folder: Folder {
                        id: dice.maybe(&folders).unwrap_or_default(),
                        window: dice.maybe(&windows).unwrap_or_default(),
                        space: dice.maybe(&spaces).unwrap_or_default(),
                        parent: dice.maybe(&folders),
                        collapsed: dice.coin(),
                        ..Folder::default()
                    },
                },
                25 => TabsCmd::RemoveFolder { folder: dice.pick(&folders), close_tabs: dice.coin() },
                26 => TabsCmd::MoveFolder { folder: dice.pick(&folders), place },
                27 | 28 => {
                    let shape = [SplitShape::Columns, SplitShape::Rows, SplitShape::MainLeft, SplitShape::Grid][dice.roll(4)];
                    let at = (0..dice.roll(4)).map(|_| dice.roll(12) as f64 / 10.0).collect();
                    TabsCmd::Split { split: Split { id: dice.maybe(&splits).unwrap_or_default(), tabs: dice.some(&tabs), shape, at } }
                }
                29 => TabsCmd::Unsplit { split: dice.pick(&splits) },
                n => {
                    // What isn't a command on tabs.
                    let space = dice.pick(&spaces);
                    let changes = match n {
                        30 => match dice.roll(4) {
                            0 => d.book.open_window(dice.coin(), Some(&space), now).1,
                            1 if d.book.windows().iter().filter(|w| !w.ghost).count() > 1 => d.book.close_window(&d.window.clone(), now),
                            2 => d.book.wake_due(now),
                            _ => {
                                let mut policy = Policy::from(&d.settings);
                                policy.pressure = dice.coin();
                                let later = now + 120_000.0;
                                for t in &tabs {
                                    d.book.know(t, Facts { typed: dice.coin(), ..Facts::default() }, later);
                                }
                                d.book.rest(&policy, later)
                            }
                        },
                        31 => d.book.update(&tab, now, |t| t.title += "!"),
                        _ => {
                            let mut shuffled = spaces.clone();
                            shuffled.rotate_left(dice.roll(spaces.len()));
                            let cmd = [
                                SpacesCmd::Save { space: Space { name: "S".into(), ..Space::default() } },
                                SpacesCmd::Remove { space: space.clone() },
                                SpacesCmd::Switch { space: space.clone() },
                                SpacesCmd::Switch { space },
                                SpacesCmd::Order { spaces: shuffled },
                            ][dice.roll(5)]
                            .clone();
                            d.with(|b, ask| b.apply_spaces(&cmd, ask)).map(|done| done.changes).unwrap_or_default()
                        }
                    };
                    mirror.hear(&mut d.book, &changes);
                    check(&d.book);
                    continue;
                }
            };
            let before = format!("{:?}", d.book.windows());
            match d.try_to(command.clone()) {
                Ok(what) => {
                    done += 1;
                    mirror.hear(&mut d.book, &what.changes);
                }
                Err(why) => {
                    refused += 1;
                    assert!(why.ends_with('.'), "{why}");
                    assert_eq!(before, format!("{:?}", d.book.windows()), "{command:?} failed and still did something");
                }
            }
            check(&d.book);
            for w in d.book.windows() {
                assert_eq!(mirror.windows[&w.id], d.book.state(&w.id), "seed {seed}: {command:?} wasn't told in full");
            }
            assert_eq!(mirror.windows.len(), d.book.windows().len());
            for t in d.book.tabs().filter(|t| !t.url.starts_with("vanta:")) {
                let page = mirror.pages.get(&t.id).map(|asleep| if *asleep { Life::Asleep } else { Life::Awake });
                assert_eq!(page.unwrap_or(Life::Unloaded), t.life, "seed {seed}: the page of {t:?} after {command:?}");
            }
        }
        // What was written piece by piece is the whole session, without the Ghost windows.
        let mut again = Book::restore(mirror.saved(), d.now + HOUR);
        check_restored(&d.book, &again);
        let repaired = again.unsaved().map(|u| u.rows).unwrap_or_default();
        let empty_window = |r: &Row| matches!(r.table, Table::Windows | Table::Folders);
        assert!(repaired.iter().all(empty_window), "nothing else had to be put right: {repaired:?}");
        again.begin(d.now);
        check(&again);
    }
    assert!(done > 5000 && refused > 500, "{done} commands done, {refused} refused");
}

fn check_restored(was: &Book, is: &Book) {
    let real = was.windows().iter().filter(|w| !w.ghost && !w.tabs.is_empty());
    assert_eq!(is.windows().len(), real.clone().count());
    for w in real {
        let back = is.window(&w.id).unwrap();
        assert_eq!((&back.tabs, &back.active, &back.space), (&w.tabs, &w.active, &w.space));
        for id in &w.tabs {
            let was = Tab { last_active: 0.0, ..kept(was.tab(id).unwrap()) };
            assert_eq!(Tab { last_active: 0.0, ..kept(is.tab(id).unwrap()) }, was);
        }
        assert_eq!(is.state(&w.id).folders, was.state(&w.id).folders);
        let splits = |b: &Book| b.state(&w.id).splits.into_iter().map(|s| (s.id.clone(), s)).collect::<BTreeMap<_, _>>();
        assert_eq!(splits(is), splits(was));
    }
    assert_eq!(is.spaces(), was.spaces());
    assert_eq!(is.closed().len(), was.closed().len());
}

#[test]
fn a_damaged_session_is_put_right() {
    for seed in 1..=300u64 {
        let mut dice = Dice(seed * 77_777_777_777);
        let ids: Vec<Id> = (0..8).map(|n| n.to_string()).collect();
        let n = |dice: &mut Dice| dice.roll(8);
        let tabs = (0..n(&mut dice)).map(|_| Tab {
            id: dice.pick(&ids),
            window: dice.pick(&ids),
            space: dice.pick(&ids),
            folder: dice.maybe(&ids),
            url: "https://a.com".into(),
            pinned: dice.roll(3) == 0,
            zoom: [0.0, 1.0, 900.0][dice.roll(3)],
            last_active: [0.0, 5.0, 1e18][dice.roll(3)],
            snoozed_until: dice.coin().then_some(5.0),
            ..Tab::default()
        });
        let tabs: Vec<Tab> = tabs.collect();
        let windows = (0..n(&mut dice)).map(|_| Window {
            id: dice.pick(&ids),
            space: dice.pick(&ids),
            tabs: dice.some(&ids),
            active: [(dice.pick(&ids), dice.pick(&ids))].into(),
            ..Window::default()
        });
        let windows: Vec<Window> = windows.collect();
        let folders = (0..n(&mut dice)).map(|_| Folder {
            id: dice.pick(&ids),
            window: dice.pick(&ids),
            space: dice.pick(&ids),
            parent: dice.maybe(&ids),
            ..Folder::default()
        });
        let folders: Vec<Folder> = folders.collect();
        let splits = (0..n(&mut dice)).map(|_| Split { id: dice.pick(&ids), tabs: dice.some(&ids), ..Split::default() });
        let splits: Vec<Split> = splits.collect();
        let spaces = (0..dice.roll(4)).map(|_| Space { id: dice.pick(&ids), ..Space::default() }).collect();
        let ids_before: HashSet<Id> = tabs.iter().map(|t| t.id.clone()).collect();
        let mut book = Book::restore(Saved { windows, tabs, folders, splits, spaces, ..Saved::default() }, 1000.0);
        book.begin(1000.0);
        check(&book);
        assert_eq!(book.tabs().map(|t| t.id.clone()).collect::<HashSet<_>>(), ids_before, "no tab is lost");
        assert!(book.tabs().all(|t| t.last_active <= 1001.0 + 100.0));
    }
}

#[test]
fn five_hundred_tabs_are_no_burden() {
    let mut d = Desk::new();
    let folders: Vec<Id> = (0..20).map(|n| d.folder(&format!("F{n}"), None)).collect();
    let tabs: Vec<Id> = (0..500).map(|n| d.link_or_open(n)).collect();
    for (n, chunk) in tabs.chunks(25).enumerate() {
        d.put(&chunk[..20].iter().collect::<Vec<_>>(), in_folder(&folders[n]));
    }
    d.book.unsaved();
    d.go(&tabs[40]);
    d.book.unsaved();
    d.go(&tabs[250]);
    let rows = d.book.unsaved().unwrap().rows;
    let size: usize = rows.iter().map(|r| r.data.as_ref().map_or(0, String::len)).sum();
    assert_eq!(rows.len(), 3, "the window and the two tabs, not all 500: {rows:?}");
    assert!(size < 12_000, "{size} bytes");
    let start = std::time::Instant::now();
    for n in 0..100 {
        d.go(&tabs[n * 5]);
    }
    let each = start.elapsed() / 100;
    println!("switching among 500 tabs: {each:?}");
    if !cfg!(debug_assertions) {
        assert!(each.as_micros() < 2000, "{each:?}");
    }
}
impl Desk {
    fn link_or_open(&mut self, n: usize) -> Id {
        let url = format!("https://site{}.com/a/rather/long/path/{n}?with=a&query={n}", n % 60);
        id(self.run(TabsCmd::Open { url: Some(url), background: true, place: None }))
    }
}

#[test]
fn vantas_own_pages_have_names() {
    use super::book::title;
    let named = ["vanta://newtab", "vanta://settings/tabs", "vanta://history", "https://example.com/a"].map(title);
    assert_eq!(named, ["New tab", "Settings", "History", "example.com/a"]);
}

#[test]
fn vanta_search_is_a_page_and_settings_are_not() {
    let mut d = Desk::new();
    let done = d.run(TabsCmd::Open { url: Some("vanta://settings/tabs".into()), background: false, place: None });
    assert_eq!(done.changes.pages, []);
    let tab = id(done);
    let steps = d.run(TabsCmd::Navigate { tab: tab.clone(), url: "vanta://search?q=otters".into() }).changes.pages;
    assert_eq!(steps, [(tab, PageDo::Go("vanta://search/?q=otters".into()))]);
    let done = d.run(TabsCmd::Open { url: Some("vanta://search/?q=herons".into()), background: false, place: None });
    assert!(matches!(&done.changes.pages[..], [(_, PageDo::Load(url))] if url == "vanta://search/?q=herons"));
}

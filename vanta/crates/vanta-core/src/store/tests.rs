use super::{schema::STEPS, *};
use crate::{
    api::{
        bookmarks::Bookmark,
        downloads::{Download, DownloadState},
        tabs::{Tab, TabsCmd},
    },
    settings::{Settings, tabs as setting},
    tabs::{Ask, Book},
};
use serde_json::{Value, json};
use std::time::Instant;

/// A folder of its own for each test, gone afterwards.
struct Folder(PathBuf);
impl Folder {
    fn new() -> Folder {
        let path = std::env::temp_dir().join(format!("vanta-test-{}", crate::new_id()));
        fs::create_dir(&path).unwrap();
        Folder(path)
    }
    fn file(&self) -> PathBuf {
        self.0.join("vanta.db")
    }
    fn names(&self) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(&self.0).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        _ = fs::remove_dir_all(&self.0);
    }
}

fn empty() -> Db {
    let db = Db::open_in_memory().unwrap();
    schema::prepare(&db).unwrap();
    STEPS.iter().for_each(|step| db.execute_batch(step).unwrap());
    db
}

fn put(store: &Store, key: &'static str, value: Value) -> Result<(), Error> {
    store.wait(move |db| settings::save(db, &[(key.into(), Some(value))]))
}

#[test]
fn work_is_done_in_order_on_one_other_thread() {
    let folder = Folder::new();
    let (store, opened) = Store::open(&folder.file()).unwrap();
    assert!(opened.first && !opened.crashed && opened.trouble.is_none());
    let (sender, receiver) = channel();
    for n in 0..50 {
        let sender = sender.clone();
        store.run(move |_| Ok((n, thread::current().id())), move |result| sender.send(result.unwrap()).unwrap());
    }
    drop(sender);
    let all: Vec<_> = receiver.iter().collect();
    assert!(all.iter().enumerate().all(|(at, (n, id))| at == *n && *id == all[0].1 && *id != thread::current().id()));
}

#[test]
fn a_mistake_in_one_piece_of_work_leaves_the_store_usable() {
    let folder = Folder::new();
    let (store, _) = Store::open(&folder.file()).unwrap();
    let broken = store.wait(|db| {
        let change = db.transaction()?;
        change.execute("INSERT INTO settings VALUES ('half', '1')", [])?;
        panic!("a mistake (this is meant to show in the test's output)");
        #[allow(unreachable_code)]
        Ok(())
    });
    assert_eq!(broken.unwrap_err().kind, Kind::Other);
    assert!(store.wait(settings::load).unwrap().is_empty(), "the half is undone");
}

#[test]
fn a_proper_end_and_a_crash_are_told_apart() {
    let folder = Folder::new();
    let (store, _) = Store::open(&folder.file()).unwrap();
    put(&store, "a", json!([1, "x"])).unwrap();
    store.close();
    store.close();
    assert_eq!(put(&store, "b", json!(1)).unwrap_err().kind, Kind::Ended);
    assert_eq!(folder.names(), ["vanta.db"], "the log is in the file");

    let (store, opened) = Store::open(&folder.file()).unwrap();
    assert!(!opened.crashed && !opened.first);
    assert_eq!(store.wait(settings::load).unwrap(), [("a".into(), json!([1, "x"]))].into());
    store.wait(|db| settings::save(db, &[("a".into(), None)])).unwrap();
    // Not closed: what a crash leaves behind, log and all, looked at from a copy.
    let crash = Folder::new();
    for name in folder.names() {
        fs::copy(folder.0.join(&name), crash.0.join(&name)).unwrap();
    }
    let (store, opened) = Store::open(&crash.file()).unwrap();
    assert!(opened.crashed && opened.trouble.is_none());
    assert!(store.wait(settings::load).unwrap().is_empty(), "nothing written was lost");
}

#[test]
fn crashes_in_a_row_are_counted() {
    let folder = Folder::new();
    // A store that isn't closed is what a crash leaves behind.
    let start = || Store::open(&folder.file()).unwrap();
    for crashes in 0..3 {
        assert_eq!(start().1.crashes, crashes);
    }
    start().0.close();
    assert_eq!(start().1.crashes, 0);
}

#[test]
fn a_damaged_file_is_set_aside_and_said_so() {
    let folder = Folder::new();
    fs::write(folder.file(), "this is no database, whatever its name says ".repeat(50)).unwrap();
    let (store, opened) = Store::open(&folder.file()).unwrap();
    let trouble = opened.trouble.unwrap();
    let kept = folder.names().into_iter().find(|n| n.starts_with("vanta.damaged-")).unwrap();
    assert!(opened.first && trouble.contains(&kept), "{trouble}");
    assert!(fs::read_to_string(folder.0.join(kept)).unwrap().starts_with("this is no database"));
    put(&store, "a", json!(1)).unwrap();
    store.close();
    assert!(Store::open(&folder.file()).unwrap().1.trouble.is_none());
}

#[test]
fn damage_inside_the_file_is_found_after_a_crash() {
    let folder = Folder::new();
    let (store, _) = Store::open(&folder.file()).unwrap();
    store.wait(|db| (0..3000).try_for_each(|n| history::record(db, &format!("https://a.com/{n}"), "A", false, 1.0).map(|_| ()))).unwrap();
    store.close();
    let mut bytes = fs::read(folder.file()).unwrap();
    let half = bytes.len() / 2;
    bytes[half..half + 8192].fill(0x5A);
    fs::write(folder.file(), bytes).unwrap();
    // As if VANTA hadn't ended properly.
    let db = Db::open(folder.file()).unwrap();
    schema::mark(&db, 1).unwrap();
    drop(db);
    let (_, opened) = Store::open(&folder.file()).unwrap();
    assert!(opened.trouble.unwrap().contains("damaged"));
}

#[test]
fn damage_met_on_the_way_is_looked_into_at_the_next_start() {
    let folder = Folder::new();
    let (store, _) = Store::open(&folder.file()).unwrap();
    store.wait(|_| Err::<(), _>(Kind::Damaged.into())).unwrap_err();
    store.close();
    assert!(Store::open(&folder.file()).unwrap().1.crashed);
}

#[test]
fn a_newer_vantas_file_is_left_alone() {
    let folder = Folder::new();
    let db = Db::open(folder.file()).unwrap();
    db.execute_batch("CREATE TABLE future (x); PRAGMA user_version = 99;").unwrap();
    drop(db);
    let before = fs::read(folder.file()).unwrap();
    let (store, opened) = Store::open(&folder.file()).unwrap();
    assert!(opened.trouble.unwrap().contains("newer"));
    put(&store, "a", json!(1)).unwrap();
    store.close();
    assert_eq!(fs::read(folder.file()).unwrap(), before);
    let (store, _) = Store::open(&folder.file()).unwrap();
    assert_eq!(store.wait(settings::load).unwrap().len(), 1, "what this one keeps stays too");
}

#[test]
fn a_full_disk_loses_nothing_that_was_there() {
    let folder = Folder::new();
    let (store, _) = Store::open(&folder.file()).unwrap();
    put(&store, "a", json!("old")).unwrap();
    let full = store.wait(|db| {
        let pages: i64 = db.query_row("PRAGMA page_count", [], |r| r.get(0))?;
        db.query_row(&format!("PRAGMA max_page_count = {}", pages + 2), [], |_| Ok(()))?;
        let big = Value::String("x".repeat(100_000));
        settings::save(db, &[("a".into(), Some(json!("new"))), ("b".into(), Some(big))])
    });
    let full = full.unwrap_err();
    assert_eq!(full.kind, Kind::Full);
    assert!(full.to_string().starts_with("There is no room left on the disk"));
    assert_eq!(store.wait(settings::load).unwrap(), [("a".into(), json!("old"))].into());
    put(&store, "a", json!("small")).unwrap();
}

#[test]
fn a_file_that_cant_be_used_is_an_error_not_a_loss() {
    let folder = Folder::new();
    let missing = folder.0.join("no-such-folder").join("vanta.db");
    assert_eq!(Store::open(&missing).err().unwrap().kind, Kind::NoAccess);
    assert!(folder.names().is_empty());
}

// ---- The session ----

#[test]
fn the_session_comes_back_as_it_was_and_changes_cost_little() {
    let folder = Folder::new();
    let (store, _) = Store::open(&folder.file()).unwrap();
    let settings = Settings::default();
    let mut book = Book::restore(Default::default(), 1.0);
    let (window, _) = book.open_window(false, None, 1.0);
    let ask = |now| Ask { window: &window, now, settings: &settings };
    for n in 0..500 {
        let url = Some(format!("https://site{n}.com/some/longer/path?with={n}"));
        book.apply(&TabsCmd::Open { url, background: n % 3 == 0, place: None }, &ask(f64::from(n) + 2.0)).unwrap();
    }
    let save = |book: &mut Book| {
        let unsaved = book.unsaved().unwrap();
        store.wait(move |db| session::save(db, &unsaved)).unwrap();
    };
    save(&mut book);
    let ids: Vec<_> = book.listed(&window).iter().map(|t| t.id.clone()).collect();
    let start = Instant::now();
    for n in 0..50 {
        book.apply(&TabsCmd::Activate { tab: ids[n * 7].clone() }, &ask(1000.0 + n as f64)).unwrap();
        book.update(&ids[n * 7], 1000.0, |t| t.title = format!("Title {n}"));
        save(&mut book);
    }
    let each = start.elapsed() / 50;
    println!("a change among 500 tabs, made and saved: {each:?}");
    assert!(cfg!(debug_assertions) || each < Duration::from_millis(5), "{each:?}");

    let (title, state) = (book.tab(&ids[7]).unwrap().title.clone(), book.state(&window));
    store.close();
    let (store, _) = Store::open(&folder.file()).unwrap();
    let saved = store.wait(session::load).unwrap();
    assert!(saved.problems.is_empty());
    let mut again = Book::restore(saved, 5000.0);
    again.begin(5000.0);
    assert_eq!(title, "Title 1");
    assert_eq!(again.tab(&ids[7]).unwrap().title, title);
    let places = |tabs: &[Tab]| tabs.iter().map(|t| (t.id.clone(), t.space.clone(), t.url.clone())).collect::<Vec<_>>();
    assert_eq!(places(&again.state(&window).tabs), places(&state.tabs));
    assert_eq!(again.state(&window).active, state.active);
}

#[test]
fn a_row_that_cant_be_read_is_named_and_the_rest_opens() {
    let mut db = empty();
    db.execute_batch(
        r#"INSERT INTO tabs VALUES ('t1', 0, '{"id": "t1", "url": "https://a.com"}'), ('t2', 0, '{"id": '), ('t3', 0, '{"id": "t3", "someday": 1}');"#,
    )
    .unwrap();
    let saved = session::load(&mut db).unwrap();
    assert_eq!(saved.tabs.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["t1", "t3"]);
    assert!(saved.problems.len() == 1 && saved.problems[0].starts_with("tabs t2"));
}

/// Bytes that are no text, as a bad sector or a flipped bit leaves them. `quick_check` finds nothing wrong with them.
#[test]
fn a_damaged_letter_costs_a_letter_and_not_the_list() {
    let mut db = empty();
    db.execute_batch(
        r#"INSERT INTO tabs VALUES ('t1', 0, CAST('{"id": "t1", "title": "Mor' || x'FF' || 'ning"}' AS TEXT)), ('t2', 0, '{"id": "t2"}'),
             (CAST(x'FF' AS TEXT), 0, '{"id": "t3"}');
           INSERT INTO settings VALUES ('a', CAST('"x' || x'FF' || '"' AS TEXT)), ('b', '1'), (CAST(x'FF' AS TEXT), '2');
           INSERT INTO search VALUES ('hidden', CAST(x'FF' AS TEXT)), ('weights', '[]');
           INSERT INTO downloads VALUES ('d1', 1, CAST('{"id": "d1", "name": "' || x'FF' || '"}' AS TEXT)), ('d2', 2, '{"id": "d2"}');"#,
    )
    .unwrap();
    let saved = session::load(&mut db).unwrap();
    assert_eq!(saved.tabs.iter().map(|t| (t.id.as_str(), t.title.as_str())).collect::<Vec<_>>(), [("t1", "Mor\u{fffd}ning"), ("t2", "")]);
    assert_eq!(saved.problems.len(), 1, "one without a name can't be written again or removed: {:?}", saved.problems);
    assert_eq!(settings::load(&mut db).unwrap(), [("a".into(), json!("x\u{fffd}")), ("b".into(), json!(1))].into());
    assert_eq!(super::search::load(&mut db).unwrap().len(), 2);
    assert_eq!(downloads::all(&mut db).unwrap().len(), 2);

    let folder = add(&mut db, "Recipes", "bar", true);
    add(&mut db, "Soup", &folder, false);
    for column in ["title", "tags", "added"] {
        db.execute(&format!("UPDATE bookmarks SET {column} = CAST(x'FF' AS TEXT) WHERE id = ?"), [&folder]).unwrap();
    }
    let all = bookmarks::all(&mut db).unwrap();
    assert!(all.iter().any(|b| b.title == "Soup") && all.iter().any(|b| b.id == folder), "what is in a damaged folder stays within reach");

    for n in 0..3 {
        history::record(&mut db, &format!("https://a.com/{n}"), "A", false, f64::from(n)).unwrap();
    }
    db.execute("UPDATE pages SET title = CAST(x'FF' AS TEXT) WHERE url LIKE '%/0'", []).unwrap();
    db.execute("UPDATE pages SET visits = -5 WHERE url LIKE '%/1'", []).unwrap();
    assert_eq!(history::search(&mut db, "", None, 10).unwrap().len(), 3);
    assert_eq!(history::matching(&mut db, "", 3.0, 10).unwrap().len(), 2, "a count that is none leaves out one page");
}

#[test]
fn a_problem_is_named_without_what_was_in_it() {
    let mut db = empty();
    db.execute("INSERT INTO tabs VALUES ('t1', 0, '{\"life\": \"my private words\"}')", []).unwrap();
    let problems = session::load(&mut db).unwrap().problems;
    assert!(problems.len() == 1 && !problems[0].contains("private"), "it goes into errors.log: {problems:?}");
}

#[test]
fn settings_keep_only_what_differs() {
    let mut db = empty();
    let mut all = Settings::default();
    let change = all.set(setting::SLEEP.name, &json!(false)).unwrap();
    settings::save(&mut db, &change.rows).unwrap();
    assert!(!Settings::load(settings::load(&mut db).unwrap()).get(&setting::SLEEP));
    let change = all.reset(&[setting::SLEEP.name.into()]).unwrap();
    settings::save(&mut db, &change.rows).unwrap();
    assert!(settings::load(&mut db).unwrap().is_empty());
    db.execute("INSERT INTO settings VALUES ('tabs.sleep', 'not json')", []).unwrap();
    let odd = Settings::load(settings::load(&mut db).unwrap());
    assert!(odd.get(&setting::SLEEP) && odd.ignored.len() == 1);
}

// ---- History ----

fn visits(db: &mut Db, text: &str) -> Vec<String> {
    history::search(db, text, None, 100).unwrap().into_iter().map(|v| v.url).collect()
}

#[test]
fn visits_are_counted_and_found() {
    let mut db = empty();
    let mut go = |url: &str, title: &str, typed, at| history::record(&mut db, url, title, typed, at).unwrap();
    assert!(go("https://en.wikipedia.org/wiki/Café", "", true, 10.0));
    assert!(go("https://en.wikipedia.org/wiki/Café", "Café – Wikipedia", false, 20.0));
    assert!(go("https://news.example/", "The News", false, 15.0));
    assert!(go("https://me:secret@news.example/", "", false, 16.0), "the same page, without the password");
    assert!(!go("vanta://settings", "Settings", true, 17.0));
    assert!(!go("data:text/html,hi", "", false, 17.0));
    history::title(&mut db, "https://news.example/", "Zürich news").unwrap();
    history::icon(&mut db, "https://news.example/", "/favicon/ab").unwrap();

    assert_eq!(visits(&mut db, "").len(), 4);
    assert_eq!(visits(&mut db, "wiki CAFE").len(), 2);
    assert_eq!(visits(&mut db, "zurich"), ["https://news.example/"; 2]);
    assert!(visits(&mut db, "zurich wiki").is_empty());
    assert!(visits(&mut db, "secret").is_empty());
    assert_eq!(visits(&mut db, "https://www.news.ex").len(), 2, "typed as an address");
    assert!(visits(&mut db, "100%").is_empty() && visits(&mut db, "'; DROP").is_empty());

    let pages = history::matching(&mut db, "", 20.0, 10).unwrap();
    assert_eq!((pages[0].visits, pages[0].typed, pages[0].last), (2, 1, 20.0), "typed counts more");
    assert_eq!((pages[1].title.as_str(), pages[1].icon.as_deref()), ("Zürich news", Some("/favicon/ab")));
    assert_eq!(history::matching(&mut db, "", 20.0, 1).unwrap().len(), 1);
}

#[test]
fn the_list_goes_on_where_it_stopped_even_within_one_moment() {
    let mut db = empty();
    for n in 0..10 {
        history::record(&mut db, &format!("https://a.com/{n}"), "", false, 5.0).unwrap();
    }
    let (mut seen, mut after) = (vec![], None);
    loop {
        let part = history::search(&mut db, "a.com", after.as_ref(), 3).unwrap();
        let Some(last) = part.last().cloned() else { break };
        seen.extend(part.into_iter().map(|v| v.id));
        after = Some(last);
    }
    let mut sorted = seen.clone();
    sorted.sort_by(|a, b| b.cmp(a));
    sorted.dedup();
    assert_eq!((seen.len(), seen), (10, sorted));
}

#[test]
fn what_is_forgotten_is_gone_and_the_sums_are_right() {
    let folder = Folder::new();
    let (store, _) = Store::open(&folder.file()).unwrap();
    let left = store
        .wait(|db| {
            for (url, typed, at) in [("https://secretsite.com/", true, 10.0), ("https://a.com/", true, 20.0), ("https://a.com/", false, 30.0)] {
                history::record(db, url, "A", typed, at)?;
            }
            favicons::save(db, "aa", b"icon of the secret site")?;
            favicons::save(db, "bb", b"icon of a")?;
            history::icon(db, "https://secretsite.com/", "/favicon/aa")?;
            history::icon(db, "https://a.com/", "/favicon/bb")?;
            let newest = history::search(db, "", None, 1)?[0].id;
            history::delete(db, &[newest, 999])?;
            let page = history::matching(db, "a.com", 30.0, 1)?.remove(0);
            assert_eq!((page.visits, page.typed, page.last), (1, 1, 20.0));
            history::clear(db, 0.0, 15.0)?;
            assert_eq!((favicons::get(db, "aa")?, favicons::get(db, "bb")?.is_some()), (None, true));
            history::matching(db, "", 30.0, 10)
        })
        .unwrap();
    assert_eq!(left.len(), 1);
    // Not only unlinked: nothing of it is left in any file, while VANTA still runs.
    for name in folder.names() {
        let bytes = fs::read(folder.0.join(&name)).unwrap();
        for word in ["secretsite", "secret site"] {
            assert!(!bytes.windows(word.len()).any(|w| w == word.as_bytes()), "{name} still has it");
        }
    }
}

#[test]
fn an_address_nobody_reads_isnt_kept() {
    let mut db = empty();
    let long = |letters: usize| format!("https://a.com/?{}", "x".repeat(letters));
    assert!(history::record(&mut db, &long(4_000), "", false, 1.0).unwrap(), "a long search or sign-in is");
    assert!(!history::record(&mut db, &long(100_000), "", false, 1.0).unwrap());
}

#[test]
fn a_long_history_is_searched_quickly() {
    let mut db = empty();
    let pages = if cfg!(debug_assertions) { 5_000 } else { 100_000 };
    let change = db.transaction().unwrap();
    for n in 0..pages {
        let (url, title) = (format!("https://site{}.com/articles/{n}/a-rather-long-name-as-they-are", n % 977), format!("Article number {n} about owls"));
        let find = crate::text::fold(&format!("{title} {url}"));
        change
            .prepare_cached("INSERT INTO pages (url, title, find, visits, typed, last) VALUES (?, ?, ?, 1, 0, ?)")
            .unwrap()
            .execute((url, title, find, n as f64))
            .unwrap();
    }
    change.commit().unwrap();
    for text in ["a", "owls 4242", "nothing like it"] {
        let start = Instant::now();
        history::matching(&mut db, text, 1.0, 20).unwrap();
        println!("{text:?} among {pages} pages: {:?}", start.elapsed());
        assert!(start.elapsed() < Duration::from_millis(200));
    }
}

// ---- Bookmarks ----

/// What is in a folder, such as "a (b c) d".
fn outline(db: &mut Db, folder: &str) -> String {
    fn write(all: &[Bookmark], folder: &str) -> String {
        let inside = all.iter().filter(|b| b.parent.as_deref() == Some(folder));
        inside.map(|b| if b.url.is_some() { b.title.clone() } else { format!("{}({})", b.title, write(all, &b.id)) }).collect::<Vec<_>>().join(" ")
    }
    write(&bookmarks::all(db).unwrap(), folder)
}

fn add(db: &mut Db, title: &str, parent: &str, folder: bool) -> String {
    let url = (!folder).then(|| format!("https://{title}.com"));
    bookmarks::save(db, &Bookmark { title: title.into(), url, parent: Some(parent.into()), added: 7.0, ..Bookmark::default() }).unwrap().id
}

#[test]
fn bookmarks_nest_move_and_come_back() {
    let mut db = empty();
    let a = add(&mut db, "a", "bar", false);
    let f = add(&mut db, "f", "bar", true);
    let b = add(&mut db, "b", &f, false);
    let g = add(&mut db, "g", &f, true);
    let c = add(&mut db, "c", &g, false);
    let d = add(&mut db, "d", "bar", false);
    assert_eq!(outline(&mut db, "bar"), "a f(b g(c)) d");

    bookmarks::move_to(&mut db, &[d.clone(), a.clone()], &f, Some(&g)).unwrap();
    assert_eq!(outline(&mut db, "bar"), "f(b d a g(c))");
    bookmarks::move_to(&mut db, &[b.clone(), a.clone()], &f, Some(&a)).unwrap();
    assert_eq!(outline(&mut db, "bar"), "f(d b a g(c))");

    for (ids, to) in [(&f, g.as_str()), (&f, f.as_str()), (&a, "gone"), (&a, b.as_str()), (&"gone".into(), "bar"), (&"bar".into(), "other")] {
        assert_eq!(bookmarks::move_to(&mut db, std::slice::from_ref(ids), to, None).unwrap_err().kind, Kind::Refused);
    }
    assert_eq!(outline(&mut db, "bar"), "f(d b a g(c))", "nothing half done");

    // In no good order, and with something that goes along with its folder anyway.
    let removed = bookmarks::remove(&mut db, &[c.clone(), g.clone(), a.clone(), d.clone()]).unwrap();
    assert_eq!(outline(&mut db, "bar"), "f(b)");
    bookmarks::put_back(&mut db, &removed).unwrap();
    bookmarks::put_back(&mut db, &removed).unwrap();
    assert_eq!(outline(&mut db, "bar"), "f(d b a g(c))");

    let removed = bookmarks::remove(&mut db, std::slice::from_ref(&b)).unwrap();
    bookmarks::remove(&mut db, std::slice::from_ref(&f)).unwrap();
    bookmarks::put_back(&mut db, &removed).unwrap();
    assert_eq!((outline(&mut db, "bar"), outline(&mut db, "other")), (String::new(), "b".into()), "its folder is gone");
    add(&mut db, "z", "other", false);
    assert_eq!(outline(&mut db, "other"), "b z");
    assert!(bookmarks::remove(&mut db, &["bar".into()]).is_err());
}

/// Nothing in VANTA makes them, but a damaged file may have them.
#[test]
fn folders_inside_each_other_dont_hang_the_store() {
    let mut db = empty();
    let (a, b) = (add(&mut db, "a", "bar", true), add(&mut db, "b", "bar", true));
    let page = add(&mut db, "page", "bar", false);
    db.execute("UPDATE bookmarks SET parent = iif(id = ?1, ?2, ?1) WHERE id IN (?1, ?2)", [&a, &b]).unwrap();
    bookmarks::move_to(&mut db, std::slice::from_ref(&page), &a, None).unwrap();
    bookmarks::remove(&mut db, std::slice::from_ref(&b)).unwrap();
    assert_eq!(bookmarks::all(&mut db).unwrap().len(), 2, "only the two that are always there");
}

#[test]
fn a_bookmark_is_changed_in_its_place() {
    let mut db = empty();
    let a = add(&mut db, "a", "bar", false);
    add(&mut db, "b", "bar", false);
    let tags = [" news ", "News", "", "daily"].map(String::from).to_vec();
    let new = Bookmark { id: a.clone(), title: " Better ".into(), url: Some("https://better.com".into()), tags, ..Bookmark::default() };
    let kept = bookmarks::save(&mut db, &new).unwrap();
    assert_eq!((kept.title.as_str(), kept.tags, kept.parent.as_deref(), kept.added), ("Better", vec!["news".into(), "daily".into()], Some("bar"), 7.0));
    assert_eq!(outline(&mut db, "bar"), "Better b");
    for bad in [
        Bookmark { url: None, ..new.clone() },
        Bookmark { url: Some(" ".into()), ..new.clone() },
        Bookmark { id: "gone".into(), ..new.clone() },
        Bookmark { id: "bar".into(), url: None, ..new.clone() },
        Bookmark { id: String::new(), parent: Some(a), ..new },
    ] {
        assert_eq!(bookmarks::save(&mut db, &bad).unwrap_err().kind, Kind::Refused);
    }
}

// ---- Icons ----

#[test]
fn icons_are_kept_once_and_as_long_as_something_uses_them() {
    let mut db = empty();
    let names = [b"1", b"2", b"3", b"4", b"5"].map(|bytes| {
        let name = favicons::hash(bytes);
        favicons::save(&mut db, &name, bytes).unwrap();
        favicons::save(&mut db, &name, bytes).unwrap();
        name
    });
    assert!(names[0].len() == 32 && names[0] != names[1]);
    assert_eq!(favicons::get(&mut db, &names[0]).unwrap().unwrap(), b"1");
    assert!(favicons::save(&mut db, "big", &vec![0; 300_000]).is_err());
    let address = |n: usize| format!("/favicon/{}", names[n]);
    history::record(&mut db, "https://a.com/", "A", false, 1.0).unwrap();
    history::icon(&mut db, "https://a.com/", &address(0)).unwrap();
    bookmarks::save(&mut db, &Bookmark { url: Some("https://a.com".into()), icon: Some(address(1)), ..Bookmark::default() }).unwrap();
    db.execute("INSERT INTO tabs VALUES ('t', 0, ?)", [json!({"icon": address(2)}).to_string()]).unwrap();
    db.execute("INSERT INTO closed VALUES ('c', 0, ?)", [json!({"tabs": [[0, {"icon": address(3)}]]}).to_string()]).unwrap();
    assert_eq!(favicons::sweep(&db).unwrap(), 1);
    assert_eq!(favicons::get(&mut db, &names[4]).unwrap(), None);
    assert!(names[..4].iter().all(|n| favicons::get(&mut db, n).unwrap().is_some()));
}

/// A site can draw a new one every second.
#[test]
fn icons_nothing_uses_dont_pile_up_while_vanta_runs() {
    let mut db = empty();
    history::record(&mut db, "https://a.com/", "A", false, 1.0).unwrap();
    for n in 0..1000u32 {
        let name = favicons::hash(&n.to_le_bytes());
        favicons::save(&mut db, &name, &n.to_le_bytes()).unwrap();
        if n == 0 {
            history::icon(&mut db, "https://a.com/", &format!("/favicon/{name}")).unwrap();
        }
    }
    let kept: u32 = db.query_row("SELECT count(*) FROM favicons", [], |r| r.get(0)).unwrap();
    assert!(kept <= 200, "{kept}");
    assert!(favicons::get(&mut db, &favicons::hash(&0u32.to_le_bytes())).unwrap().is_some(), "the one in use stays");
    assert!(favicons::get(&mut db, &favicons::hash(&950u32.to_le_bytes())).unwrap().is_some(), "so does one whose page isn't written yet");
}

#[test]
fn what_was_downloaded_is_kept_and_what_was_cut_off_says_so() {
    let mut db = empty();
    let one = |id: &str, started, state| Download { id: id.into(), started, state, speed: 9.0, can_resume: true, ..Default::default() };
    downloads::save(&mut db, &one("done", 1.0, DownloadState::Going)).unwrap();
    downloads::save(&mut db, &one("done", 1.0, DownloadState::Done)).unwrap();
    downloads::save(&mut db, &one("cut", 2.0, DownloadState::Paused)).unwrap();
    let all = downloads::all(&mut db).unwrap();
    let states: Vec<_> = all.iter().map(|d| (d.id.as_str(), d.state, d.problem.is_some(), d.can_resume)).collect();
    assert_eq!(states, [("cut", DownloadState::Failed, true, false), ("done", DownloadState::Done, false, false)]);
    downloads::remove(&mut db, &["cut".into()]).unwrap();
    assert_eq!(downloads::all(&mut db).unwrap().len(), 1);
}

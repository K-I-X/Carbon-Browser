use super::*;
use crate::{
    index::{Collection, Document, Writer, tests::folder},
    source::Request,
};
use std::{collections::HashMap, sync::mpsc};
use vanta_core::api::search::{Answer, Picture, Spot, Weighed, Words};

const NOW: Millis = 1_767_225_600_000.0;
const DAY: Millis = 86_400_000.0;

fn words(text: &str) -> Vec<Words> {
    vec![Words { text: text.into(), hit: false }]
}

fn doc(url: &str, title: &str, text: &str, standing: f64) -> Document {
    Document { url: url.into(), title: title.into(), text: text.into(), standing, seen: NOW, language: Some("en".into()), adult: Some(false), collection: "sample".into(), ..Default::default() }
}

/// A small index of made-up pages.
fn index(name: &str) -> PathBuf {
    let path = folder(name).join("index.db");
    let mut writer = Writer::open(&path).unwrap();
    writer.collection(&Collection { id: "sample".into(), name: "Samples".into(), credit: "Made up for a test".into(), ..Default::default() }).unwrap();
    let filler = |n: usize| format!("{} This is page {n} and it says something else about topic{n} and subject{}.", ["Otters live in rivers.", "A river runs to the sea."][n % 2], n * 7);
    let mut all = vec![
        Document {
            short: "aquatic mammals".into(),
            facts: vec![("Family".into(), "Mustelidae".into())],
            names: vec!["ثعلب الماء".into()],
            ..doc("https://wiki.example/Otter", "Otter", "Otters are carnivorous mammals in the subfamily Lutrinae. They eat fish and hold hands.\n# What do otters eat?\nOtters eat fish, crabs and sea urchins. They need a lot of food every day.\n# Range\nThey live on every continent except Australia and Antarctica.", 0.8)
        },
        doc("https://zoo.example/otters", "Our otters | Example Zoo", "Visit the otters at the zoo. Feeding is at noon.", 0.4),
        doc("https://news.example/otter-returns", "Otter returns to the city river", "An otter was seen in the city for the first time in forty years.", 0.5),
        Document { date: Some(NOW - 2.0 * DAY), kind: SearchKind::News, ..doc("https://news.example/otter-new", "Otter family moves into the harbour", "Harbour workers saw a family of otters this week.", 0.5) },
        Document { date: Some(NOW - 900.0 * DAY), kind: SearchKind::News, ..doc("https://news.example/otter-old", "Otter count is done", "The count of otters ended.", 0.5) },
        Document { official: true, site: "Example Bank".into(), names: vec!["EXB".into(), "بنك المثال".into()], ..doc("https://www.examplebank.example/", "Example Bank", "Accounts, cards and loans.", 0.3) },
        doc("https://blog.example/example-bank-review", "Example Bank review: cards, loans and the Example Bank app", "We tried Example Bank for a year. Example Bank is a bank.", 0.9),
        Document { adult: Some(true), ..doc("https://adult.example/otters", "Otters for adults", "Otters otters otters.", 0.9) },
        Document { adult: None, ..doc("https://unknown.example/otters", "Otters of unknown kind", "Otters nobody judged.", 0.2) },
        Document { language: Some("ar".into()), ..doc("https://ar.example/otter", "ثعلب الماء في الأنهار", "ثعلب الماء حيوان ثديي يعيش في الأنهار ويأكل الأسماك.", 0.5) },
        Document { kind: SearchKind::Images, picture: Some(Picture { small: "https://img.example/s.jpg".into(), width: 800, height: 400, licence: "CC BY-SA 4.0".into(), ..Default::default() }), ..doc("https://img.example/otter", "An otter swims", "", 0.5) },
    ];
    for (name, latitude) in [("Salmiya", 29.33), ("Jahra", 29.34)] {
        let longitude = if name == "Salmiya" { 48.07 } else { 47.66 };
        let place = |title: &str, kind: &str, by: f64| Document {
            kind: SearchKind::Maps,
            place: Some(Spot { latitude: latitude + by, longitude, address: name.into(), kind: kind.into(), ..Default::default() }),
            ..doc(&format!("https://map.example/{name}/{title}"), title, kind, 0.3)
        };
        all.push(Document { standing: 0.6, ..place(name, "town", 0.0) });
        all.push(place(&format!("Corner Pharmacy {name}"), "pharmacy", 0.001));
        all.push(place(&format!("Green Pharmacy {name}"), "pharmacy", 0.03));
    }
    all.extend((0..60).map(|n| doc(&format!("https://site{}.example/{n}", n % 9), &format!("Page {n} about a river"), &filler(n), 0.3)));
    for document in &all {
        writer.add(document).unwrap();
    }
    writer.finish(NOW).unwrap();
    path
}

/// A source with made-up answers. What it is asked for decides how it behaves.
struct Sample {
    id: &'static str,
    wait: u64,
    items: Vec<(&'static str, &'static str, &'static str)>,
    cards: Vec<&'static str>,
}

impl Source for Sample {
    fn about(&self) -> vanta_core::api::search::Source {
        vanta_core::api::search::Source { id: self.id.into(), kinds: vec![SearchKind::Web, SearchKind::Videos], on: true, ..Default::default() }
    }
    fn ask(&self, _: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        if had.is_empty() { vec![Request::get(format!("https://{}.example/{}", self.id, self.wait))] } else { vec![] }
    }
    fn read(&self, _: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        assert_eq!(had.len(), 1);
        let items = self.items.iter().map(|(url, title, text)| Found { url: url.to_string(), title: words(title), snippet: words(text), ..Default::default() }).collect();
        let cards = self.cards.iter().filter(|c| **c != "empty").map(|c| Card { kind: c.to_string(), data: serde_json::json!({"now": 1}), ..Default::default() }).collect();
        Ok(Reply { items, cards, answers: vec![Answer { kind: "fact".into(), text: words(self.id), url: "https://a.example".into(), ..Default::default() }], ..Default::default() })
    }
    fn suggest(&self, _: &str, _: Option<&str>) -> Option<Request> {
        Some(Request::get(format!("https://{}.example/{}", self.id, self.wait)))
    }
    fn suggestions(&self, _: &[u8]) -> Vec<String> {
        self.items.iter().map(|i| i.1.to_string()).collect()
    }
    fn cards(&self, _: &Ask) -> Vec<&'static str> {
        self.cards.iter().map(|c| if *c == "empty" { "weather" } else { c }).collect()
    }
}

/// Waits as long as the address says, and fails for the address `…/404`.
struct Slow;
impl Fetch for Slow {
    fn fetch(&self, _: &Id, request: &Request, stop: &AtomicBool) -> Result<Vec<u8>, String> {
        let wait: u64 = request.url.rsplit('/').next().unwrap().parse().unwrap();
        if wait == 404 {
            return Err("It can't be reached.".into());
        }
        let until = Instant::now() + Duration::from_millis(wait);
        while Instant::now() < until {
            if stop.load(Ordering::Relaxed) {
                return Err("stopped".into());
            }
            thread::sleep(Duration::from_millis(2));
        }
        Ok(vec![])
    }
}

fn engine(name: &str, sources: Vec<Sample>) -> Arc<Engine> {
    let sources = sources.into_iter().map(|s| Arc::new(s) as Arc<dyn Source>).collect();
    Arc::new(Engine::new(Some(&index(name)), sources, Arc::new(Slow)))
}

fn sample(id: &'static str, wait: u64, items: &[(&'static str, &'static str, &'static str)]) -> Sample {
    Sample { id, wait, items: items.to_vec(), cards: vec![] }
}

fn asked(text: &str) -> Search {
    Search { text: text.into(), ..Default::default() }
}

fn urls(results: &Results) -> Vec<String> {
    results.items.iter().map(|i| i.url.clone()).collect()
}

/// Runs a search to its end: everything that was told, and the search.
fn run(engine: &Arc<Engine>, search: Search, you: You) -> (Vec<Results>, Running) {
    let (send, told) = mpsc::channel();
    let running = engine.start(search, you, move |r| _ = send.send(r));
    let mut all = vec![];
    while let Ok(results) = told.recv_timeout(Duration::from_secs(12)) {
        let done = results.done;
        all.push(results);
        if done {
            break;
        }
    }
    assert!(all.last().is_some_and(|r| r.done), "it never ended");
    (all, running)
}

fn at_once(engine: &Engine, search: Search) -> Results {
    engine.at_once(search, You::default())
}

#[test]
fn the_index_alone_answers() {
    let engine = engine("alone", vec![]);
    let (told, running) = run(&engine, asked("otters"), You::default());
    assert_eq!(told.len(), 1);
    let results = &told[0];
    assert_eq!(results.items[0].url, "https://wiki.example/Otter");
    assert!(results.items.iter().all(|i| i.sources == [OWN]));
    assert_eq!(results.about.as_ref().unwrap().short, "aquatic mammals");
    assert!(!urls(results).contains(&"https://adult.example/otters".to_string()));
    assert!(!urls(results).contains(&"https://img.example/otter".to_string()), "pictures have their own list");
    assert_eq!(results.notes.iter().find(|n| n.kind == "unsafe").unwrap().count, 1);
    assert!(results.items[0].title.iter().any(|w| w.hit && w.text == "Otter"));
    assert_eq!((results.sources[0].source.as_str(), results.sources[0].trouble.as_ref()), (OWN, None));
    let why = running.why("https://wiki.example/Otter");
    assert!(why.len() >= 3 && why[0].share >= why[1].share && why.iter().all(|r| !r.text.is_empty()), "{why:?}");
    assert!(running.why("https://other.example").is_empty());
}

#[test]
fn names_passages_questions_and_the_other_language() {
    let engine = engine("names", vec![]);
    for name in ["example bank", "exb", "بنك المثال", "Example Bank login"] {
        assert_eq!(at_once(&engine, asked(name)).items[0].url, "https://www.examplebank.example/", "{name}");
    }
    let results = at_once(&engine, asked("what do otters eat"));
    let passage = results.answers.iter().find(|a| a.kind == "passage").unwrap();
    assert_eq!(passage.url, "https://wiki.example/Otter");
    assert!(passage.text.iter().map(|w| w.text.as_str()).collect::<String>().starts_with("Otters eat fish, crabs"));
    assert!(at_once(&engine, asked("what do pelicans eat")).answers.is_empty());
    assert_eq!(at_once(&engine, asked("otter")).questions[0].question, "What do otters eat?");
    let arabic = at_once(&engine, asked("ثعلب الماء"));
    assert!(urls(&arabic)[..2].contains(&"https://ar.example/otter".to_string()), "{:?}", urls(&arabic));
    assert!(urls(&arabic)[..2].contains(&"https://wiki.example/Otter".to_string()), "the English page has the Arabic name");
}

#[test]
fn what_is_in_quotes_is_checked_again_for_sources() {
    let engine = engine("quotes", vec![sample("ext", 5, &[("https://ext.example/1", "Hands", "They hold the hands"), ("https://ext.example/2", "We HOLD hands", "")])]);
    let (told, _running) = run(&engine, asked("\"hold hands\""), You::default());
    assert_eq!(urls(told.last().unwrap()).iter().filter(|u| u.contains("ext.")).collect::<Vec<_>>(), ["https://ext.example/2"]);
}

#[test]
fn a_slip_is_corrected_and_the_way_back_is_open() {
    let engine = engine("slip", vec![]);
    let results = at_once(&engine, asked("rivr otters"));
    assert_eq!((results.spelling.as_deref(), results.corrected, results.search.text.as_str()), (Some("river otters"), true, "rivr otters"));
    assert!(!results.items.is_empty());
    let typed = at_once(&engine, Search { as_typed: true, ..asked("rivr otters") });
    assert_eq!((typed.spelling, typed.corrected), (None, false));
    // Nor is another ending good enough then, but a page may still lack a word.
    let typed = |text: &str| urls(&at_once(&engine, Search { as_typed: true, ..asked(text) }));
    assert!(typed("harbor").is_empty() && typed("count").iter().all(|u| u.contains("otter-old")) && !typed("harbour continent").is_empty());
    assert_eq!(typed("site:zoo.example").len(), 1);
    assert!(!typed("return").iter().any(|u| u.contains("otter-returns")) && urls(&at_once(&engine, asked("return"))).iter().any(|u| u.contains("otter-returns")));
}

#[test]
fn suggestions_come_from_outside_only_when_asked_for() {
    let engine = engine("offer", vec![sample("ext", 5, &[("", "otter", ""), ("", "otter cubs", "")]), sample("gone", 404, &[("", "never", "")])]);
    let you = You::default();
    assert!(engine.suggest("ott", &you).contains(&"Otter".to_string()));
    let more = engine.suggest_outside("ott", None, &you, &AtomicBool::new(false));
    assert!(more.contains(&"otter cubs".to_string()) && !more.contains(&"otter".to_string()) && !more.contains(&"never".to_string()), "{more:?}");
    let off = You { off: vec![OWN.into(), "ext".into()], ..Default::default() };
    assert!(engine.suggest_outside("ott", None, &off, &AtomicBool::new(false)).is_empty());
}

#[test]
fn every_filter_holds() {
    let engine = engine("filters", vec![]);
    for (text, all_have, not) in [
        ("otters site:zoo.example", "zoo.example", ""),
        ("otters -site:wiki.example", "", "wiki.example"),
        ("otters site:news.example/otter-ret", "otter-returns", ""),
        ("otter inurl:returns", "otter-returns", ""),
        ("intitle:returns otter", "otter-returns", ""),
        ("otters -fish", "", "wiki.example/Otter"),
        ("\"hold hands\"", "wiki.example", ""),
        ("\"eat * and hold\"", "wiki.example", ""),
        ("lang:ar ثعلب", "ar.example", ""),
    ] {
        let found = urls(&at_once(&engine, asked(text)));
        assert!(!found.is_empty() && found.iter().all(|u| u.contains(all_have) && (not.is_empty() || !u.contains(not))), "{text}: {found:?}");
    }
    assert_eq!(urls(&at_once(&engine, asked("otters site:zoo.example OR site:ar.example"))), ["https://zoo.example/otters", "https://ar.example/otter"]);
    // One page has each, none has both.
    let (told, _running) = run(&engine, asked("harbour continent"), You::default());
    assert!(told[0].items.len() >= 2 && told[0].notes.iter().any(|n| n.kind == "few" && n.count == 0), "{:?} {:?}", urls(&told[0]), told[0].notes);
    for nothing in ["harbour AND continent", "\"hands hold\"", "\"eat * hands\""] {
        assert!(at_once(&engine, asked(nothing)).items.is_empty(), "{nothing}");
    }
    let strict = at_once(&engine, Search { safe: Safe::Strict, ..asked("otters") });
    assert!(!urls(&strict).iter().any(|u| u.contains("unknown") || u.contains("adult")));
    let off = at_once(&engine, Search { safe: Safe::Off, ..asked("otters") });
    assert!(urls(&off).iter().any(|u| u.contains("adult")));
    let dated = at_once(&engine, Search { from: Some(NOW - 30.0 * DAY), ..asked("otters") });
    assert_eq!(urls(&dated), ["https://news.example/otter-new"]);
    assert!(dated.notes.iter().any(|n| n.kind == "undated" && n.count >= 3), "{:?}", dated.notes);
    let odd = at_once(&engine, asked("otters contains:mp3"));
    assert!(odd.notes.iter().any(|n| n.kind == "plain" && n.what.contains("contains")), "{:?}", odd.notes);
    let images = at_once(&engine, Search { kind: SearchKind::Images, ..asked("otter") });
    assert_eq!(urls(&images), ["https://img.example/otter"]);
    for (name, value, left) in [("shape", "wide", 1), ("shape", "tall", 0), ("licence", "shareCommercially", 1), ("size", "small", 0)] {
        let filters = [(name.to_string(), value.to_string())].into();
        assert_eq!(at_once(&engine, Search { kind: SearchKind::Images, filters, ..asked("otter") }).items.len(), left, "{name}={value}");
    }
    let filters = [("colour".to_string(), "red".to_string())].into();
    assert!(at_once(&engine, Search { kind: SearchKind::Images, filters, ..asked("otter") }).notes.iter().any(|n| n.kind == "filter" && n.what == "colour"));
}

#[test]
fn near_means_near() {
    let engine = engine("near", vec![]);
    let maps = |text: &str, near: Option<&str>| at_once(&engine, Search { kind: SearchKind::Maps, near: near.map(String::from), ..asked(text) });
    for (found, first) in [(maps("pharmacy", Some("Salmiya")), "Corner%20Pharmacy%20Salmiya"), (maps("pharmacy near me", Some("29.34,47.66")), "Corner%20Pharmacy%20Jahra"), (maps("صيدلية pharmacy الجهراء", None), "Jahra")] {
        let first_url = found.items[0].url.replace(' ', "%20");
        assert!(first_url.contains(first), "{first}: {:?}", urls(&found));
    }
    let web = at_once(&engine, Search { near: Some("Salmiya".into()), ..asked("pharmacy near me") });
    assert!(web.groups.iter().any(|g| g.kind == SearchKind::Maps && g.items[0].url.contains("Salmiya")), "{:?}", web.groups);
}

#[test]
fn what_is_shown_never_moves_and_late_ones_come_below() {
    let engine = engine(
        "moves",
        vec![
            sample("fast", 30, &[("https://fast.example/1", "Otter facts for everyone", "All about otters and what they do."), ("https://wiki.example/Otter", "Otter", "Otters are mammals"), ("https://news.example/otter-returns", "Otter returns to the city river", "An otter")]),
            sample("late", 1100, &[("https://late.example/1", "Otters", "Otters, the very best page about otters")]),
            sample("gone", 404, &[]),
        ],
    );
    let (told, running) = run(&engine, asked("otters"), You::default());
    assert!(told.len() >= 3, "{}", told.len());
    assert!(!told[0].items.is_empty() && told[0].items.len() <= 3, "the sure ones at once: {:?}", urls(&told[0]));
    for pair in told.windows(2) {
        let (old, new) = (urls(&pair[0]), urls(&pair[1]));
        assert_eq!(new[..old.len()], old, "something moved");
    }
    let last = told.last().unwrap();
    assert_eq!(last.items[0].sources, [OWN, "fast"], "found by both");
    assert_eq!(urls(last).iter().filter(|u| u.contains("wiki.example/Otter")).count(), 1);
    assert_eq!(urls(last).last().unwrap(), "https://late.example/1");
    assert!(urls(last).contains(&"https://fast.example/1".to_string()));
    let heard: HashMap<&str, (bool, u32)> = last.sources.iter().map(|h| (h.source.as_str(), (h.trouble.is_some(), h.count))).collect();
    assert_eq!((heard["fast"], heard["late"], heard["gone"]), ((false, 3), (false, 1), (true, 0)));
    assert!(last.sources.iter().all(|h| h.ms.is_some()));
    assert!(last.answers.iter().any(|a| a.source == "late"));
    let agreed = |url: &str| lock(&running.work).as_ref().unwrap().shown.iter().any(|i| i.entry.url == url && i.parts.iter().any(|p| p.0 == Factor::Agreed));
    assert!(agreed("https://news.example/otter-returns"), "{:?}", urls(&told[0]));
    assert!(!agreed("https://wiki.example/Otter"), "it stood there before the other source answered");
}

#[test]
fn a_stopped_search_says_nothing_more() {
    let engine = engine("stop", vec![sample("slow", 400, &[("https://slow.example", "Otters", "otters")])]);
    let (send, told) = mpsc::channel();
    let running = engine.start(asked("otters"), You::default(), move |r| _ = send.send(r));
    assert!(!told.recv_timeout(Duration::from_secs(5)).unwrap().done);
    let stopped = Instant::now();
    drop(running);
    assert!(told.recv_timeout(Duration::from_millis(900)).is_err());
    assert!(stopped.elapsed() < Duration::from_millis(600), "the thread should end at once, not after the last call");
}

#[test]
fn without_an_index_or_with_it_off_the_sources_answer() {
    let only = || vec![sample("only", 5, &[("https://only.example/a", "Otters", "About otters"), ("javascript:alert(1)", "Otters", "x"), ("https://only.example/b", "Otter <b>cubs</b>", "About young otters")])];
    let none = Arc::new(Engine::new(None, only().into_iter().map(|s| Arc::new(s) as Arc<dyn Source>).collect(), Arc::new(Slow)));
    let broken = folder("broken").join("index.db");
    std::fs::write(&broken, "not a database").unwrap();
    let broken = Arc::new(Engine::new(Some(&broken), only().into_iter().map(|s| Arc::new(s) as Arc<dyn Source>).collect(), Arc::new(Slow)));
    let off = engine("off", only());
    for (engine, you) in [(none, You::default()), (broken, You::default()), (off, You { off: vec![OWN.into()], ..Default::default() })] {
        let (told, _running) = run(&engine, asked("otters"), you);
        assert_eq!(urls(told.last().unwrap()), ["https://only.example/a", "https://only.example/b"]);
    }
    let nobody = Arc::new(Engine::new(None, vec![], Arc::new(Slow)));
    assert!(run(&nobody, asked("otters"), You::default()).0[0].items.is_empty());
}

#[test]
fn hidden_sites_weights_and_lenses() {
    let engine = engine("rules", vec![sample("ext", 5, &[("https://bad.example/x", "Otters", "otters"), ("https://good.example/x", "Otters here", "otters")])]);
    let hidden = ["bad.example".to_string(), "zoo.example".to_string()];
    let weighed = [Weighed { domain: "news.example".into(), weight: 2 }];
    let you = You { rules: Rules::new(&weighed, &hidden, None), ..Default::default() };
    let (told, running) = run(&engine, asked("otters"), you.clone());
    let last = told.last().unwrap();
    assert!(!urls(last).iter().any(|u| u.contains("bad.") || u.contains("zoo.")), "{:?}", urls(last));
    assert_eq!(last.notes.iter().find(|n| n.kind == "hidden").unwrap().count, 2);
    let named = engine.at_once(asked("otters site:zoo.example"), you.clone());
    assert_eq!((urls(&named).len(), named.notes.iter().any(|n| n.kind == "shown" && n.what == "zoo.example")), (1, true));
    let lifted = last.items.iter().find(|i| i.url.contains("news.example")).unwrap();
    assert!(lifted.moved && running.why(&lifted.url).iter().any(|r| r.by.as_deref() == Some("you")));
    let plain = Search { plain: true, ..asked("otters") };
    let (told, _running) = run(&engine, plain, you);
    assert!(urls(told.last().unwrap()).iter().any(|u| u.contains("bad.")) && told.last().unwrap().items.iter().all(|i| !i.moved));

    let lens = Lens::read("! name: Test\nnever wiki.example\nhigher good.example 10").unwrap();
    let moves = running.with_lens(&lens);
    assert_eq!(moves.len(), last.items.len());
    assert!(moves[0].url.contains("good.example") && moves[0].to == Some(1) && moves[0].from > 1, "{moves:?}");
    assert_eq!(moves.iter().find(|m| m.url.contains("wiki")).unwrap().to, None);
    let strong = Lens::read("! name: Strong\nhigher bad.example 10").unwrap();
    let (told, _running) = run(&engine, asked("otters"), You { rules: Rules::new(&[], &hidden, Some(strong)), ..Default::default() });
    assert!(!urls(told.last().unwrap()).iter().any(|u| u.contains("bad.")), "the person's never wins over every lens");
    let you = You { rules: Rules::new(&[], &[], Some(lens)), ..Default::default() };
    let (told, running) = run(&engine, Search { lens: Some("mine".into()), ..asked("otters") }, you);
    let last = told.last().unwrap();
    assert!(!urls(last).iter().any(|u| u.contains("wiki.")));
    assert_eq!(last.notes.iter().find(|n| n.kind == "lens").unwrap().count, 1);
    assert!(running.why("https://good.example/x").iter().any(|r| r.by.as_deref() == Some("mine") && r.text == "Your lens lifts it (“Test”, line 3): higher good.example 10"));
}

#[test]
fn cards_keep_their_place_and_say_when_nothing_came() {
    let card = |id, wait, cards: &[&'static str]| Sample { cards: cards.to_vec(), ..sample(id, wait, &[]) };
    let engine = engine("cards", vec![card("sky", 60, &["weather"]), card("dry", 30, &["empty"]), card("off", 404, &["currency"])]);
    let (told, _running) = run(&engine, asked("otters"), You::default());
    assert_eq!(told[0].cards.iter().filter(|c| c.data.is_null() && c.gap.is_none()).count(), 3);
    let last = &told.last().unwrap().cards;
    assert_eq!(last.len(), 3);
    assert!(last.iter().any(|c| c.source == "sky" && !c.data.is_null() && c.gap.is_none()));
    assert!(last.iter().any(|c| c.source == "dry" && c.gap.is_some()));
    assert!(last.iter().any(|c| c.source == "off" && c.gap.as_deref() == Some("It can't be reached.")));
}

#[test]
fn the_next_page_goes_on_where_the_last_one_ended() {
    let engine = engine("pages", vec![]);
    let page = |n: u32| at_once(&engine, Search { page: n, ..asked("river") });
    let (one, two, three) = (page(1), page(2), page(3));
    assert!(one.more && one.items.len() == 10 && two.items.len() == 10);
    let all: HashSet<String> = [&one, &two, &three].iter().flat_map(|p| urls(p)).collect();
    assert_eq!(all.len(), one.items.len() + two.items.len() + three.items.len(), "nothing comes twice");
    // After a restart nobody remembers page one.
    let fresh = engine_again(&engine);
    let again = at_once(&fresh, Search { page: 2, ..asked("river") });
    assert!(urls(&again).iter().all(|u| !urls(&one).contains(u)));
}

fn engine_again(engine: &Engine) -> Engine {
    Engine::new(engine.index.as_deref(), vec![], Arc::new(Slow))
}

#[test]
fn no_site_fills_the_page() {
    let engine = engine("crowd", vec![]);
    let found = at_once(&engine, asked("river"));
    let mut times: HashMap<String, usize> = HashMap::new();
    found.items.iter().for_each(|i| *times.entry(i.shown.host.clone()).or_default() += 1);
    assert!(times.values().all(|n| *n <= 2), "{times:?}");
}

#[test]
fn the_list_of_sources_says_what_the_index_holds() {
    let engine = engine("list", vec![sample("ext", 5, &[])]);
    let list = engine.sources(&You { off: vec!["ext".into()], ..Default::default() });
    assert_eq!(list.len(), 2);
    assert!(list[0].own && list[0].on && list[0].holds.as_ref().unwrap().contains("pages from") && list[0].credit == "Made up for a test");
    assert!(!list[1].on);
}

#[test]
fn nothing_typed_can_break_a_search() {
    let engine = engine("odd", vec![sample("ext", 0, &[("https://x.example/\u{202e}", "\u{0}الكويت\u{fe0f}", "😀\u{301}")])]);
    let parts = ["\"", "-", "(", "OR", "site:", "otter", "الكويت", "*", ":", "😀", "NEAR(", "title:", "{", "^", "=kweb", "'", "before:2020", "near me"];
    for a in parts {
        for b in parts {
            let text = format!("{a} {b}{a}{b} {b}");
            at_once(&engine, asked(&text));
            at_once(&engine, Search { kind: SearchKind::Maps, near: Some(a.into()), page: 2, ..asked(&text) });
        }
    }
    for n in 0..20 {
        run(&engine, Search { text: "otter ".repeat(n * 20), page: u32::MAX, ..Default::default() }, You::default());
    }
}

#[test]
fn arabic_and_english_find_each_other() {
    let path = folder("both").join("index.db");
    let mut writer = Writer::open(&path).unwrap();
    let from = |region: &str, url: &str, title: &str, text: &str| Document { region: Some(region.into()), language: None, ..doc(url, title, text, 0.4) };
    for document in [
        from("KW", "https://a.example/kuwait", "الكويت", "الكويت دولة عربية تطل على الخليج."),
        from("KW", "https://b.example/visa", "شروط التأشيرة", "شروط الحصول على visa لدخول الكويت للزيارة."),
        from("KW", "https://c.example/visa", "Kuwait visa requirements", "What you need for a visa for Kuwait."),
        from("KW", "https://d.example/garage", "ورشة سيارات الشويخ", "تصليح كل أنواع السيارات."),
        from("KW", "https://e.example/garage", "كراج السلام", "كراج في الشويخ يفتح كل يوم."),
        from("US", "https://f.example/eat", "Restaurants on Hawally Street", "Restaurants of our town."),
        from("KW", "https://g.example/eat", "Restaurants in Hawally", "Where to eat in Hawally."),
    ] {
        writer.add(&document).unwrap();
    }
    writer.finish(NOW).unwrap();
    let engine = Engine::new(Some(&path), vec![], Arc::new(Slow));
    let found = |text: &str| urls(&at_once(&engine, asked(text)));
    let all = found("الكويت");
    assert_eq!(all[0], "https://a.example/kuwait");
    for written in ["كويت", "اَلْكُوَيْت", "الكويـت"] {
        let (mut these, mut those) = (found(written), all.clone());
        these.sort();
        those.sort();
        assert_eq!(these, those, "{written}");
    }
    let mixed = found("شروط visa kuwait");
    assert!(mixed.iter().any(|u| u.contains("b.example")) && mixed.iter().any(|u| u.contains("c.example")), "{mixed:?}");
    assert_eq!(found("كراج")[..2], ["https://e.example/garage", "https://d.example/garage"]);
    assert_eq!(found("restaurants hawally")[0], "https://g.example/eat");
    assert_eq!(found("مطاعم حولي")[0], "https://g.example/eat");
}

use super::*;
use std::path::PathBuf;

/// A new empty folder for one test.
pub(crate) fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("vanta-search-{}-{name}", std::process::id()));
    _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn page(url: &str, title: &str, text: &str) -> Document {
    Document { url: url.into(), title: title.into(), text: text.into(), standing: 0.5, seen: 1000.0, ..Default::default() }
}

fn lorem(n: usize) -> String {
    (0..n).map(|i| format!("word{} ", i * 7919 % 1013)).collect()
}

#[test]
fn what_is_written_is_read_again() {
    let path = folder("round").join("i.db");
    let mut w = Writer::open(&path).unwrap();
    w.collection(&Collection { id: "c".into(), name: "Samples".into(), licence: "CC0".into(), ..Default::default() }).unwrap();
    let place = Spot { latitude: 29.3, longitude: 48.0, address: "Salmiya".into(), ..Default::default() };
    let doc = Document {
        names: vec!["KFH".into(), "بيت التمويل الكويتي".into()],
        language: Some("en-GB".into()),
        region: Some("kw".into()),
        date: Some(1_704_067_200_000.0),
        collection: "c".into(),
        site: "Kuwait Finance House".into(),
        official: true,
        place: Some(place.clone()),
        facts: vec![("Founded".into(), "1977".into())],
        ..page("https://www.kfh.com/en/", "Kuwait Finance House", "# Branches\nA bank with branches all over Kuwait.")
    };
    assert_eq!(w.add(&doc).unwrap(), Added::New);
    assert!(Reader::open(&path).is_err(), "it isn't finished");
    w.finish(5000.0).unwrap();

    let r = Reader::open(&path).unwrap();
    for question in ["bank", "title : bank", "branch", "تمويل", "kfh", "=rkw", "=len", "=hkfh.com", "=hcom", "=official", "=y2024", "=kany"] {
        let hits = r.first(&format!("\"{}\"", question.replace("title : ", "")), 9).unwrap();
        assert_eq!(hits.len(), 1, "{question}");
        assert_eq!(r.fitting(&format!("\"{}\"", question.replace("title : ", "")), 9).unwrap(), hits);
    }
    let entry = r.by_url("http://kfh.com/en").unwrap().unwrap();
    assert_eq!((entry.title.as_str(), entry.names.len(), entry.host.as_str()), ("Kuwait Finance House", 2, "kfh.com"));
    assert_eq!((entry.language.as_deref(), entry.region.as_deref(), entry.official), (Some("en"), Some("KW"), true));
    assert_eq!((entry.place, entry.facts.len()), (Some(place), 1));
    assert!(r.text(entry.id).unwrap().contains("# Branches"));
    assert_eq!(r.around(29.0, 48.2, 0.5, 9).unwrap(), [(entry.id, 29.3, 48.0)]);
    let holds = r.holds().unwrap();
    assert_eq!((holds.documents, holds.sites, holds.built, r.documents().unwrap()), (1, 1, 5000.0, 1));
    assert_eq!((holds.collections[0].name.as_str(), holds.collections[0].documents), ("Samples", 1));
    assert_eq!(r.word("kuwait").unwrap().unwrap().shown, None);
    assert_eq!(r.hints("kuwait fin", 5).unwrap()[0].0, "Kuwait Finance House");
    assert_eq!(r.hints("kf", 5).unwrap()[0].0, "KFH");
}

#[test]
fn a_document_is_renewed_by_its_address_and_removed() {
    let path = folder("renew").join("i.db");
    let mut w = Writer::open(&path).unwrap();
    w.add(&page("https://a.org/x", "Old title", "one two three")).unwrap();
    w.add(&page("https://a.org/gone", "Gone", "nothing")).unwrap();
    w.finish(1.0).unwrap();

    let mut w = Writer::open(&path).unwrap();
    assert_eq!(w.seen("https://www.a.org/x/").unwrap(), Some(1000.0));
    assert_eq!(w.add(&Document { seen: 2000.0, ..page("https://a.org/x", "Old title", "one two three") }).unwrap(), Added::Same);
    assert_eq!(w.seen("https://a.org/x").unwrap(), Some(2000.0));
    assert_eq!(w.not_seen_since("", 1500.0).unwrap(), ["https://a.org/gone"]);
    assert!(w.remove("https://a.org/gone").unwrap() && !w.remove("https://a.org/gone").unwrap());
    assert_eq!(w.add(&page("https://a.org/x", "New title", "one two three")).unwrap(), Added::Changed);
    w.finish(2.0).unwrap();

    let r = Reader::open(&path).unwrap();
    assert_eq!(r.documents().unwrap(), 1);
    assert!(r.first("\"old\"", 9).unwrap().is_empty() && r.first("\"gone\"", 9).unwrap().is_empty());
    assert_eq!(r.first("\"new\"", 9).unwrap().len(), 1);
}

#[test]
fn copies_and_near_copies_stay_out_and_the_better_page_stays() {
    let path = folder("copies").join("i.db");
    let mut w = Writer::open(&path).unwrap();
    let text = lorem(400);
    assert_eq!(w.add(&page("https://a.org/1", "First", &text)).unwrap(), Added::New);
    let near = text.replacen("word7 ", "changed ", 1);
    assert_eq!(w.add(&page("https://b.org/1", "Copy", &near)).unwrap(), Added::CopyOf("https://a.org/1".into()));
    let better = Document { standing: 0.9, ..page("https://c.org/1", "Better copy", &near) };
    assert_eq!(w.add(&better).unwrap(), Added::InsteadOf("https://a.org/1".into()));
    assert_eq!(w.add(&page("https://d.org/1", "Other", &lorem(300).replace("word", "term"))).unwrap(), Added::New);
    let short = "only ten words are in this short text about otters here";
    assert_eq!(w.add(&page("https://e.org/1", "Short", short)).unwrap(), Added::New);
    assert_eq!(w.add(&page("https://e.org/2", "Short again", short)).unwrap(), Added::CopyOf("https://e.org/1".into()));
    // Two branches of a shop aren't copies.
    let shop = |url: &str| Document { kind: SearchKind::Maps, ..page(url, "Shop", short) };
    assert_eq!(w.add(&shop("https://e.org/3")).unwrap(), Added::New);
    assert_eq!(w.add(&shop("https://e.org/4")).unwrap(), Added::New);
    // Nor are two banks that one line describes alike; the same bank at two addresses is.
    let bank = |url: &str, name: &str| Document { official: true, ..page(url, name, "An Islamic bank in the middle of Kuwait City since long ago") };
    assert_eq!(w.add(&bank("https://one.org/", "One Bank")).unwrap(), Added::New);
    assert_eq!(w.add(&bank("https://two.org/", "Two Bank")).unwrap(), Added::New);
    assert_eq!(w.add(&bank("https://one.net/", "One Bank")).unwrap(), Added::CopyOf("https://one.org/".into()));
    w.finish(1.0).unwrap();
    // It still knows them when it goes on.
    let mut w = Writer::open(&path).unwrap();
    assert_eq!(w.add(&page("https://f.org/1", "Copy", &text)).unwrap(), Added::CopyOf("https://c.org/1".into()));
    assert!(matches!(w.add(&page("ftp://x", "T", "")).unwrap(), Added::Refused(_)));
    assert!(matches!(w.add(&page("https://x.org", " … ", "")).unwrap(), Added::Refused(_)));
}

#[test]
fn a_damaged_or_foreign_file_is_an_error_and_never_a_panic() {
    let dir = folder("damaged");
    let path = dir.join("i.db");
    let mut w = Writer::open(&path).unwrap();
    for n in 0..300 {
        w.add(&page(&format!("https://a.org/{n}"), &format!("Title number {n}"), &lorem(40 + n))).unwrap();
    }
    w.finish(1.0).unwrap();
    let good = std::fs::read(&path).unwrap();
    let mut random = 12345u64;
    let mut next = || {
        random = random.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (random >> 33) as usize
    };
    for round in 0..150 {
        let mut bad = good.clone();
        for _ in 0..1 + round * 2 {
            let at = next() % bad.len();
            bad[at] = next() as u8;
        }
        if round % 5 == 0 {
            bad.truncate(next() % good.len());
        }
        let file = dir.join("bad.db");
        std::fs::write(&file, &bad).unwrap();
        let Ok(r) = Reader::open(&file) else { continue };
        _ = r.holds();
        _ = r.hints("tit", 9);
        _ = r.words_from("w", |_| {});
        for id in r.fitting("\"word7\" OR \"titl\"", 50).unwrap_or_default().into_iter().chain(r.first("\"number\"", 50).unwrap_or_default()) {
            _ = r.entry(id);
            _ = r.text(id);
        }
    }
    std::fs::write(dir.join("text"), "not a database at all, just some text").unwrap();
    assert!(Reader::open(&dir.join("text")).is_err());
    assert!(Reader::open(&dir.join("missing")).is_err());
}

#[test]
fn titles_lose_the_name_of_their_site_only() {
    for (title, site, host, is) in [
        ("How to fly - Birds", "Birds", "b.org", "How to fly"),
        ("Otter | Wikipedia", "", "en.wikipedia.org", "Otter"),
        ("Salmiya - Kuwait", "Maps", "maps.org", "Salmiya - Kuwait"),
    ] {
        assert_eq!(write::bare_title(title, site, host), is);
    }
}

#[test]
fn texts_are_kept_small_and_read_the_same() {
    for text in ["", "short", "المزيد من الكلمات", &lorem(3000)] {
        let value = pack(text);
        assert_eq!(unpack((&value).into()), text);
    }
    assert!(matches!(pack(&lorem(3000)), Value::Blob(b) if b.len() < 15_000));
    let bomb = miniz_oxide::deflate::compress_to_vec(&vec![b'a'; 10_000_000], 8);
    for broken in [bomb.as_slice(), b"no such thing", b""] {
        assert_eq!(unpack(ValueRef::Blob(broken)), "");
    }
}

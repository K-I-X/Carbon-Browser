use super::*;
use std::sync::atomic::AtomicUsize;

type Seen = Arc<Mutex<Vec<(String, Vec<(String, String)>)>>>;

/// A client whose wire answers from `says`, and everything that went out.
fn client(says: impl Fn(&str) -> In + Send + Sync + 'static) -> (Client, Seen) {
    let seen = Seen::default();
    let wrote = seen.clone();
    let wire = move |out: &Out| {
        let headers = out.headers.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect();
        lock(&wrote).push((out.url.to_string(), headers));
        Ok(says(out.url.as_str()))
    };
    (Client::over(Box::new(wire)), seen)
}

fn answer(status: u16, headers: &[(&str, &str)], body: &'static [u8]) -> In {
    In { status, headers: headers.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect(), body: Box::new(body) }
}

fn get(client: &Client, source: &str, url: &str) -> Result<Vec<u8>, String> {
    let request = Request { wait: Duration::from_millis(60), ..Request::get(url) };
    client.fetch(&source.to_string(), &request, &AtomicBool::new(false))
}

#[test]
fn only_wikimedia_is_told_where_to_reach_us() {
    let contact = [("User-Agent".to_string(), AGENT_FOR_WIKIMEDIA.to_string())];
    for host in ["en.wikipedia.org", "ar.wikipedia.org", "wikipedia.org", "www.wikidata.org", "query.wikidata.org", "commons.wikimedia.org", "upload.wikimedia.org", "en.wiktionary.org", "dumps.wikimedia.org"] {
        assert_eq!(agent(host, &[]), AGENT_FOR_WIKIMEDIA, "{host}");
    }
    for host in [
        "evilwikipedia.org", "wikipedia.org.evil.example", "en.wikipedia.org.", "meta.wikimedia.org", "api.github.com", "github.com", "registry.npmjs.org", "hn.algolia.com", "api.open-meteo.com",
        "api.frankfurter.dev", "cdn.jsdelivr.net", "globalvoices.org", "crates.io", "world.openfoodfacts.org", "nominatim.openstreetmap.org", "",
    ] {
        assert_eq!(agent(host, &[]), AGENT, "{host}");
        assert_eq!(agent(host, &contact), AGENT, "{host}: also not when a source asks for it");
    }
    let own = [("user-agent".to_string(), "open-search-client/1.0 (sample@example.org)".to_string())];
    assert_eq!(agent("crates.io", &own), own[0].1);
    assert!(!AGENT.contains("http") && !AGENT.contains('@'));
    // On the wire, too, also when one leads to the other.
    let (client, seen) = client(|url| if url.contains("wikipedia") { answer(302, &[("location", "https://other.example/")], b"") } else { answer(200, &[], b"x") });
    get(&client, "wikipedia", "https://en.wikipedia.org/a").unwrap();
    let agents: Vec<String> = lock(&seen).iter().map(|s| s.1[0].1.clone()).collect();
    assert_eq!(agents, [AGENT_FOR_WIKIMEDIA, AGENT]);
}

#[test]
fn redirects_go_to_https_on_the_open_internet_only_and_take_no_key_along() {
    for (to, works) in [
        ("https://other.example/x", true),
        ("/y", true),
        ("http://other.example/", false),
        ("https://localhost/", false),
        ("https://127.0.0.1/", false),
        ("https://[::1]/", false),
        ("https://2130706433/", false),
        ("https://printer.local/", false),
        ("https://intranet/", false),
        ("https://a.example:8443/", false),
        ("https://a@b.example/", false),
        ("file:///etc/passwd", false),
        ("//", false),
    ] {
        let to_ = to.to_string();
        let (client, seen) = client(move |url| if url == "https://a.example/" { answer(301, &[("location", &to_)], b"") } else { answer(200, &[], b"there") });
        let request = Request { headers: vec![("X-Api-Key".into(), "k".into())], ..Request::get("https://a.example/") };
        let got = client.fetch(&"s".to_string(), &request, &AtomicBool::new(false));
        assert_eq!(got.is_ok(), works, "{to}: {got:?}");
        if to.starts_with("https://other") {
            assert!(!lock(&seen)[1].1.iter().any(|h| h.1 == "k"), "the key went along");
        }
    }
    let (round, seen) = client(|_| answer(302, &[("location", "https://a.example/")], b""));
    assert!(get(&round, "s", "https://a.example/").is_err());
    assert_eq!(lock(&seen).len(), HOPS + 1);
    for url in ["http://a.example/", "https://10.0.0.1/", "https://localhost/", "", "https://", "javascript:1"] {
        assert!(get(&round, "s", url).is_err(), "{url}");
    }
    assert_eq!(lock(&seen).len(), HOPS + 1, "nothing was sent for those");
}

#[test]
fn names_that_lead_inside_are_refused() {
    for inside in [
        "127.0.0.1", "10.1.2.3", "172.16.0.1", "172.31.9.9", "192.168.1.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "255.255.255.255", "224.0.0.1", "192.0.2.1", "198.18.0.1", "::1", "::",
        "fe80::1", "fc00::1", "fd12::1", "ff02::1", "::ffff:10.0.0.1", "64:ff9b::7f00:1", "2002:7f00:1::", "2001:db8::1", "::7f00:1",
    ] {
        assert!(!public(inside.parse().unwrap()), "{inside}");
    }
    for outside in ["1.1.1.1", "172.15.0.1", "172.32.0.1", "192.169.0.1", "100.128.0.1", "2606:4700::1", "::ffff:8.8.8.8", "2a00:1450::1"] {
        assert!(public(outside.parse().unwrap()), "{outside}");
    }
    let config = Agent::config_builder().build();
    let timeout = NextTimeout { after: Duration::from_secs(5).into(), reason: ureq::Timeout::Global, ..Default::default() };
    assert!(OnlyPublic(DefaultResolver::default()).resolve(&"https://localhost/".parse().unwrap(), &config, timeout).is_err());
}

#[test]
fn fast_typing_never_goes_over_the_limit() {
    let start = Instant::now();
    let at = |ms: u64| start + Duration::from_millis(ms);
    let mut record = Record::default();
    let mut sent = vec![];
    // Ten questions a second for five minutes.
    for n in 0..3000u64 {
        if record.turn(&[(7, 60)], at(n * 100)) == Turn::Go {
            record.sent.push_back(at(n * 100));
            sent.push(n * 100);
        }
    }
    assert!(sent.windows(8).all(|w| w[7] - w[0] >= 60_000) && sent.len() == 35, "{sent:?}");
    // With two limits the one that lasts longer counts.
    let mut two = Record { sent: (0..3).map(|n| at(n * 2000)).collect(), ..Default::default() };
    assert_eq!(two.turn(&[(1, 1), (3, 86400)], at(10_000)), Turn::Wait(Duration::from_secs(86_390)));
    assert_eq!(two.turn(&[(1, 1), (4, 86400)], at(10_000)), Turn::Go);

    let (client, seen) = client(|_| answer(200, &[], b"x"));
    let asked = (0..40).filter(|n| get(&client, "github", &format!("https://api.github.com/{n}")).is_ok()).count();
    assert_eq!((asked, lock(&seen).len()), (7, 7));
    let refused = get(&client, "github", "https://api.github.com/x").unwrap_err();
    assert!(refused.contains("again in"), "{refused}");
    // Another source isn't held up by it.
    assert!(get(&client, "npm", "https://registry.npmjs.org/x").is_ok());
}

#[test]
fn one_at_a_time_for_a_source_and_three_for_wikimedia() {
    let (now, most) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let (n, m) = (now.clone(), most.clone());
    let wire = move |_: &Out| {
        m.fetch_max(n.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
        thread::sleep(Duration::from_millis(40));
        n.fetch_sub(1, Ordering::SeqCst);
        Ok(answer(200, &[], b"x"))
    };
    let client = Client::over(Box::new(wire));
    let all_at_once = |sources: &[&str]| {
        most.store(0, Ordering::SeqCst);
        thread::scope(|scope| {
            for n in 0..8 {
                let (client, source) = (&client, sources[n % sources.len()]);
                scope.spawn(move || {
                    let request = Request { wait: Duration::from_secs(5), ..Request::get(format!("https://a.example/{source}{n}")) };
                    client.fetch(&source.to_string(), &request, &AtomicBool::new(false)).unwrap();
                });
            }
        });
        most.load(Ordering::SeqCst)
    };
    assert_eq!(all_at_once(&["hackernews"]), 1);
    assert_eq!(all_at_once(&["wikipedia", "wikidata", "commons", "wiktionary"]), 3);
}

#[test]
fn who_wants_quiet_gets_it() {
    let soon = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() + 120;
    let reset: &'static str = soon.to_string().leak();
    let in_an_hour: &'static str = {
        let then = jiff::Timestamp::now() + Duration::from_secs(3600);
        jiff::fmt::rfc2822::to_string(&then.to_zoned_datetime(jiff::tz::TimeZone::UTC)).unwrap().leak()
    };
    for (status, headers, from, to) in [
        (429, vec![], 4, 5),
        (503, vec![("retry-after", "30")], 29, 30),
        (200, vec![("retry-after", "7")], 6, 7),
        (429, vec![("retry-after", "0")], 4, 5),
        (429, vec![("retry-after", "-9999999999999999")], 4, 5),
        (429, vec![("retry-after", "soon")], 4, 5),
        (429, vec![("retry-after", "99999999999")], 86_390, 86_400),
        (429, vec![("retry-after", in_an_hour)], 3590, 3600),
        (403, vec![("x-ratelimit-remaining", "0"), ("x-ratelimit-reset", reset)], 115, 120),
    ] {
        let said = headers.clone();
        let (client, seen) = client(move |_| answer(status, &said, b"x"));
        assert!(get(&client, "s", "https://a.example/").is_err());
        let refused = get(&client, "s", "https://a.example/2").unwrap_err();
        assert!(refused.contains("left alone"), "{refused}");
        assert_eq!(lock(&seen).len(), 1, "it was asked again");
        let left = lock(&client.records)["s"].quiet.unwrap() - Instant::now();
        assert!((from..=to).contains(&left.as_secs()), "{status} {headers:?}: {left:?}");
    }
    // Every time it refuses again the wait doubles.
    let (now, mut record) = (Instant::now(), Record::default());
    let waits: Vec<u64> = (0..9).map(|_| (record.leave_alone(None, now), (record.quiet.unwrap() - now).as_secs()).1).collect();
    assert_eq!(waits, [5, 10, 20, 40, 80, 160, 320, 640, 640]);
    let (stack, _) = client(|_| answer(200, &[], br#"{"items":[],"backoff":12}"#));
    assert!(get(&stack, "stackexchange", "https://a.example/").is_ok());
    assert!(get(&stack, "stackexchange", "https://a.example/2").unwrap_err().contains("left alone"));
}

#[test]
fn answers_are_kept_as_long_as_they_say_and_never_when_a_key_was_used() {
    for (says, source, kept) in [
        (Some("public, max-age=300"), "s", true),
        (Some("no-store, max-age=300"), "s", false),
        (None, "s", false),
        (None, "globalvoices", true),
        (Some("no-store"), "globalvoices", false),
        (Some("max-age=x"), "s", false),
    ] {
        let (client, seen) = client(move |_| answer(200, &says.map(|s| ("cache-control", s)).into_iter().collect::<Vec<_>>(), b"x"));
        get(&client, source, "https://a.example/").unwrap();
        _ = get(&client, source, "https://a.example/");
        // The second time it is either not asked at all, or has to be.
        assert_eq!(lock(&client.kept).all.len(), usize::from(kept), "{says:?} {source}");
        assert_eq!(lock(&seen).len(), if kept || source == "globalvoices" { 1 } else { 2 });
    }
    assert_eq!(keep(Some("max-age=99999999"), 0), LONGEST_KEPT);
    let (client, _) = client(|_| answer(200, &[("cache-control", "max-age=300")], b"x"));
    let request = Request { headers: vec![("X-Subscription-Token".into(), "k".into())], ..Request::get("https://a.example/") };
    client.fetch(&"brave".to_string(), &request, &AtomicBool::new(false)).unwrap();
    assert!(lock(&client.kept).all.is_empty());

    let now = Instant::now();
    let mut kept = Kept::default();
    for n in 0..40 {
        kept.put(n.to_string(), Arc::new(vec![0; 1024 * 1024]), now + Duration::from_secs(100 + n), now);
    }
    assert!(kept.size <= MOST_KEPT && kept.all.len() == 16 && kept.get("39", now).is_some() && kept.get("0", now).is_none());
    assert!(kept.get("39", now + Duration::from_secs(200)).is_none());
}

#[test]
fn an_answer_has_a_limit_in_size_and_time_and_can_be_stopped() {
    struct Endless;
    impl Read for Endless {
        fn read(&mut self, part: &mut [u8]) -> std::io::Result<usize> {
            thread::sleep(Duration::from_millis(1));
            part.fill(b'a');
            Ok(part.len().min(1000))
        }
    }
    let endless = Client::over(Box::new(|_| Ok(In { status: 200, headers: vec![], body: Box::new(Endless) })));
    let ask = |most, wait| endless.fetch(&"s".to_string(), &Request { most, wait: Duration::from_millis(wait), ..Request::get("https://a.example/") }, &AtomicBool::new(false)).unwrap_err();
    assert!(ask(5000, 2000).contains("too large"));
    assert!(ask(0, 80).contains("too long"));
    let stop = AtomicBool::new(false);
    thread::scope(|scope| {
        let asked = scope.spawn(|| (Instant::now(), endless.fetch(&"s".to_string(), &Request::get("https://a.example/"), &stop)));
        thread::sleep(Duration::from_millis(50));
        stop.store(true, Ordering::Relaxed);
        let (start, said) = asked.join().unwrap();
        assert!(said.is_err() && start.elapsed() < Duration::from_secs(1));
    });
    for status in [400, 401, 404, 500, 204] {
        let (client, _) = client(move |_| answer(status, &[], b""));
        assert_eq!(get(&client, "s", "https://a.example/").is_ok(), status == 204);
    }
}

/// Needs the network: `cargo test -p vanta-search --features net -- --ignored really`
#[test]
#[ignore = "asks a real server"]
fn really_asks_over_the_network() {
    let client = Client::new();
    let request = Request { wait: Duration::from_secs(10), ..Request::get("https://registry.npmjs.org/-/ping") };
    client.fetch(&"npm".to_string(), &request, &AtomicBool::new(false)).unwrap();
}

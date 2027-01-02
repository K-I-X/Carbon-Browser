use super::*;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    thread,
    time::Duration,
};

/// The results page over an index of this repository's own documents.
fn page(name: &str) -> u16 {
    let dir = env::temp_dir().join(format!("vanta-serve-{}-{name}", std::process::id()));
    _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("assets")).unwrap();
    fs::write(dir.join("search.html"), "<body><script type=\"application/json\" id=\"boot\">null</script></body>").unwrap();
    fs::write(dir.join("assets/a-1.js"), "1").unwrap();
    fs::write(dir.join("secret"), "no").unwrap();
    fs::write(dir.join("vanta-map.pmtiles"), b"0123456789").unwrap();
    let index = dir.join("i.db");
    index_texts(Path::new("../../docs"), &index).unwrap();
    let engine = Arc::new(Engine::new(Some(&index), vec![], Arc::new(sources::Nobody)));
    let on = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = on.local_addr().unwrap().port();
    thread::spawn(move || serve_page(on, engine, dir, index));
    port
}

fn send(port: u16, text: &str) -> (u16, String, String) {
    let mut line = TcpStream::connect(("127.0.0.1", port)).unwrap();
    line.write_all(text.as_bytes()).unwrap();
    let mut all = vec![];
    line.read_to_end(&mut all).unwrap();
    let all = String::from_utf8_lossy(&all).into_owned();
    let (head, body) = all.split_once("\r\n\r\n").unwrap();
    (head.split(' ').nth(1).unwrap().parse().unwrap(), head.into(), body.into())
}

fn get(port: u16, path: &str, more: &str) -> (u16, String, String) {
    send(port, &format!("GET {path} HTTP/1.1\r\nHost: localhost:{port}\r\n{more}\r\n"))
}

fn call(port: u16, args: Value) -> Value {
    let body = json!({"area": "search", "args": args}).to_string();
    let (status, _, said) =
        send(port, &format!("POST /call?view=12345678 HTTP/1.1\r\nHost: localhost:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len()));
    assert_eq!(status, 200);
    serde_json::from_str(&said).unwrap()
}

#[test]
fn the_first_results_are_in_the_page_and_the_rest_is_asked_for() {
    let port = page("first");
    let (status, head, body) = get(port, "/?q=where+may+results+come+from", "");
    assert_eq!(status, 200);
    for header in ["Content-Security-Policy: default-src 'none'; script-src 'self'", "Referrer-Policy: no-referrer", "X-Content-Type-Options: nosniff"] {
        assert!(head.contains(header), "{head}");
    }
    let boot: Value = serde_json::from_str(body.split_once("\"boot\">").unwrap().1.split_once("</script>").unwrap().0).unwrap();
    let first = boot["results"]["items"][0]["url"].as_str().unwrap();
    assert!(first.ends_with("/SEARCH-SOURCES.md"), "{first}");
    assert!(boot["sources"][0]["holds"].as_str().unwrap().contains("pages from 1 sites") && !boot["engines"].as_array().unwrap().is_empty());

    let run = json!({"cmd": "run", "search": {"text": "gaming mode"}});
    let found = call(port, run)["ok"].clone();
    assert!(found["done"] == true && !found["items"].as_array().unwrap().is_empty());
    let url = &found["items"][0]["url"];
    assert!(!call(port, json!({"cmd": "why", "url": url}))["ok"].as_array().unwrap().is_empty());
    // The same words without a question: no results, and no error.
    assert!(get(port, "/", "").2.contains("\"results\":null"));
    let (status, head, _) = get(port, "/?q=%21w+sea+otters", "");
    assert!(status == 302 && head.contains("Location: https://wikipedia.org/w/index.php?search=sea%20otters"), "{head}");
    assert!(get(port, "/?q=%21i+sea+otters", "").1.contains("Location: ?q=sea%20otters&kind=images"));
}

#[test]
fn only_this_page_is_answered() {
    let port = page("who");
    for (path, more, status) in [
        ("/?q=x", "", 200),
        ("/?q=x", "Sec-Fetch-Site: none\r\n", 200),
        ("/?q=x", "Sec-Fetch-Site: cross-site\r\n", 403),
        ("/?q=x", "Origin: https://evil.example\r\n", 403),
        ("/assets/a-1.js", "", 200),
        ("/assets/../secret", "", 404),
        ("/assets/%2e%2e/secret", "", 404),
        ("/assets/..%2fsecret", "", 404),
        ("/secret", "", 404),
        ("/../vanta-map.pmtiles", "Range: bytes=0-1\r\n", 404),
        ("/vanta-map.pmtiles", "", 416),
        ("/vanta-map.pmtiles", "Range: bytes=20-30\r\n", 416),
        ("/events", "", 400),
    ] {
        assert_eq!(get(port, path, more).0, status, "{path} {more}");
    }
    assert_eq!(get(port, "/vanta-map.pmtiles", "Range: bytes=2-4\r\n").2, "234");
    assert_eq!(get(port, "/vanta-map.pmtiles", "Range: bytes=8-99\r\n").2, "89");
    // A name somebody else gave this computer's address.
    assert_eq!(send(port, "GET / HTTP/1.1\r\nHost: evil.example\r\n\r\n").0, 403);
    assert_eq!(send(port, "GET / HTTP/1.1\r\n\r\n").0, 403);
    // A form of another site can't be JSON.
    assert_eq!(send(port, &format!("POST /call?view=12345678 HTTP/1.1\r\nHost: localhost:{port}\r\nContent-Type: text/plain\r\nContent-Length: 2\r\n\r\n{{}}")).0, 400);
    assert_eq!(send(port, &format!("DELETE / HTTP/1.1\r\nHost: localhost:{port}\r\n\r\n")).0, 405);
}

#[test]
fn later_results_come_as_events() {
    struct Slow;
    impl vanta_search::source::Source for Slow {
        fn about(&self) -> vanta_core::api::search::Source {
            vanta_core::api::search::Source { id: "slow".into(), name: "Made-up sample".into(), kinds: vec![Default::default()], ..Default::default() }
        }
        fn ask(&self, _: &vanta_search::source::Ask, had: &[Vec<u8>]) -> Vec<vanta_search::source::Request> {
            if had.is_empty() { vec![vanta_search::source::Request::get("https://sample.example/")] } else { vec![] }
        }
        fn read(&self, _: &vanta_search::source::Ask, _: &[Vec<u8>]) -> Result<vanta_search::source::Reply, String> {
            thread::sleep(Duration::from_millis(300));
            let found = vanta_core::api::search::Found { url: "https://sample.example/late".into(), ..Default::default() };
            Ok(vanta_search::source::Reply { items: vec![found], ..Default::default() })
        }
    }
    struct Says;
    impl vanta_search::source::Fetch for Says {
        fn fetch(&self, _: &String, _: &vanta_search::source::Request, _: &std::sync::atomic::AtomicBool) -> Result<Vec<u8>, String> {
            Ok(vec![])
        }
    }
    let engine = Arc::new(Engine::new(None, vec![Arc::new(Slow)], Arc::new(Says)));
    let on = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = on.local_addr().unwrap().port();
    thread::spawn(move || serve_page(on, engine, PathBuf::new(), PathBuf::new()));

    let search = json!({"cmd": "run", "search": {"text": "x"}});
    // The page may begin to listen after the results are there.
    assert_eq!(call(port, search.clone())["ok"]["done"], false);
    thread::sleep(Duration::from_millis(500));
    let listen = || {
        let mut line = TcpStream::connect(("127.0.0.1", port)).unwrap();
        line.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        line.write_all(format!("GET /events?view=12345678 HTTP/1.1\r\nHost: localhost:{port}\r\n\r\n").as_bytes()).unwrap();
        BufReader::new(line).lines()
    };
    let next = |lines: &mut dyn Iterator<Item = std::io::Result<String>>| -> Value {
        let line = lines.map(Result::unwrap).find_map(|l| l.strip_prefix("data: ").map(String::from)).unwrap();
        serde_json::from_str(&line).unwrap()
    };
    let mut lines = listen();
    let event = next(&mut lines);
    assert_eq!((&event["ev"], &event["data"]["done"], &event["data"]["items"][0]["url"]), (&json!("search.results"), &json!(true), &json!("https://sample.example/late")));
    // It listens again on another line, and the old one ends.
    let mut again = listen();
    assert!(lines.map_while(Result::ok).all(|l| !l.starts_with("data")));
    assert_eq!(call(port, search)["ok"]["done"], false);
    assert_eq!(next(&mut again)["data"]["done"], true);
}

#[test]
fn what_the_person_decides_counts_at_once() {
    let port = page("mine");
    let found = |text: &str| call(port, json!({"cmd": "run", "search": {"text": text}}))["ok"]["items"].as_array().unwrap().len();
    assert!(found("search") > 0);
    assert_eq!(call(port, json!({"cmd": "weigh", "domain": "github.com", "weight": 1}))["ok"], 0);
    assert_eq!(call(port, json!({"cmd": "hide", "domain": "www.GitHub.com", "hide": true}))["ok"], 1);
    assert_eq!(call(port, json!({"cmd": "hidden"}))["ok"], json!(["github.com"]));
    assert_eq!(found("search"), 0);
    call(port, json!({"cmd": "hide", "domain": "github.com", "hide": false}));
    assert!(found("search") > 0);

    let lens = call(port, json!({"cmd": "saveLens", "id": null, "text": "! name: None\n$discard\nnothing-has-this$boost=2"}))["ok"].clone();
    assert!(lens["own"] == true && lens["rules"] == 2);
    let with = json!({"cmd": "run", "search": {"text": "search", "lens": lens["id"]}});
    assert!(call(port, with)["ok"]["items"].as_array().unwrap().is_empty());
    assert!(call(port, json!({"cmd": "saveLens", "id": null, "text": "no name"}))["err"].as_str().unwrap().starts_with("Line"));
    let all = call(port, json!({"cmd": "lenses"}))["ok"].as_array().unwrap().len();
    call(port, json!({"cmd": "removeLens", "id": lens["id"]}));
    assert_eq!(call(port, json!({"cmd": "lenses"}))["ok"].as_array().unwrap().len(), all - 1);

    let shortcut = |url: &str| json!({"cmd": "saveShortcut", "was": null, "shortcut": {"name": "!sample", "title": "Sample", "url": url}});
    assert!(call(port, shortcut("http://a.example/?q=%s"))["err"].is_string() && call(port, shortcut("https://a.example/"))["err"].is_string());
    assert_eq!(call(port, shortcut("https://a.example/?q=%s")), json!({"ok": null}));
    assert!(get(port, "/?q=x+%21sample", "").1.contains("Location: https://a.example/?q=x"));
    assert_eq!(call(port, json!({"cmd": "shortcuts", "text": "sample"}))["ok"][0]["own"], true);
    let offered = call(port, json!({"cmd": "suggest", "text": "!sample x", "kind": "web"}));
    assert_eq!((&offered["ok"]["items"][0]["kind"], &offered["ok"]["items"][0]["url"]), (&json!("go"), &json!("https://a.example/?q=x")));
    assert_eq!(call(port, json!({"cmd": "suggest", "text": "12*3", "kind": "web"}))["ok"]["items"][1]["url"], "36");
    for wrong in [json!({"cmd": "fly"}), json!(null), json!({"cmd": "show", "tab": "1"}), json!({"cmd": "set", "key": "x", "value": 1})] {
        assert!(call(port, wrong)["err"].is_string());
    }
}

#[test]
fn arguments() {
    let read = |text: &str| Args::read(text.split_whitespace().map(String::from));
    let args = read("--page --port 99 --index a.db").unwrap();
    assert_eq!((args.get("page"), args.get("port"), args.get("index"), args.get("ui")), (Some(""), Some("99"), Some("a.db"), None));
    assert!(read("--port").is_err() && read("--fly").is_err() && read("x").is_err());
}

use crate::{lists::*, page::*, rules::*, *};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::{Arc, LazyLock},
    time::{Duration, Instant},
};

fn of(text: &str) -> Rules {
    Rules::build([(&LISTS[2], text)], "", text.len().to_string())
}

fn ask<'a>(url: &'a str, page: &'a str, kind: Kind) -> Ask<'a> {
    Ask { url, page, frame: None, kind, method: "GET" }
}

/// The set inside the program.
static REAL: LazyLock<Rules> = LazyLock::new(|| {
    let first = first();
    Rules::build(LISTS.iter().filter_map(|l| Some((l, first.get(l.id)?.as_str()))), "", "real".into())
});

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("vanta-block-{name}-{}", std::process::id()));
    _ = fs::remove_dir_all(&folder);
    folder
}

const A: &str = "https://news.example/story";

#[test]
fn every_form_of_rule_does_what_it_says() {
    use Kind::*;
    for (rules, url, page, kind, blocked) in [
        ("||ads.example^", "https://x.ads.example/a", A, Script, true),
        ("||ads.example^", "https://bads.example/a", A, Script, false),
        ("|https://a.example/x", "https://a.example/xy", A, Image, true),
        ("/banner.gif|", "https://a.example/banner.gif?1", A, Image, false),
        ("/ad*tag^", "https://a.example/ad-big-tag/", A, Image, true),
        ("/^https:\\/\\/a\\.example\\/[a-z]{3}\\b/", "https://a.example/abc", A, Image, true),
        ("||a.example^$script", "https://a.example/x", A, Image, false),
        ("||a.example^$~script", "https://a.example/x", A, Image, true),
        ("||a.example^$xhr,font", "https://a.example/x", A, Fetch, true),
        ("||a.example^$websocket", "wss://a.example/x", A, Socket, true),
        ("||a.example^$ping", "https://a.example/x", A, Ping, true),
        ("||a.example^$frame", "https://a.example/x", A, Frame, true),
        ("||a.example^$popup", "https://a.example/x", A, Popup, true),
        ("||a.example^$popup", "https://a.example/x", A, Script, false),
        ("||a.example^", "https://a.example/x", A, Popup, false),
        ("||a.example^$3p", "https://a.example/x", "https://www.a.example/", Script, false),
        ("||a.example^$3p", "https://a.example/x", A, Script, true),
        ("||a.example^$1p", "https://a.example/x", "https://www.a.example/", Script, true),
        // The name of a country's registry isn't a site.
        ("||a.co.uk^$3p", "https://a.co.uk/x", "https://b.co.uk/", Script, true),
        ("/x$domain=news.example|~b.example", "https://a.example/x", A, Script, true),
        ("/x$domain=~news.example", "https://a.example/x", A, Script, false),
        ("/x$from=news.*", "https://a.example/x", A, Script, true),
        ("/x$to=a.example", "https://b.example/x", A, Script, false),
        ("/x$method=post", "https://a.example/x", A, Fetch, false),
        ("/AdX$match-case", "https://a.example/adx", A, Script, false),
        ("||a.example^\n@@||a.example/ok$script", "https://a.example/ok.js", A, Script, false),
        ("||a.example^$important\n@@||a.example^", "https://a.example/ok.js", A, Script, true),
        ("||a.example^\n||a.example^$badfilter", "https://a.example/x", A, Script, false),
        // A link somebody clicks is their choice, unless a list means the page itself.
        ("||a.example^", "https://a.example/", "", Page, false),
        ("||a.example^$doc", "https://a.example/", "", Page, true),
        ("*$script,denyallow=b.example|c.example,domain=news.example", "https://a.example/x", A, Script, true),
        ("*$script,denyallow=b.example|c.example,domain=news.example", "https://x.c.example/x", A, Script, false),
        ("/x$domain=news.*\n@@||a.example^$domain=news.example", "https://a.example/x", A, Script, false),
        ("/x\n@@||a.example^$domain=news.*", "https://a.example/x", A, Script, false),
        ("/x$important\n@@||a.example^$domain=news.*", "https://a.example/x", A, Script, true),
        ("/x$domain=other.*", "https://a.example/x", A, Script, false),
        // Everywhere but there, with names whose ending is left open.
        ("/x$domain=~news.*", "https://a.example/x", A, Script, false),
        ("/x$domain=~news.*", "https://a.example/x", "https://other.example/", Script, true),
        ("/x$domain=news.*|~news.example", "https://a.example/x", A, Script, false),
        ("/x$domain=news.*|~news.example", "https://a.example/x", "https://www.news.example/", Script, false),
        ("/x$domain=news.*|~news.example", "https://a.example/x", "https://news.co.uk/", Script, true),
        ("/x$domain=live.news.*", "https://a.example/x", "https://live.news.co.uk/", Script, true),
        ("/x$domain=live.news.*", "https://a.example/x", A, Script, false),
        ("/x$domain=news.*", "https://a.example/x", "https://www.live.news.co.uk/", Script, true),
        // A page made of data that a site keeps in memory is a page of that site.
        ("/x$domain=news.example", "https://a.example/x", "blob:https://news.example/1", Script, true),
        ("||news.example^$3p", "https://news.example/x", "blob:https://news.example/1", Script, false),
        // One rule about what others load mustn't hide another about the page itself.
        ("||a.example^\n||a.example^$doc", "https://a.example/", "", Page, true),
        ("||a.example^\n||a.example^$all", "https://a.example/", "", Page, true),
        ("||a.example^$3p\n||a.example^\n||a.example/x$doc", "https://a.example/x", "", Page, true),
        ("||a.example^\n||a.example^$doc\n@@||a.example^$doc", "https://a.example/", "", Page, false),
        ("||a.example^$csp=script-src 'none'\n||a.example^$popup\n||a.example^$3p", "https://a.example/", "", Page, false),
        ("||a.example^$popup", "https://a.example/", A, Popup, true),
        ("||a.example^\n||a.example^$badfilter", "https://a.example/x", A, Image, false),
        // In an empty window a page opened.
        ("||a.example^$3p", "https://a.example/x", "about:blank", Script, true),
        ("||a.example^", "https://xn--mgbh0fb.example/", A, Script, false),
        ("||مثال.example^", "https://xn--mgbh0fb.example/x", A, Script, true),
    ] {
        let answer = of(rules).ask(Level::Standard, &ask(url, page, kind));
        assert_eq!(answer != Answer::Allow, blocked, "{rules:?} on {kind:?} {url}: {answer:?}");
    }
    let post = Ask { method: "POST", ..ask("https://a.example/x", A, Kind::Fetch) };
    assert_ne!(of("/x$method=post").ask(Level::Standard, &post), Answer::Allow);
    assert_eq!(of("||a.example^").ask(Level::Off, &post), Answer::Allow);
    for odd in ["", "a", "https://", "data:text/html,x", "blob:https://a.example/1", "vanta://search/", "https://[::1", "about:blank"] {
        assert_eq!(REAL.ask(Level::Strict, &ask(odd, A, Kind::Frame)), Answer::Allow, "{odd}");
        assert_eq!(REAL.ask(Level::Standard, &ask(odd, odd, Kind::Image)), Answer::Allow, "{odd}");
    }
}

#[test]
fn it_says_which_rule_and_answers_with_a_stand_in() {
    let rules = of("||a.example/track.js$script,redirect=noop.js\n||b.example^\n/b.gif$image,redirect-rule=1x1.gif\n||c.example^$redirect=no-such-file");
    let Answer::StandIn(why, stand_in) = rules.ask(Level::Standard, &ask("https://a.example/track.js", A, Kind::Script)) else { panic!() };
    assert_eq!((why.rule.as_str(), why.from), ("||a.example/track.js$script,redirect=noop.js", "uBlock filters"));
    assert_eq!(stand_in.mime, "application/javascript");
    assert!(String::from_utf8(stand_in.body).unwrap().contains("function"));
    // `redirect-rule` blocks nothing by itself.
    assert_eq!(rules.ask(Level::Standard, &ask("https://a.example/b.gif", A, Kind::Image)), Answer::Allow);
    let Answer::StandIn(why, stand_in) = rules.ask(Level::Standard, &ask("https://b.example/b.gif", A, Kind::Image)) else { panic!() };
    assert_eq!((why.rule.as_str(), stand_in.mime.as_str(), &stand_in.body[..3]), ("||b.example^", "image/gif", &b"GIF"[..]));
    assert!(matches!(rules.ask(Level::Standard, &ask("https://c.example/", A, Kind::Script)), Answer::Block(_)));
}

#[test]
fn a_frame_is_judged_by_its_own_address() {
    let rules = of("||ads.example^$domain=player.example\n||t.example^$3p");
    let asked = Ask { frame: Some("https://player.example/embed"), ..ask("https://ads.example/x", A, Kind::Script) };
    assert!(matches!(rules.ask(Level::Standard, &asked), Answer::Block(_)));
    assert_eq!(rules.ask(Level::Standard, &Ask { frame: None, ..asked }), Answer::Allow);
    // One without an address of its own belongs to the page.
    assert_eq!(rules.ask(Level::Standard, &Ask { frame: Some("about:srcdoc"), ..asked }), Answer::Allow);
    assert_ne!(rules.ask(Level::Standard, &Ask { frame: Some("blob:https://player.example/1"), ..asked }), Answer::Allow);
    let own = Ask { frame: Some("https://t.example/"), ..ask("https://t.example/x", A, Kind::Image) };
    assert_eq!(rules.ask(Level::Standard, &own), Answer::Allow);
}

#[test]
fn strict_stops_reports_to_others_and_reaching_into_the_home() {
    let rules = of("");
    for (url, page, kind, stopped) in [
        ("https://other.example/beat", A, Kind::Ping, true),
        ("https://other.example/csp", A, Kind::Report, true),
        ("https://log.news.example/beat", A, Kind::Ping, false),
        ("http://192.168.1.1/setup", A, Kind::Fetch, true),
        ("http://[::ffff:10.0.0.1]/", A, Kind::Image, true),
        ("http://localhost:8080/x", A, Kind::Script, true),
        ("http://printer.local/", A, Kind::Frame, true),
        ("http://localhost./x", A, Kind::Script, true),
        ("http://printer.local./", A, Kind::Fetch, true),
        ("http://printer/", A, Kind::Fetch, true),
        ("http://router.lan/", A, Kind::Fetch, true),
        ("http://nas.internal/", A, Kind::Socket, true),
        ("http://100.64.0.1/", A, Kind::Fetch, true),
        ("http://2130706433/", A, Kind::Fetch, true),
        ("http://192.168.1.1/", A, Kind::Page, false),
        ("http://192.168.1.1/x.js", "http://192.168.1.1/", Kind::Script, false),
        ("http://127.0.0.1:3000/api", "http://localhost:5173/", Kind::Fetch, false),
        ("https://8.8.8.8/", A, Kind::Fetch, false),
    ] {
        let asked = ask(url, page, kind);
        assert_eq!(rules.ask(Level::Strict, &asked) != Answer::Allow, stopped, "{kind:?} {url}");
        assert_eq!(rules.ask(Level::Standard, &asked), Answer::Allow, "{kind:?} {url}");
    }
}

/// What the page is told when it begins.
fn begin(rules: Rules, url: &str) -> Value {
    guard(rules).answer(url, url, serde_json::from_value(json!({ "vanta": "block", "start": true })).unwrap()).unwrap()
}
fn guard(rules: Rules) -> Guard {
    Guard::new(Arc::new(rules), Level::Standard, &[])
}
fn look(what: Value) -> Look {
    serde_json::from_value(what).unwrap()
}

#[test]
fn generichide_switches_off_the_general_rules_only() {
    let text = "##.ad\n##div[data-ad]\nvideo.example###own\n@@||video.example^$generichide";
    let on = begin(of(text), "https://video.example/");
    assert_eq!((on["general"].clone(), on["css"].as_str().unwrap()), (json!(false), "#own{display:none!important}"));
    let other = begin(of(text), A);
    assert_eq!((other["general"].clone(), other["css"].as_str().unwrap()), (json!(true), "div[data-ad]{display:none!important}"));
    let mut guard = guard(of(text));
    let asked = || look(json!({ "classes": ["ad", "box"], "ids": ["own"] }));
    assert_eq!(guard.answer("https://video.example/", "https://video.example/", asked()), None);
    assert_eq!(guard.answer(A, A, asked()).unwrap()["css"], ".ad{display:none!important}");
    // For a name whose ending is left open too.
    let open = || of("@@*$ghide,domain=video.*|live.tube.*|~video.example\n##.ad");
    for (site, off) in [("www.video.co.uk", true), ("live.tube.example", true), ("tube.example", false), ("myvideo.example", false)] {
        assert_eq!(open().page(&format!("https://{site}/")).generichide, off, "{site}");
    }
    // The real lists: this is where the older blocker hid nothing at all.
    for site in ["https://www.youtube.com/", "https://www.reddit.com/", "https://www.bing.com/"] {
        let page = begin(Rules::open(&REAL.kept(), "real").unwrap(), site);
        assert!(page["general"] == false && page["css"].as_str().unwrap().len() > 100, "{site} {page}");
    }
}

#[test]
fn two_pages_of_one_site_keep_their_own_exceptions() {
    let mut guard = guard(of("##.ad\n@@||search.example/pictures$ghide"));
    let (pictures, words) = ("https://search.example/pictures", "https://search.example/words");
    for page in [pictures, words] {
        guard.answer(page, page, look(json!({ "start": true }))).unwrap();
    }
    let asked = || look(json!({ "classes": ["ad"] }));
    assert_eq!(guard.answer(pictures, pictures, asked()), None);
    assert!(guard.answer(words, words, asked()).is_some());
}

#[test]
fn hiding_has_exceptions_styles_and_steps() {
    let text = "##.ad\n##.promo > a\n##div[wrong]\nshop.example,news.example##div[wrong]\n#@#div[wrong]\nnews.example#@#.ad\nnews.example##.top:style(height: 0 !important)\n\
        news.example##div:has-text(/^Sponsored/):upward(2)\nnews.example##.x:remove()\nshop.example##.y";
    let page = begin(of(text), A);
    assert_eq!(page["css"], ".top{height: 0 !important}");
    let mut steps = page["steps"].as_array().unwrap().clone();
    steps.sort_by_key(Value::to_string);
    let has_text = json!([{"type": "css-selector", "arg": "div"}, {"type": "has-text", "arg": "/^Sponsored/"}, {"type": "upward", "arg": "2"}]);
    assert_eq!(steps, [json!({"selector": [{"type": "css-selector", "arg": ".x"}], "action": {"type": "remove", "arg": null}}), json!({"selector": has_text})].map(|mut v| {
        if v["action"]["arg"].is_null() && let Some(a) = v["action"].as_object_mut() {
            a.remove("arg");
        }
        v.as_object_mut().unwrap().retain(|_, v| !v.is_null());
        v
    }));
    assert_eq!(guard(of(text)).answer(A, A, look(json!({ "classes": ["ad", "promo"] }))).unwrap()["css"], ".promo > a{display:none!important}");
}

#[test]
fn a_style_that_is_not_whole_takes_nothing_else_with_it() {
    for broken in ["content: \"x", "color: (red", "color: red} body{display: none", "width: calc(1px", "color: red)", "content: 'a\"", "background: url(https://x.example/)", "color: red /* x"] {
        let css = begin(of(&format!("news.example##.top:style({broken})\nnews.example##.ad")), A)["css"].as_str().unwrap().to_string();
        assert_eq!(css, ".ad{display:none!important}", "{broken}");
    }
    let fine = "width: calc(1px + (2px)) !important; content: \")}\"";
    assert_eq!(begin(of(&format!("news.example##.top:style({fine})")), A)["css"], format!(".top{{{fine}}}"));
}

#[test]
fn a_step_inside_has_goes_to_the_page_and_not_into_its_style() {
    let text = "feed.example##article:has(span:has-text(Ad))\nfeed.example##p:has(> b:has-text(Ad)):style(height: 0)\nfeed.example##p:has(> b)";
    let page = begin(of(text), "https://feed.example/");
    assert_eq!((page["css"].as_str().unwrap(), page["steps"].as_array().unwrap().len()), ("p:has(> b){display:none!important}", 2));
    // None of the real ones may end up where Chromium throws them away in silence.
    for site in ["linkedin.com", "target.com", "digg.com", "priceline.com", "www.youtube.com"] {
        let page = begin(Rules::open(&REAL.kept(), "real").unwrap(), &format!("https://{site}/"));
        assert!(!page["css"].as_str().unwrap().contains("has-text") && !page["steps"].as_array().unwrap().is_empty(), "{site}");
    }
}

#[test]
fn a_page_learns_which_of_its_pictures_and_frames_were_blocked() {
    let mut guard = guard(of("||ads.example^"));
    let asked = || look(json!({ "looks": [{ "number": 1, "kind": "image", "url": "https://ads.example/1" }, { "number": 2, "kind": "frame", "url": "https://ok.example/" }] }));
    assert_eq!(guard.answer(A, A, asked()).unwrap()["gone"], json!([1]));
    guard.switch_off(&["news.example".into()]);
    assert_eq!(guard.answer(A, A, asked()), None);
    // Anything at all may come from a page.
    for odd in [json!({}), json!({ "classes": vec!["a"; 100_000], "ids": ["x".repeat(1 << 20)] })] {
        guard.switch_off(&[]);
        assert_eq!(guard.answer(A, A, look(odd)), None);
    }
    assert!(serde_json::from_value::<Look>(json!({ "looks": [{ "number": -1 }] })).is_err());
    // Two hundred addresses of 2 MB would hold the window for seconds.
    let long = format!("https://ads.example/{}", "x".repeat(8001));
    assert_eq!(guard.answer(A, A, look(json!({ "looks": [{ "number": 1, "kind": "image", "url": long }] }))), None);
    assert_eq!(guard.answer("about:blank", "about:blank", look(json!({ "start": true }))), None);
}

#[test]
fn scripts_go_in_before_the_page_and_only_where_they_belong() {
    let rules = "a.example##+js(set, x, true)\nb.example##+js(trusted-set, y, 1)\nwww.youtube.com##+js(set, z, 1)\na.example##+js(no-such-script)";
    let mut guard = guard(of(rules));
    let mut scripts = Scripts::default();
    let names = |steps: Vec<Step>| steps.into_iter().map(|s| match s { Step::Put { site, .. } => format!("+{site}"), Step::Take { site } => format!("-{site}") }).collect::<Vec<_>>();
    assert_eq!(names(scripts.before(&guard, "", None)), ["+www.youtube.com"]);
    let steps = scripts.before(&guard, "https://a.example/1", None);
    let [Step::Put { site, script }] = &steps[..] else { panic!("{steps:?}") };
    assert!(site == "a.example" && script.contains("(\"x\", \"true\")") && !script.contains("\"z\""));
    assert_eq!(names(scripts.before(&guard, "https://a.example/2", None)), [""; 0], "it has that already");
    assert_eq!(names(scripts.before(&guard, "https://a.example/2", Some("https://b.example/"))), ["+b.example"]);
    assert_eq!(names(scripts.before(&guard, "https://a.example/2", Some("about:blank"))), [""; 0]);
    guard.switch_off(&["a.example".into()]);
    let mut gone = names(scripts.before(&guard, "https://a.example/2", None));
    gone.sort();
    assert_eq!(gone, ["-a.example", "-b.example", "-www.youtube.com"]);
    assert_eq!(names(scripts.before(&guard, "https://c.example/", None)), ["+www.youtube.com"]);
    guard.renew(Arc::new(of(&format!("{rules}\n! newer"))));
    assert_eq!(names(scripts.before(&guard, "https://c.example/", None)), ["-www.youtube.com", "+www.youtube.com"]);
    // Only uBlock Origin's own lists may use its strong scripts.
    let easylist = Rules::build([(&LISTS[0], rules)], rules, String::new());
    assert!(!easylist.page("https://b.example/").injected_script.contains("\"y\""));
    assert!(easylist.page("https://a.example/").injected_script.contains("\"x\""));
    // A page full of frames doesn't leave every script behind.
    let many: String = (0..100).map(|n| format!("s{n}.example##+js(set, x, 1)\n")).collect();
    let (guard, mut scripts, mut here) = (self::guard(of(&many)), Scripts::default(), 0);
    for n in 0..100 {
        for step in scripts.before(&guard, A, Some(&format!("https://s{n}.example/"))) {
            here += if matches!(step, Step::Put { .. }) { 1 } else { -1 };
        }
    }
    assert!((20..=30).contains(&here), "{here}");
}

#[test]
fn it_counts_only_what_was_stopped_and_forgets_with_the_window() {
    let mut guard = Guard::new(Arc::new(Rules::build([(&LISTS[0], "||ads.example^"), (&LISTS[1], "||spy.example^")], "", String::new())), Level::Standard, &[]);
    for (url, times) in [("https://ads.example/1", 2), ("https://spy.example/1", 1)] {
        let Answer::Block(why) = guard.ask(&ask(url, A, Kind::Script)) else { panic!() };
        // Asking alone counts nothing.
        for _ in 0..times {
            guard.stopped("7", url, &why);
        }
    }
    let count = guard.count("7");
    assert_eq!(serde_json::to_value(&count).unwrap(), json!({ "ads": 2, "trackers": 1, "other": 0, "hosts": { "ads.example": 2, "spy.example": 1 } }));
    assert_eq!((guard.count("8"), guard.total()), (Count::default(), Total { ads: 2, trackers: 1, other: 0 }));
    guard.forget("7");
    assert_eq!((guard.count("7"), guard.total()), (Count::default(), Total { ads: 2, trackers: 1, other: 0 }));
}

#[test]
fn a_site_is_switched_off_with_all_its_parts_and_nothing_else() {
    let mut guard = Guard::new(Arc::new(of("||ads.example^\n##.ad")), Level::Standard, &["https://www.News.example/x".into(), " www.b.example".into()]);
    for (page, off) in [(A, true), ("https://m.news.example/", true), ("https://mynews.example/", false), ("https://b.example/", true), ("https://c.example/", false), ("about:blank", false)] {
        assert_eq!(guard.is_off(page), off, "{page}");
        assert_eq!(guard.ask(&ask("https://ads.example/", page, Kind::Script)) == Answer::Allow, off, "{page}");
    }
    for (off, page, is) in [
        // As a person may write it.
        ("www.com", "https://shop.com/", false),
        ("www.co.uk", "https://shop.co.uk/", false),
        ("www.com", "https://www.com/", true),
        ("مثال.example", "https://xn--mgbh0fb.example/", true),
        ("localhost:3000", "http://localhost:3000/", true),
        ("News.example/path", A, true),
        ("news.example", "https://news.example./", true),
        ("news.example", "blob:https://news.example/1", true),
        ("", A, false),
        ("https://", A, false),
    ] {
        guard.switch_off(&[off.into()]);
        assert_eq!(guard.is_off(page), is, "{off:?} on {page}");
    }
    guard.level = Level::Off;
    assert!(guard.is_off("https://c.example/") && guard.is_off(""));
}

#[test]
fn the_persons_own_rules_are_told_what_is_wrong_line_by_line() {
    let own = "! mine\n||a.example^\n\nnews.example##.box\n||b.example^$nonsense\nnews.example##div:has(\nnews.example##+js(nothing)\nnews.example##+js(trusted-set-cookie, a, b)\n##+js(set, a, 1)\nnews.example##+js(set, a, 1)";
    let wrong: Vec<(usize, String)> = check(own).into_iter().map(|w| (w.line, w.why)).collect();
    assert_eq!(wrong, [
        (5, "unrecognised option".to_string()),
        (6, "invalid css selector".into()),
        (7, "there is no script called “nothing”".into()),
        (8, "only uBlock Origin's own lists may use “trusted-set-cookie”".into()),
        (9, "generic script inject".into()),
    ]);
    assert_eq!(check(&"a".repeat(LONGEST + 1))[0].line, 1);
    let rules = Rules::build([], own, String::new());
    let Answer::Block(why) = rules.ask(Level::Standard, &ask("https://a.example/", A, Kind::Image)) else { panic!() };
    assert_eq!((why.rule.as_str(), why.from), ("||a.example^", OWN));
}
const LONGEST: usize = 2000;

#[test]
fn what_check_finds_nothing_wrong_with_works() {
    let own = "/x$domain=news.*\n*$script,denyallow=b.example,domain=shop.example\n#@#.ad\n||c.example^$reason=mine\n||d.example^$removeparam=x\n||d.example^$csp=script-src\nnews.example##.y:others()";
    let wrong = check(own);
    assert_eq!(wrong.iter().map(|w| w.line).collect::<Vec<_>>(), [5, 6, 7], "{wrong:?}");
    let rules = Rules::build([(&LISTS[0], "##.ad")], own, String::new());
    for (url, page) in [("https://a.example/x", A), ("https://a.example/y", "https://shop.example/"), ("https://c.example/", A)] {
        assert_ne!(rules.ask(Level::Standard, &ask(url, page, Kind::Script)), Answer::Allow, "{url}");
    }
    assert_eq!(guard(rules).answer(A, A, look(json!({ "classes": ["ad"] }))), None);
}

/// When `res/make.mjs` has made a new first set, look at what changed here before writing the new numbers down.
#[test]
fn the_real_lists_are_read_and_it_is_known_what_is_not() {
    let (mut whys, mut counts) = (BTreeMap::new(), vec![]);
    let first = first();
    for list in LISTS.iter().filter(|l| first.contains_key(l.id)) {
        let text = meant_for_us(&first[list.id]);
        let (mut good, mut bad) = (0, 0);
        for line in rules(&text) {
            match adblock::lists::parse_filter(line, false, Default::default()) {
                Ok(_) => good += 1,
                Err(why) => {
                    bad += 1;
                    *whys.entry(why.to_string().replace(" filter error", "")).or_insert(0) += 1;
                }
            }
        }
        counts.push((list.id, good, bad));
        assert!(good * 100 > (good + bad) * 80, "{}: {good} good, {bad} bad", list.id);
    }
    println!("{counts:?}\n{whys:#?}");
    assert_eq!(counts.iter().fold((0, 0), |(g, b), c| (g + c.1, b + c.2)), (177_836, 859));
    // No rule by the address of a computer, by a header or for rewriting an answer; no page changed on its way.
    assert_eq!((whys["network: unrecognised option"], whys["cosmetic: html filtering is unsupported"], whys["cosmetic: generic unhide"]), (509, 168, 56));
}

/// Read, and then nothing happens: said in docs/BLOCKING.md, so that the number of rules isn't taken for more than it is.
#[test]
fn it_is_known_which_rules_are_read_and_do_nothing() {
    let first = first();
    let texts: Vec<String> = first.values().map(|text| meant_for_us(text)).collect();
    let lines = texts.iter().flat_map(|text| rules(text)).filter(|l| usable(l));
    let (mut cant, mut names) = (0, 0);
    for line in lines {
        if CANT.iter().any(|c| line.contains(c)) {
            cant += 1;
        // A site given as a pattern, or a goal with an open ending.
        } else if !line.contains('#') && (line.contains("domain=/") || line.split(['$', ',']).any(|o| o.starts_with("to=") && o.contains(".*"))) || (line.starts_with('/') && line.contains("/##")) {
            names += 1;
        }
    }
    assert_eq!((cant, names), (399, 12));
}

/// Pages people must be able to use, with what they really ask for.
#[test]
fn sign_in_payment_captcha_videos_and_maps_are_left_alone() {
    use Kind::*;
    let shop = "https://shop.example/checkout";
    for (url, page, kind) in [
        ("https://accounts.google.com/gsi/client", A, Script),
        ("https://accounts.google.com/o/oauth2/v2/auth?client_id=1", A, Popup),
        ("https://accounts.google.com/v3/signin/identifier", A, Page),
        ("https://login.microsoftonline.com/common/oauth2/v2.0/authorize", A, Popup),
        ("https://login.live.com/oauth20_authorize.srf", A, Popup),
        ("https://appleid.apple.com/auth/authorize", A, Popup),
        ("https://www.facebook.com/v19.0/dialog/oauth", A, Popup),
        ("https://github.com/login/oauth/authorize", A, Popup),
        ("https://js.stripe.com/v3/", shop, Script),
        ("https://api.stripe.com/v1/payment_methods", shop, Fetch),
        ("https://js.stripe.com/v3/elements-inner-card.html", shop, Frame),
        ("https://www.paypal.com/sdk/js?client-id=x", shop, Script),
        ("https://www.paypal.com/checkoutnow?token=x", shop, Popup),
        ("https://pay.google.com/gp/p/js/pay.js", shop, Script),
        ("https://checkoutshopper-live.adyen.com/checkoutshopper/sdk/5.0/adyen.js", shop, Script),
        ("https://www.knet.com.kw/pay", shop, Page),
        ("https://www.google.com/recaptcha/api.js", A, Script),
        ("https://www.google.com/recaptcha/api2/anchor?k=1", A, Frame),
        ("https://www.gstatic.com/recaptcha/releases/x/recaptcha__en.js", A, Script),
        ("https://js.hcaptcha.com/1/api.js", A, Script),
        ("https://challenges.cloudflare.com/turnstile/v0/api.js", A, Script),
        ("https://www.youtube.com/embed/abc", A, Frame),
        ("https://www.youtube-nocookie.com/embed/abc", A, Frame),
        ("https://www.youtube.com/iframe_api", A, Script),
        ("https://rr1---sn-4g5e6nzl.googlevideo.com/videoplayback?expire=1", "https://www.youtube.com/watch?v=1", Fetch),
        ("https://i.ytimg.com/vi/abc/hqdefault.jpg", "https://www.youtube.com/", Image),
        ("https://player.vimeo.com/video/1", A, Frame),
        ("https://player.twitch.tv/?channel=x", A, Frame),
        ("https://maps.googleapis.com/maps/api/js?key=x", A, Script),
        ("https://www.google.com/maps/embed?pb=1", A, Frame),
        ("https://maps.gstatic.com/mapfiles/api-3/images/spotlight-poi3.png", A, Image),
        ("https://tile.openstreetmap.org/1/1/1.png", A, Image),
        ("https://api.mapbox.com/mapbox-gl-js/v3.0.0/mapbox-gl.js", A, Script),
        ("https://fonts.googleapis.com/css2?family=Inter", A, Style),
        ("https://fonts.gstatic.com/s/inter/v1/x.woff2", A, Font),
        ("https://cdn.jsdelivr.net/npm/vue@3", A, Script),
        ("https://meet.google.com/abc", A, Page),
    ] {
        for level in [Level::Standard, Level::Strict] {
            assert_eq!(REAL.ask(level, &ask(url, page, kind)), Answer::Allow, "{kind:?} {url}");
        }
    }
}

/// The lists name them, often beside the same address in another list that is only about what other pages load from there.
#[test]
fn harmful_sites_are_stopped_when_they_are_opened() {
    let first = first();
    let (mut all, mut through) = (0, vec![]);
    for line in first.values().flat_map(|text| text.lines()) {
        let Some((host, options)) = line.strip_prefix("||").and_then(|l| l.split_once("^$")) else { continue };
        if host.contains(['/', '*']) || !matches!(options, "doc" | "document" | "all" | "doc,popup") {
            continue;
        }
        all += 1;
        if REAL.ask(Level::Standard, &ask(&format!("https://{host}/"), "", Kind::Page)) == Answer::Allow {
            through.push(line);
        }
    }
    assert!(all > 3000 && through.is_empty(), "{} of {all}: {:?}", through.len(), &through[..through.len().min(10)]);
}

/// Each of these is named as an exception beside a name with an open ending.
#[test]
fn sites_that_a_list_leaves_out_stay_whole() {
    for (page, url) in [("https://www.oxy.edu/", "https://cdn.example/x.js"), ("https://kat.software/", "https://kat.software/app.js"), ("https://pingit.com/", "https://cdn.example/x.js"), ("https://hubdrive.com/", "https://cdn.example/x.js")] {
        assert_eq!(REAL.ask(Level::Standard, &ask(url, page, Kind::Script)), Answer::Allow, "{page}");
    }
}

#[test]
fn the_first_set_is_the_one_its_note_names() {
    use sha2::{Digest, Sha256};
    let note = include_str!("../res/first.txt");
    for file in [&include_bytes!("../res/lists.bin")[..], include_bytes!("../res/scripts.bin")] {
        let hash: String = Sha256::digest(file).iter().map(|b| format!("{b:02x}")).collect();
        assert!(note.contains(&hash), "run res/make.mjs: a changed file under an old note leaves the old ready file in use");
    }
}

#[test]
fn well_known_ads_and_trackers_are_stopped() {
    use Kind::*;
    for (url, kind, from) in [
        ("https://securepubads.g.doubleclick.net/tag/js/gpt.js", Script, None),
        ("https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js", Script, None),
        ("https://googleads.g.doubleclick.net/pagead/ads?x", Frame, Some("EasyList")),
        ("https://www.google-analytics.com/analytics.js", Script, None),
        ("https://connect.facebook.net/en_US/fbevents.js", Script, None),
        ("https://static.hotjar.com/c/hotjar-1.js", Script, Some("EasyPrivacy")),
        ("https://cdn.taboola.com/libtrc/x/loader.js", Script, None),
        ("https://widgets.outbrain.com/outbrain.js", Script, None),
        ("https://popads.net/pop.js", Popup, Some("EasyList")),
        ("https://sb.scorecardresearch.com/beacon.js", Script, None),
    ] {
        let (Answer::Block(why) | Answer::StandIn(why, _)) = REAL.ask(Level::Standard, &ask(url, A, kind)) else { panic!("{url}") };
        assert!(!why.rule.is_empty(), "{url}");
        if let Some(from) = from {
            assert_eq!(why.from, from, "{url}: {why:?}");
        }
    }
}

#[test]
fn a_hostile_list_costs_little_and_breaks_nothing() {
    let long = format!("||{}^", "a".repeat(1 << 20));
    let stars = format!("/{}$", "*a".repeat(5000));
    let endless = ["/(a+)+$/", "/(.*)*x(.*)*y(.*)*z/", "/(a{1000}){1000}/", "/[/", "/((((((((((a)*)*)*)*)*)*)*)*)*)*b/"].join("\n");
    let broken = "\u{feff}\u{202e}##\n##\n@@\n$$$\n||\n|\n*\u{0}\n##+js(\n#@#\n,,,##.a\n~##.b\n!#if\n!#endif\nx$domain=\nx$redirect=\n\u{1F600}##\u{1F600}";
    let begun = Instant::now();
    let rules = of(&[&long, &stars, &endless, broken].join("\n"));
    assert!(begun.elapsed() < Duration::from_secs(5), "{:?}", begun.elapsed());
    for url in [format!("https://a.example/{}", "a".repeat(60_000)), format!("https://a.example/?{}", "x=y&".repeat(15_000)), "https://a.example/%00%ff".into()] {
        rules.ask(Level::Standard, &ask(&url, A, Kind::Script));
        let begun = Instant::now();
        rules.ask(Level::Standard, &ask(&url, A, Kind::Script));
        assert!(begun.elapsed() < Duration::from_millis(500), "{:?}", begun.elapsed());
        begin(of(broken), A);
    }
    // A page may ask for an address of 2 MB. Its beginning says where it goes.
    let rules = of("||ads.example^\n/the-very-end");
    let long = |host: &str| format!("https://{host}/?{}/the-very-end", "x=y&".repeat(500_000));
    assert_ne!(rules.ask(Level::Standard, &ask(&long("ads.example"), A, Kind::Script)), Answer::Allow);
    assert_eq!(rules.ask(Level::Standard, &ask(&long("b.example"), A, Kind::Script)), Answer::Allow);
    let huge: String = (0..300_000).map(|n| format!("||host{n}.example^\n")).collect();
    let begun = Instant::now();
    assert!(matches!(of(&huge).ask(Level::Standard, &ask("https://host299999.example/", A, Kind::Script)), Answer::Block(_)));
    assert!(begun.elapsed() < Duration::from_secs(20));
}

type Wire = RefCell<Vec<(String, Option<String>)>>;

#[test]
fn lists_are_renewed_when_they_are_due_and_a_bad_one_never_replaces_a_good_one() {
    let folder = folder("renew");
    let shelf = Shelf::new(&folder);
    let before = shelf.rules();
    let stopped = |rules: &Rules| rules.ask(Level::Standard, &ask("https://brand-new-ads.example/", A, Kind::Script)) != Answer::Allow;
    assert!(!stopped(&before) && shelf.standing().iter().all(|s| s.checked.is_none()));
    let first = first();
    let asked: Wire = RefCell::default();
    let new = |id: &str| Got::New { body: format!("{}\n||brand-new-ads.example^\n", first.get(id).map_or("! Title: x", String::as_str)).into(), etag: Some(format!("\"{id}\"")), modified: None };
    let id = |url: &str| LISTS.iter().find(|l| l.addresses.contains(&url)).unwrap().id;
    let day = 24 * 3600;
    let now = 1_800_000_000;

    // Fresh: all are due, the first address fails, the second answers.
    assert!(shelf.due(0));
    let changed = shelf.renew(now, &|get| {
        asked.borrow_mut().push((get.url.into(), get.etag.map(Into::into)));
        if get.url.contains("github.io") { Err("no way there".into()) } else { Ok(new(id(get.url))) }
    });
    assert!(changed.unwrap() && stopped(&shelf.rules()) && shelf.rules().mark != before.mark);
    assert_eq!(asked.borrow().len(), 15);
    assert!(shelf.standing().iter().all(|s| s.checked == Some(now) && s.failed.is_none()) && shelf.standing().len() == 8);

    // Nothing is due, then only the quick fixes, and they are asked for with their mark.
    asked.borrow_mut().clear();
    assert!(!shelf.renew(now + 60, &|_| panic!("nothing is due")).unwrap());
    assert!(!shelf.due(now + 5 * 3600 - 1) && shelf.due(now + 5 * 3600));
    // A clock that was set back mustn't keep a list for years.
    assert!(shelf.due(now - 10 * 365 * day));
    let mark = shelf.rules().mark;
    let same = |get: &Get| {
        asked.borrow_mut().push((id(get.url).into(), get.etag.map(Into::into)));
        Ok(Got::Same)
    };
    assert!(!shelf.renew(now + 6 * 3600, &same).unwrap() && shelf.rules().mark == mark);
    assert_eq!(asked.take(), [("ublock-quick-fixes".to_string(), Some("\"ublock-quick-fixes\"".to_string()))]);

    // Each of these is refused, and the lists stay as they were.
    let half: String = first["easylist"].lines().take(20_000).flat_map(|l| [l, "\n"]).collect();
    for (at, body) in [b"<!DOCTYPE html><title>Sign in</title>".to_vec(), vec![0xff; 5000], vec![], half.into_bytes(), "! Title: x\n$$$$\n##[[\n".into(), vec![b'a'; 13 << 20]].into_iter().enumerate() {
        let now = now + (20 + at as u64) * day;
        assert!(!shelf.renew(now, &|get| {
            if at == 3 && id(get.url) != "easylist" { Ok(Got::Same) } else { Ok(Got::New { body: body.clone(), etag: None, modified: None }) }
        }).unwrap(), "{at}");
        let easylist = &shelf.standing()[0];
        assert!(easylist.failed.is_some() && easylist.checked == Some(self::tests_now()), "{at} {easylist:?}");
        // What is refused is a whole list each time, from three places: not every hour.
        assert!(!shelf.due(now + 4 * 3600 - 1) && shelf.due(now + 8 * day), "{at}");
        assert!(stopped(&shelf.rules()));
    }

    // Without a connection it is tried again after an hour.
    let now = now + 50 * day;
    assert!(!shelf.renew(now, &|_| Err("no way there".into())).unwrap() && !shelf.due(now + 3599) && shelf.due(now + 3600));
    assert!(!shelf.renew(now + 3600, &|_| Ok(Got::Same)).unwrap() && shelf.standing().iter().all(|s| s.failed.is_none()));

    // No room on the disk for one list: the others come, and it isn't fetched again at once.
    let now = now + 8 * day;
    let way = folder.join("easylist.new");
    fs::create_dir(&way).unwrap();
    let longer = |id: &str| format!("{}\n||brand-new-ads.example^\n||newer.example^\n", first.get(id).map_or("! Title: x", String::as_str));
    assert!(shelf.renew(now, &|get| Ok(Got::New { body: longer(id(get.url)).into(), etag: None, modified: None })).unwrap());
    assert!(!shelf.due(now + 3599) && shelf.standing()[0].failed.is_some() && shelf.standing()[1].failed.is_none() && stopped(&shelf.rules()));
    fs::remove_dir(&way).unwrap();

    // A file that was damaged on the disk isn't used and is fetched whole.
    fs::write(folder.join("easylist.txt"), "! Title: EasyList\n").unwrap();
    _ = fs::remove_file(folder.join("ready.bin"));
    assert!(REAL.ask(Level::Standard, &ask("https://googleads.g.doubleclick.net/pagead/ads?x", A, Kind::Frame)) != Answer::Allow);
    assert!(shelf.rules().ask(Level::Standard, &ask("https://googleads.g.doubleclick.net/pagead/ads?x", A, Kind::Frame)) != Answer::Allow);
    assert!(shelf.renew(now + 8 * day, &|get| if get.etag.is_none() { Ok(new(id(get.url))) } else { Ok(Got::Same) }).unwrap());
    fs::remove_dir_all(folder).unwrap();
}
fn tests_now() -> u64 {
    1_800_000_000
}

#[test]
fn a_start_uses_the_ready_file_and_never_a_wrong_one() {
    let folder = folder("ready");
    let mut shelf = Shelf::new(&folder);
    let built = shelf.rules();
    let at = folder.join("ready.bin");
    let written = fs::metadata(&at).unwrap().modified().unwrap();
    let asked = ask("https://www.google-analytics.com/analytics.js", A, Kind::Script);
    let opened = shelf.rules();
    assert_eq!(fs::metadata(&at).unwrap().modified().unwrap(), written, "it wasn't made again");
    assert_eq!((opened.ask(Level::Standard, &asked), opened.count()), (built.ask(Level::Standard, &asked), built.count()));
    for broken in [vec![], b"[\"x\"]\n".to_vec(), { let mut file = fs::read(&at).unwrap(); let end = file.len() - 100; file[end] ^= 1; file }, fs::read(&at).unwrap()[..1000].to_vec()] {
        fs::write(&at, broken).unwrap();
        assert_eq!(shelf.rules().ask(Level::Standard, &asked), built.ask(Level::Standard, &asked));
    }
    shelf.own = "||mine.example^".into();
    assert!(shelf.rules().ask(Level::Standard, &ask("https://mine.example/", A, Kind::Script)) != Answer::Allow);
    // Without a place to write it works as well.
    fs::write(folder.join("file"), "").unwrap();
    let nowhere = Shelf::new(&folder.join("file/below"));
    assert_eq!(nowhere.rules().count().len(), 8);
    assert!(nowhere.renew(1, &|_| Err(String::new())).is_err());
    fs::remove_dir_all(folder).unwrap();
}

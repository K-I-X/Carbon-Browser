//! The service that keeps the keys: it asks a provider for somebody who has no key, and hands on the answer as it came. It keeps
//! nothing of it, and nobody's question is ever written down.
use super::http::{self, Asked};
use super::{lock, now};
use serde_json::json;
use std::{
    collections::HashMap,
    net::{IpAddr, TcpStream},
    sync::{Arc, Mutex, atomic::AtomicBool},
};
use vanta_core::api::search::Search;
use vanta_search::{
    source::{Ask, Fetch},
    sources::keyed::{self, Question},
    understand,
};

const LONGEST_QUESTION: usize = 1000;
const LONGEST_GOGGLE: usize = 4000;
pub const LONGEST_BODY: usize = 32 * 1024;
/// Callers that are remembered at once. More than that at a time is an attack, and then new ones wait.
const MOST_CALLERS: usize = 100_000;

/// How much may be asked. Every request can cost money.
pub struct Limits {
    pub a_minute: u32,
    pub a_day: u32,
    /// For all callers and each provider together.
    pub all_a_day: u32,
}

#[derive(Default)]
struct Counts {
    minute: u64,
    day: u64,
    /// What each caller asked in this minute and on this day.
    callers: HashMap<IpAddr, (u32, u32)>,
    /// What each provider was asked today.
    // shortcut: forgotten when the service starts again, so a spending limit at the provider is needed too. Keep it in a file once
    // the service runs in several places.
    providers: HashMap<String, u32>,
}

pub struct Service {
    /// Keys by the id of their provider.
    pub keys: HashMap<String, String>,
    pub limits: Limits,
    /// Something in front of it tells who is asking.
    pub behind_proxy: bool,
    pub fetch: Arc<dyn Fetch>,
    counts: Mutex<Counts>,
}

/// An error: its status, a sentence, and after how many seconds to come back.
type Refused = (u16, &'static str, Option<u64>);

impl Service {
    pub fn new(keys: HashMap<String, String>, limits: Limits, behind_proxy: bool, fetch: Arc<dyn Fetch>) -> Service {
        Service { keys, limits, behind_proxy, fetch, counts: Mutex::default() }
    }

    pub fn handle(&self, asked: &Asked, from: IpAddr, stream: &mut TcpStream) {
        let mut json_ = |status: u16, body: &[u8], more: Vec<(&str, String)>| {
            let mut headers = vec![("Content-Type", "application/json".to_string()), ("Cache-Control", "no-store".into()), ("X-Content-Type-Options", "nosniff".into())];
            headers.extend(more);
            http::answer(stream, status, &headers, body)
        };
        // Who closes the line early doesn't want the answer.
        _ = match self.answer(asked, from) {
            Ok(body) => json_(200, &body, vec![]),
            Err((status, says, after)) => json_(status, json!({"error": says}).to_string().as_bytes(), after.map(|s| ("Retry-After", s.to_string())).into_iter().collect()),
        };
    }

    fn answer(&self, asked: &Asked, from: IpAddr) -> Result<Vec<u8>, Refused> {
        // Browsers name the website that asks. This is for programs.
        if asked.header("origin").is_some() || asked.header("sec-fetch-site").is_some() {
            return Err((403, "Websites can't use this service.", None));
        }
        match (asked.method.as_str(), asked.path.as_str()) {
            ("GET", "/health") => Ok(b"{}".to_vec()),
            ("GET", "/v1/sources") => {
                let mut ids: Vec<&String> = self.keys.keys().collect();
                ids.sort();
                serde_json::to_vec(&ids).map_err(|_| (500, "Something went wrong here.", None))
            }
            ("POST", path) if path.starts_with("/v1/ask/") => self.ask(&path["/v1/ask/".len()..], asked, self.caller(asked, from)?),
            ("GET" | "POST", _) => Err((404, "There is nothing here.", None)),
            _ => Err((405, "This can't be done here.", None)),
        }
    }

    /// Who is asking. What the caller writes into the header stands before what the proxy adds, so the last one counts.
    fn caller(&self, asked: &Asked, from: IpAddr) -> Result<IpAddr, Refused> {
        let ip = if self.behind_proxy {
            let said = asked.headers.iter().rfind(|h| h.0 == "x-forwarded-for").and_then(|h| h.1.rsplit(',').next()?.trim().parse().ok());
            said.ok_or((502, "The proxy in front of this service doesn't say who is asking.", None))?
        } else {
            from
        };
        // One household has a whole range of the long addresses.
        Ok(match ip {
            IpAddr::V6(long) => long.to_ipv4_mapped().map_or_else(|| IpAddr::from((u128::from(long) >> 64 << 64).to_be_bytes()), IpAddr::V4),
            short => short,
        })
    }

    fn ask(&self, id: &str, asked: &Asked, caller: IpAddr) -> Result<Vec<u8>, Refused> {
        let key = self.keys.get(id).ok_or((404, "This service has no key for it.", None))?;
        if asked.header("content-type") != Some("application/json") {
            return Err((400, "A question is JSON.", None));
        }
        let question: Question = serde_json::from_slice(&asked.body).map_err(|_| (400, "The question can't be read.", None))?;
        let good = question.search.text.len() <= LONGEST_QUESTION
            && question.goggles.len() <= 3
            && question.goggles.iter().all(|g| g.len() <= LONGEST_GOGGLE && !g.contains(|c: char| c.is_control() && c != '\n'));
        if !good {
            return Err((400, "The question is too long.", None));
        }
        // Where somebody is has no place here, whoever sent it.
        let search = Search { near: None, ..question.search };
        let query = understand::read(&search);
        let ask = Ask { search: &search, query: &query, goggles: &question.goggles, now: now() };
        let request = keyed::request(id, &ask, key).ok_or((400, "It has nothing to do with this question.", None))?;
        self.count(id, caller, now())?;
        self.fetch.fetch(&id.to_string(), &request, &AtomicBool::new(false)).map_err(|_| (502, "The provider didn't answer.", None))
    }

    /// Counts a question, or says when to come back.
    fn count(&self, id: &str, caller: IpAddr, now: f64) -> Result<(), Refused> {
        let seconds = (now / 1000.0) as u64;
        let (minute, day) = (seconds / 60, seconds / 86_400);
        let (until_minute, until_day) = (60 - seconds % 60, 86_400 - seconds % 86_400);
        let counts = &mut *lock(&self.counts);
        if counts.day != day {
            *counts = Counts { minute, day, ..Default::default() };
        } else if counts.minute != minute {
            counts.minute = minute;
            counts.callers.values_mut().for_each(|c| c.0 = 0);
        }
        if counts.callers.len() >= MOST_CALLERS && !counts.callers.contains_key(&caller) {
            return Err((503, "Too many people are asking today.", Some(until_day)));
        }
        let (in_minute, in_day) = counts.callers.entry(caller).or_default();
        if *in_day >= self.limits.a_day {
            return Err((429, "You have asked as much as one can in a day.", Some(until_day)));
        }
        if *in_minute >= self.limits.a_minute {
            return Err((429, "That was too fast.", Some(until_minute)));
        }
        let all = counts.providers.entry(id.into()).or_default();
        if *all >= self.limits.all_a_day {
            return Err((503, "This service has asked as much as it may today.", Some(until_day)));
        }
        *all += 1;
        *in_minute += 1;
        *in_day += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };
    use vanta_core::api::Id;
    use vanta_search::source::Request;

    /// A provider that says what it was asked.
    #[derive(Default)]
    struct Echo(Mutex<Vec<Request>>);
    impl Fetch for Echo {
        fn fetch(&self, _: &Id, request: &Request, _: &AtomicBool) -> Result<Vec<u8>, String> {
            lock(&self.0).push(request.clone());
            if request.url.contains("trouble") { Err("secret sentence about trouble".into()) } else { Ok(b"{\"web\":{\"results\":[]}}".to_vec()) }
        }
    }

    fn service(limits: Limits, behind_proxy: bool) -> (Service, Arc<Echo>) {
        let echo = Arc::new(Echo::default());
        (Service::new([("brave".to_string(), "sample-key-1".to_string())].into(), limits, behind_proxy, echo.clone()), echo)
    }

    const MANY: Limits = Limits { a_minute: 100, a_day: 100, all_a_day: 100 };
    const HOME: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(198, 51, 100, 7));

    fn asked(path: &str, body: &str, headers: &[(&str, &str)]) -> Asked {
        let mut all = vec![("content-type".to_string(), "application/json".to_string())];
        all.extend(headers.iter().map(|(n, v)| (n.to_string(), v.to_string())));
        Asked { method: "POST".into(), path: path.into(), headers: all, body: body.into(), ..Default::default() }
    }

    #[test]
    fn a_question_goes_out_with_the_key_and_without_the_caller() {
        let (service, echo) = service(MANY, false);
        let body = r#"{"search": {"text": "museums", "region": "KW", "near": "29.37,47.98"}, "goggles": ["$boost=2,site=a.example"]}"#;
        assert_eq!(service.answer(&asked("/v1/ask/brave", body, &[("cookie", "x"), ("user-agent", "sample")]), HOME).unwrap(), b"{\"web\":{\"results\":[]}}");
        let sent = lock(&echo.0).remove(0);
        assert!(sent.url.starts_with("https://api.search.brave.com/res/v1/web/search?q=museums&") && sent.url.contains("goggles=%24boost"));
        assert!(sent.headers.contains(&("X-Subscription-Token".into(), "sample-key-1".into())));
        let all = format!("{sent:?}");
        assert!(!all.contains("198.51") && !all.contains("29.37") && !all.contains("cookie"), "{all}");
        // Its own words about an error, which could hold the question, stay here.
        let (status, says, _) = service.answer(&asked("/v1/ask/brave", r#"{"search": {"text": "trouble"}}"#, &[]), HOME).unwrap_err();
        assert_eq!((status, says), (502, "The provider didn't answer."));
    }

    #[test]
    fn nothing_else_can_be_asked_through_it() {
        let (service, echo) = service(MANY, false);
        let good = r#"{"search": {"text": "x"}}"#;
        let long = json!({"search": {"text": "x".repeat(2000)}}).to_string();
        let goggles = json!({"search": {"text": "x"}, "goggles": ["a", "b", "c", "d"]}).to_string();
        let line = json!({"search": {"text": "x"}, "goggles": ["a\r\nb"]}).to_string();
        for (path, body, headers, status) in [
            ("/v1/ask/openverse", good, vec![], 404),
            ("/v1/ask/mojeek", good, vec![], 404),
            ("/v1/ask/github", good, vec![], 404),
            ("/v1/ask/../brave", good, vec![], 404),
            ("/v1/ask/https://example.com", good, vec![], 404),
            ("/v1/other", good, vec![], 404),
            ("/v1/ask/brave", "", vec![], 400),
            ("/v1/ask/brave", "[]", vec![], 400),
            ("/v1/ask/brave", r#"{"search": {"text": ""}}"#, vec![], 400),
            ("/v1/ask/brave", r#"{"search": {"text": "x", "kind": "maps"}}"#, vec![], 400),
            ("/v1/ask/brave", &long, vec![], 400),
            ("/v1/ask/brave", &goggles, vec![], 400),
            ("/v1/ask/brave", &line, vec![], 400),
            ("/v1/ask/brave", good, vec![("origin", "https://evil.example")], 403),
            ("/v1/ask/brave", good, vec![("sec-fetch-site", "cross-site")], 403),
        ] {
            assert_eq!(service.answer(&asked(path, body, &headers), HOME).unwrap_err().0, status, "{path} {body}");
        }
        assert!(lock(&echo.0).is_empty() && lock(&service.counts).callers.is_empty(), "none of it was sent or counted");
        let look = |path: &str| service.answer(&Asked { method: "GET".into(), path: path.into(), ..Default::default() }, HOME);
        assert_eq!(look("/v1/sources").unwrap(), br#"["brave"]"#);
        assert!(look("/health").is_ok() && look("/v1/ask/brave").is_err());
    }

    #[test]
    fn every_limit_holds_and_says_when_to_come_back() {
        let (service, _) = service(Limits { a_minute: 2, a_day: 3, all_a_day: 5 }, false);
        let other: IpAddr = "203.0.113.9".parse().unwrap();
        let begin = 1_798_884_000_000.0;
        let ask = |who: IpAddr, seconds: f64| service.count("brave", who, begin + seconds * 1000.0).map_err(|e| (e.0, e.2.unwrap()));
        assert_eq!([ask(HOME, 0.0), ask(HOME, 1.0), ask(HOME, 2.0)], [Ok(()), Ok(()), Err((429, 58))]);
        assert_eq!([ask(other, 2.0), ask(HOME, 61.0)], [Ok(()), Ok(())]);
        assert_eq!(ask(HOME, 200.0), Err((429, 14 * 3600 - 200)), "the day");
        assert_eq!([ask(other, 200.0), ask("203.0.113.10".parse().unwrap(), 200.0)], [Ok(()), Err((503, 14 * 3600 - 200))], "all of them");
        assert_eq!(ask(HOME, 14.0 * 3600.0), Ok(()), "a new day");
    }

    #[test]
    fn a_caller_is_known_by_the_address_nobody_can_make_up() {
        let who = |proxy: bool, headers: &[(&str, &str)], from: &str| service(MANY, proxy).0.caller(&asked("/", "", headers), from.parse().unwrap()).map_err(|e| e.0);
        let forged = [("x-forwarded-for", "1.2.3.4, 198.51.100.7")];
        assert_eq!(who(false, &forged, "203.0.113.9"), Ok("203.0.113.9".parse().unwrap()));
        assert_eq!(who(true, &forged, "127.0.0.1"), Ok(HOME));
        assert_eq!(who(true, &[("x-forwarded-for", "1.2.3.4"), ("x-forwarded-for", "198.51.100.7")], "127.0.0.1"), Ok(HOME));
        assert_eq!(who(true, &[], "127.0.0.1"), Err(502));
        assert_eq!(who(true, &[("x-forwarded-for", "me")], "127.0.0.1"), Err(502));
        assert_eq!(who(false, &[], "2001:db8:1:2:3:4:5:6"), Ok("2001:db8:1:2::".parse().unwrap()));
        assert_eq!(who(false, &[], "::ffff:198.51.100.7"), Ok(HOME));
    }

    #[test]
    fn it_answers_over_a_real_line() {
        let on = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = on.local_addr().unwrap().port();
        let service = service(Limits { a_minute: 1, ..MANY }, false).0;
        thread::spawn(move || http::listen(on, 10, LONGEST_BODY, move |asked, from, stream| service.handle(&asked, from, stream)));
        let send = || {
            let mut line = TcpStream::connect(("127.0.0.1", port)).unwrap();
            line.write_all(b"POST /v1/ask/brave HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: 25\r\n\r\n{\"search\": {\"text\": \"x\"}}").unwrap();
            let mut all = String::new();
            line.read_to_string(&mut all).unwrap();
            all
        };
        let (first, second) = (send(), send());
        assert!(first.starts_with("HTTP/1.1 200 ") && first.contains("Cache-Control: no-store") && first.ends_with("{\"web\":{\"results\":[]}}"), "{first}");
        assert!(second.starts_with("HTTP/1.1 429 ") && second.contains("Retry-After: "), "{second}");
    }
}

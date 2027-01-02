//! Sends what the sources ask for: https only, no cookies, no referrer, with a limit on time, size and how often. The system's own
//! certificates and proxy count. One `Client` for the program, and one of its own for Ghost windows that goes when they close.
use crate::source::{Fetch, Request};
use std::{
    collections::{HashMap, VecDeque},
    io::Read,
    net::{IpAddr, Ipv4Addr},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use ureq::{
    Agent, Proxy,
    http::Uri,
    tls::{RootCerts, TlsConfig, TlsProvider},
    unversioned::{
        resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
        transport::{DefaultConnector, NextTimeout},
    },
};
use url::Url;
use vanta_core::api::Id;

/// What everybody is told.
const AGENT: &str = "open-search-client/1.0";
/// The Wikimedia Foundation demands a way to reach whoever asks. The owner agreed to this one on 2 January 2027, for its sites and
/// for nobody else.
const AGENT_FOR_WIKIMEDIA: &str = "open-search-client/1.0 (+https://github.com/K-I-X/Carbon-Browser)";
const CONTACT: &str = "github.com/K-I-X";

const USUAL_SIZE: usize = 2 * 1024 * 1024;
const USUAL_WAIT: Duration = Duration::from_secs(4);
const HOPS: usize = 4;
/// What is kept of answers, all together.
const MOST_KEPT: usize = 16 * 1024 * 1024;
const LONGEST_KEPT: Duration = Duration::from_secs(24 * 3600);

/// How a source wants to be asked. Each limit is well below what it allows, so that fast typing and several windows never reach it.
struct Manners {
    /// Number of requests in so many seconds.
    most: &'static [(usize, u64)],
    /// An answer is kept at least this many seconds, also when it doesn't say how long it holds.
    keep: u64,
}

fn manners(source: &str, many: bool) -> Manners {
    let (most, keep): (&[(usize, u64)], u64) = match source {
        // All of Wikimedia together may be asked 200 times a minute.
        "wikipedia" | "wikidata" | "commons" | "wiktionary" => (&[(30, 60)], 60),
        "github" => (&[(7, 60)], 300),
        "npm" => (&[(10, 60)], 300),
        "hackernews" => (&[(30, 60)], 120),
        "weather" => (&[(20, 60)], 600),
        "frankfurter" | "exchange-api" => (&[(20, 60)], 3600),
        "globalvoices" => (&[(1, 10)], 3600),
        "gdelt" => (&[(1, 6)], 600),
        "stackexchange" => (&[(1, 1), (200, 86400)], 600),
        "crates" => (&[(1, 1)], 600),
        "openfoodfacts" => (&[(8, 60)], 3600),
        // A service asks these for many people, with a key that allows 50 a second here and 100 a minute there.
        "brave" if many => (&[(40, 1)], 0),
        "openverse" if many => (&[(90, 60), (9000, 86400)], 0),
        "brave" | "mojeek" => (&[(3, 1)], 0),
        _ => (&[(20, 60)], 0),
    };
    Manners { most, keep }
}

/// Who has to answer, and how many requests may be under way there: one for each source.
fn house(source: &str, many: bool) -> (&str, usize) {
    match source {
        "wikipedia" | "wikidata" | "commons" | "wiktionary" => ("wikimedia", 3),
        other => (other, if many { 20 } else { 1 }),
    }
}

fn is_wikimedia(host: &str) -> bool {
    const ALL_OF: &[&str] = &["wikipedia.org", "wiktionary.org", "wikivoyage.org", "wikinews.org"];
    const THESE: &[&str] = &["www.wikidata.org", "query.wikidata.org", "commons.wikimedia.org", "upload.wikimedia.org", "dumps.wikimedia.org"];
    THESE.contains(&host) || ALL_OF.iter().any(|site| host.strip_suffix(site).is_some_and(|sub| sub.is_empty() || sub.ends_with('.')))
}

/// Who asks, as this host is told. A source whose terms want the contact the person gave puts that into its request.
fn agent<'a>(host: &str, headers: &'a [(String, String)]) -> &'a str {
    if is_wikimedia(host) {
        return AGENT_FOR_WIKIMEDIA;
    }
    headers.iter().find(|h| h.0.eq_ignore_ascii_case("user-agent")).map(|h| h.1.as_str()).filter(|a| !a.contains(CONTACT)).unwrap_or(AGENT)
}

/// How often a source was asked lately, and until when it wants to be left alone.
#[derive(Default)]
struct Record {
    busy: usize,
    sent: VecDeque<Instant>,
    quiet: Option<Instant>,
    /// How often in a row it asked for quiet.
    refused: u32,
}

#[derive(Debug, PartialEq)]
enum Turn {
    Go,
    Wait(Duration),
    /// It asked to be left alone.
    Quiet(Duration),
}

impl Record {
    fn turn(&mut self, most: &[(usize, u64)], now: Instant) -> Turn {
        if let Some(until) = self.quiet.filter(|q| *q > now) {
            return Turn::Quiet(until - now);
        }
        let longest = most.iter().map(|m| m.1).max().unwrap_or(0);
        while self.sent.front().is_some_and(|at| now.duration_since(*at).as_secs() >= longest) {
            self.sent.pop_front();
        }
        // The request that has to become old enough before another one may go.
        let wait = most.iter().filter_map(|&(count, seconds)| {
            let before = self.sent.len().checked_sub(count)?;
            (self.sent[before] + Duration::from_secs(seconds)).checked_duration_since(now).filter(|w| !w.is_zero())
        });
        wait.max().map_or(Turn::Go, Turn::Wait)
    }

    fn leave_alone(&mut self, asked_for: Option<Duration>, now: Instant) {
        let usual = Duration::from_secs(5 << self.refused.min(7));
        self.refused += 1;
        self.quiet = Some(now + asked_for.unwrap_or(usual).clamp(Duration::from_secs(5), LONGEST_KEPT));
    }
}

/// Answers that may be used again.
#[derive(Default)]
struct Kept {
    all: HashMap<String, (Instant, Arc<Vec<u8>>)>,
    size: usize,
}

impl Kept {
    fn get(&self, url: &str, now: Instant) -> Option<Arc<Vec<u8>>> {
        self.all.get(url).filter(|k| k.0 > now).map(|k| k.1.clone())
    }

    fn put(&mut self, url: String, answer: Arc<Vec<u8>>, until: Instant, now: Instant) {
        self.remove(&url);
        self.size += answer.len();
        self.all.insert(url, (until, answer));
        let old: Vec<String> = self.all.iter().filter(|(_, k)| k.0 <= now).map(|(u, _)| u.clone()).collect();
        old.iter().for_each(|url| self.remove(url));
        while self.size > MOST_KEPT
            && let Some(first) = self.all.iter().min_by_key(|(_, k)| k.0).map(|(u, _)| u.clone())
        {
            self.remove(&first);
        }
    }

    fn remove(&mut self, url: &str) {
        if let Some((_, answer)) = self.all.remove(url) {
            self.size -= answer.len();
        }
    }
}

/// One step on the wire.
struct Out<'a> {
    url: &'a Url,
    headers: Vec<(&'a str, &'a str)>,
    body: Option<&'a [u8]>,
    wait: Duration,
}

struct In {
    status: u16,
    /// Names in small letters.
    headers: Vec<(String, String)>,
    body: Box<dyn Read>,
}

impl In {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|h| h.0 == name).map(|h| h.1.as_str())
    }
}

type Wire = Box<dyn Fn(&Out) -> Result<In, String> + Send + Sync>;

pub struct Client {
    wire: Wire,
    /// It asks for many people, as the service does, and not for one.
    many: bool,
    records: Mutex<HashMap<String, Record>>,
    under_way: Mutex<HashMap<String, usize>>,
    kept: Mutex<Kept>,
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Default for Client {
    fn default() -> Client {
        Client::new()
    }
}

impl Client {
    pub fn new() -> Client {
        let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
        let config = Agent::config_builder()
            .tls_config(tls)
            // From the environment, on Windows also from the system's settings.
            .proxy(Proxy::try_from_env())
            .https_only(true)
            .max_redirects(0)
            .http_status_as_error(false)
            .max_response_header_size(32 * 1024)
            .build();
        let agent = Agent::with_parts(config, DefaultConnector::default(), OnlyPublic(DefaultResolver::default()));
        Client::over(Box::new(move |out| over_the_network(&agent, out)))
    }

    pub fn for_many() -> Client {
        Client { many: true, ..Client::new() }
    }

    fn over(wire: Wire) -> Client {
        Client { wire, many: false, records: Mutex::default(), under_way: Mutex::default(), kept: Mutex::default() }
    }

    /// Waits for its turn, as long as it is still wanted.
    fn queue<'a>(&'a self, source: &str, until: Instant, stop: &AtomicBool) -> Result<Place<'a>, String> {
        let most = manners(source, self.many).most;
        let (house, at_once) = house(source, self.many);
        loop {
            if stop.load(Ordering::Relaxed) {
                return Err("The search was stopped.".into());
            }
            let now = Instant::now();
            let mut records = lock(&self.records);
            let record = records.entry(source.into()).or_default();
            match record.turn(most, now) {
                Turn::Quiet(left) => return Err(format!("It asked to be left alone for {}.", spoken(left))),
                Turn::Wait(left) if now + left > until => return Err(format!("It was asked often just now. It can be asked again in {}.", spoken(left))),
                Turn::Go if record.busy < if self.many { at_once } else { 1 } => {
                    let mut under_way = lock(&self.under_way);
                    let count = under_way.entry(house.into()).or_default();
                    if *count < at_once {
                        *count += 1;
                        record.busy += 1;
                        record.sent.push_back(now);
                        return Ok(Place { client: self, source: source.into(), house: house.into() });
                    }
                }
                _ => {}
            }
            drop(records);
            if now >= until {
                return Err("It is still busy with an earlier question.".into());
            }
            thread::sleep(Duration::from_millis(15));
        }
    }

    fn ask(&self, source: &str, request: &Request, url: Url, until: Instant, stop: &AtomicBool) -> Result<(Vec<u8>, Duration), String> {
        let most = if request.most == 0 { USUAL_SIZE } else { request.most };
        let first = url.host_str().unwrap_or_default().to_string();
        let mut url = url;
        for _ in 0..=HOPS {
            let host = url.host_str().unwrap_or_default();
            let mut headers = vec![("User-Agent", agent(host, &request.headers))];
            // A key or anything else that was meant for one host is not for the next.
            if host == first {
                headers.extend(request.headers.iter().filter(|h| !h.0.eq_ignore_ascii_case("user-agent")).map(|h| (h.0.as_str(), h.1.as_str())));
            }
            let wait = until.saturating_duration_since(Instant::now());
            if wait.is_zero() {
                return Err("It took too long to answer.".into());
            }
            let answer = (self.wire)(&Out { url: &url, headers, body: request.body.as_deref(), wait })?;
            if let (301 | 302 | 303 | 307 | 308, Some(to)) = (answer.status, answer.header("location")) {
                if request.body.is_some() {
                    return Err("It moved to another address.".into());
                }
                url = url.join(to).ok().filter(allowed).ok_or("It leads to an address that isn't allowed.")?;
                continue;
            }
            if let Some(quiet) = wants_quiet(&answer) {
                lock(&self.records).entry(source.into()).or_default().leave_alone(quiet, Instant::now());
                // Wikimedia answers 200 when its servers are behind and it was asked to say so.
                return Err(if matches!(answer.status, 429 | 403) { "It is asked too often right now." } else { "It is too busy right now." }.into());
            }
            if !(200..300).contains(&answer.status) {
                return Err(match answer.status {
                    401 | 403 => "It didn't let us in.".into(),
                    404 | 410 => "It has nothing at this address any more.".into(),
                    status => format!("It answered with an error ({status})."),
                });
            }
            let keep = keep(answer.header("cache-control"), manners(source, self.many).keep);
            let body = read(answer.body, most, until, stop)?;
            if let Some(seconds) = (source == "stackexchange").then(|| backoff(&body)).flatten() {
                lock(&self.records).entry(source.into()).or_default().quiet = Some(Instant::now() + Duration::from_secs(seconds));
            }
            lock(&self.records).entry(source.into()).or_default().refused = 0;
            return Ok((body, keep));
        }
        Err("It leads from one address to the next.".into())
    }
}

impl Fetch for Client {
    fn fetch(&self, source: &Id, request: &Request, stop: &AtomicBool) -> Result<Vec<u8>, String> {
        let url = Url::parse(&request.url).ok().filter(allowed).ok_or("This address isn't allowed.")?;
        // What was asked with a key isn't kept: most of those terms forbid it.
        let keeps = request.body.is_none() && request.headers.iter().all(|h| ["accept", "user-agent"].contains(&h.0.to_lowercase().as_str()));
        if let Some(had) = keeps.then(|| lock(&self.kept).get(url.as_str(), Instant::now())).flatten() {
            return Ok(had.to_vec());
        }
        let until = Instant::now() + if request.wait.is_zero() { USUAL_WAIT } else { request.wait };
        let _place = self.queue(source, until, stop)?;
        let name = url.to_string();
        let (answer, keep) = self.ask(source, request, url, until, stop)?;
        if keeps && !keep.is_zero() {
            let now = Instant::now();
            lock(&self.kept).put(name, Arc::new(answer.clone()), now + keep, now);
        }
        Ok(answer)
    }
}

/// A request under way. It is over when this is dropped, however it ends.
struct Place<'a> {
    client: &'a Client,
    source: String,
    house: String,
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        if let Some(record) = lock(&self.client.records).get_mut(&self.source) {
            record.busy -= 1;
        }
        if let Some(count) = lock(&self.client.under_way).get_mut(&self.house) {
            *count -= 1;
        }
    }
}

fn spoken(time: Duration) -> String {
    match time.as_secs() {
        0..=1 => "a second".into(),
        s @ 2..=119 => format!("{s} seconds"),
        s => format!("{} minutes", s.div_ceil(60)),
    }
}

/// https on the usual port, to a name that isn't one of this computer or its network.
fn allowed(url: &Url) -> bool {
    let inside = |host: &str| ["localhost", "local", "internal", "home.arpa", "lan"].iter().any(|i| host == *i || host.ends_with(&format!(".{i}")));
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        // Nobody who should be asked is a bare number.
        && url.domain().is_some_and(|host| host.contains('.') && !inside(host.trim_end_matches('.')))
}

/// An address on the open internet.
fn public(address: IpAddr) -> bool {
    let v4 = |a: Ipv4Addr| {
        let [first, second, third, _] = a.octets();
        let special = match first {
            0 | 10 | 127 | 224.. => true,
            100 => (64..128).contains(&second),
            169 => second == 254,
            172 => (16..32).contains(&second),
            192 => second == 168 || second == 0 && (third == 0 || third == 2),
            198 => (18..20).contains(&second) || second == 51 && third == 100,
            203 => second == 0 && third == 113,
            _ => false,
        };
        !special
    };
    match address {
        IpAddr::V4(a) => v4(a),
        IpAddr::V6(a) => {
            let s = a.segments();
            let inside = Ipv4Addr::from((u32::from(s[6]) << 16) | u32::from(s[7]));
            match s {
                [0, 0, 0, 0, 0, 0xffff, ..] | [0x64, 0xff9b, 0, 0, 0, 0, ..] => v4(inside),
                [0x2002, high, low, ..] => v4(Ipv4Addr::from((u32::from(high) << 16) | u32::from(low))),
                [0x2001, 0xdb8, ..] => false,
                // Only this eighth is given out to the open internet.
                [first, ..] => first & 0xe000 == 0x2000,
            }
        }
    }
}

/// Looks names up, and refuses those that lead into this computer or its network: a name can be pointed anywhere.
#[derive(Debug)]
struct OnlyPublic(DefaultResolver);

impl Resolver for OnlyPublic {
    fn resolve(&self, uri: &Uri, config: &ureq::config::Config, timeout: NextTimeout) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let found = self.0.resolve(uri, config, timeout)?;
        // The person's own proxy may well stand next door. Behind it, it is the one who looks names up.
        let proxy = config.proxy().is_some_and(|p| uri == p.uri());
        if proxy || found.iter().all(|a| public(a.ip())) { Ok(found) } else { Err(ureq::Error::HostNotFound) }
    }
}

fn over_the_network(agent: &Agent, out: &Out) -> Result<In, String> {
    let url = out.url.as_str();
    let wrong = |e: ureq::Error| match e {
        ureq::Error::Timeout(_) => "It took too long to answer.".to_string(),
        ureq::Error::HostNotFound => "Its address wasn't found.".into(),
        ureq::Error::Tls(_) | ureq::Error::NativeTls(_) => "It couldn't prove who it is.".into(),
        _ => "It couldn't be reached.".into(),
    };
    let answer = match out.body {
        Some(body) => {
            let mut request = agent.post(url).config().timeout_global(Some(out.wait)).build();
            for (name, value) in &out.headers {
                request = request.header(*name, *value);
            }
            request.send(body)
        }
        None => {
            let mut request = agent.get(url).config().timeout_global(Some(out.wait)).build();
            for (name, value) in &out.headers {
                request = request.header(*name, *value);
            }
            request.call()
        }
    };
    let (parts, body) = answer.map_err(wrong)?.into_parts();
    let headers = parts.headers.iter().filter_map(|(n, v)| Some((n.as_str().to_string(), v.to_str().ok()?.to_string()))).collect();
    Ok(In { status: parts.status.as_u16(), headers, body: Box::new(body.into_reader()) })
}

/// Reads at most `most` bytes, as they are after unpacking.
fn read(mut from: impl Read, most: usize, until: Instant, stop: &AtomicBool) -> Result<Vec<u8>, String> {
    let mut out = vec![];
    let mut part = [0; 16 * 1024];
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err("The search was stopped.".into());
        }
        if Instant::now() > until {
            return Err("It took too long to answer.".into());
        }
        match from.read(&mut part) {
            Ok(0) => return Ok(out),
            Ok(n) => out.extend_from_slice(&part[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return Err("Its answer broke off.".into()),
        }
        if out.len() > most {
            return Err("Its answer was too large.".into());
        }
    }
}

/// Whether a source wants to be left alone, and for how long if it says so.
fn wants_quiet(answer: &In) -> Option<Option<Duration>> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let after = answer.header("retry-after").map(|text| {
        let date = || jiff::fmt::rfc2822::parse(text).ok().map(|t| t.timestamp().as_second() - now);
        text.trim().parse::<i64>().ok().or_else(date)
    });
    // GitHub says 403 and when a new hour begins.
    let used_up = answer.status == 403 && answer.header("x-ratelimit-remaining") == Some("0");
    let reset = used_up.then(|| answer.header("x-ratelimit-reset")?.parse::<i64>().ok().map(|at| at - now)).flatten();
    let refused = matches!(answer.status, 429 | 503) || used_up || after.is_some() && !(300..400).contains(&answer.status);
    refused.then(|| after.flatten().or(reset).map(|s| Duration::from_secs(s.max(0) as u64)))
}

/// How long an answer may be used again.
fn keep(says: Option<&str>, least: u64) -> Duration {
    let says = says.unwrap_or_default().to_lowercase();
    let mut parts = says.split(',').map(str::trim);
    if parts.clone().any(|p| p == "no-store") {
        return Duration::ZERO;
    }
    let age = parts.find_map(|p| p.strip_prefix("max-age=")?.parse().ok()).unwrap_or(0);
    Duration::from_secs(age.max(least)).min(LONGEST_KEPT)
}

/// Stack Exchange says in the answer itself how long it wants quiet.
fn backoff(answer: &[u8]) -> Option<u64> {
    serde_json::from_slice::<serde_json::Value>(answer).ok()?.get("backoff")?.as_u64()
}

#[cfg(test)]
mod tests;

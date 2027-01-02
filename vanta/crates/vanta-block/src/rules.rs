//! The rules, ready to be asked. Built or opened on a worker thread, then shared with the windows as an `Arc`.
use crate::lists::{LISTS, List, What, as_written, in_the_engines_words, meant_for_us, open_hides, unpack};
use adblock::{
    Engine, FilterSet,
    cosmetic_filter_cache::UrlSpecificResources,
    filters::cosmetic::CosmeticFilterError,
    lists::{FilterParseError, ParseOptions, parse_filter},
    request::Request,
    resources::{PermissionMask, Resource},
    sourcemap::FilterRuleDebugInfo,
};
use base64::{Engine as _, prelude::BASE64_STANDARD};
use std::{
    collections::HashSet,
    net::{IpAddr, Ipv4Addr},
    sync::LazyLock,
};
use url::{Host, Url};

/// What a page asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The page itself, in a tab.
    Page,
    /// A page inside a page.
    Frame,
    Script,
    Style,
    Image,
    Font,
    Media,
    Fetch,
    Socket,
    Object,
    /// Sent off without waiting for an answer.
    Ping,
    /// The engine's own report about a page that broke its rules.
    Report,
    /// A window or tab that a page opens.
    Popup,
    Other,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Kind::Page => "document",
            Kind::Frame => "subdocument",
            Kind::Script => "script",
            Kind::Style => "stylesheet",
            Kind::Image => "image",
            Kind::Font => "font",
            Kind::Media => "media",
            Kind::Fetch => "xmlhttprequest",
            Kind::Socket => "websocket",
            Kind::Object => "object",
            Kind::Ping => "ping",
            Kind::Report => "csp_report",
            Kind::Popup => "popup",
            Kind::Other => "other",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Level {
    Off,
    /// What the lists say.
    #[default]
    Standard,
    /// Also nothing that only reports to another site, and no website reaching into the home network.
    Strict,
}

#[derive(Clone, Copy, Debug)]
pub struct Ask<'a> {
    pub url: &'a str,
    /// The address of the tab, as the engine knows it. While a page is coming, the address it is coming from.
    pub page: &'a str,
    /// The address of the frame that asks, when that isn't the page itself and it is known.
    pub frame: Option<&'a str>,
    pub kind: Kind,
    /// `GET`, `POST` and so on.
    pub method: &'a str,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Allow,
    Block(Why),
    /// Answer with this instead: a harmless copy, so that the page doesn't break over what is missing.
    StandIn(Why, StandIn),
}

/// Which rule said so, and the list it stands in.
#[derive(Clone, Debug, PartialEq)]
pub struct Why {
    pub rule: String,
    pub from: &'static str,
    pub what: What,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StandIn {
    pub mime: String,
    pub body: Vec<u8>,
}

/// The name of the person's own rules, where a list would have its own.
pub const OWN: &str = "Your own rules";
const STRICT: &str = "Strict";

pub struct Rules {
    engine: Engine,
    /// The lists in it, in the order the engine counts them.
    from: Vec<&'static str>,
    /// `gmx.*`: the sites that rules name whatever their ending is. The engine compares such a name letter by letter.
    endless: HashSet<String>,
    /// Two sets with the same mark are the same.
    pub mark: String,
}

fn options(trusted: bool) -> ParseOptions {
    ParseOptions { permissions: PermissionMask::from_bits(trusted.into()), ..Default::default() }
}

/// uBlock Origin's scripts and stand-ins.
fn scripts() -> Vec<Resource> {
    unpack(include_bytes!("../res/scripts.bin"))
}

/// One bad line of the person's own rules, counted from 1.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Wrong {
    pub line: usize,
    pub why: String,
}

/// The longest rule in the real lists has 17,490 letters; a person's own needs far fewer.
const LONGEST_RULE: usize = 2000;

/// The engine reads these and nothing happens.
pub(crate) const CANT: &[&str] = &["$csp=", ",csp=", "$removeparam=", ",removeparam=", ":others(", ":shadow(", ":matches-media(", ":watch-attr(", ":matches-prop("];

const LONGEST_ADDRESS: usize = 64 << 10;

/// What is wrong with the person's own rules. Everything else in them works.
pub fn check(own: &str) -> Vec<Wrong> {
    static KNOWN: LazyLock<(HashSet<String>, HashSet<String>)> = LazyLock::new(|| {
        let (mut all, mut trusted) = (HashSet::new(), HashSet::new());
        for s in scripts().into_iter().filter(|s| s.kind.supports_scriptlet_injection()) {
            for name in s.aliases.iter().chain([&s.name]).map(|n| n.trim_end_matches(".js").to_string()) {
                if s.permission.to_bits() != 0 {
                    trusted.insert(name.clone());
                }
                all.insert(name);
            }
        }
        (all, trusted)
    });
    let wrong = |line: &str| {
        if line.len() > LONGEST_RULE {
            return Some(format!("longer than {LONGEST_RULE} letters"));
        }
        let line = in_the_engines_words(line);
        match parse_filter(&line, false, options(false)) {
            Ok(_) => {
                if let Some(cant) = CANT.iter().find(|cant| line.contains(*cant)) {
                    return Some(format!("VANTA can't do “{}”", cant.trim_matches(['$', ',', '=', '('])));
                }
                let script = line.split_once("##+js(")?.1;
                let name = script.split([',', ')']).next().unwrap_or_default().trim().trim_matches(['"', '\'']).trim_end_matches(".js");
                if KNOWN.1.contains(name) {
                    return Some(format!("only uBlock Origin's own lists may use “{name}”"));
                }
                (!KNOWN.0.contains(name)).then(|| format!("there is no script called “{name}”"))
            }
            Err(FilterParseError::Empty | FilterParseError::Comment | FilterParseError::Cosmetic(CosmeticFilterError::GenericUnhide)) => None,
            Err(FilterParseError::Network(why)) => Some(why.to_string()),
            Err(FilterParseError::Cosmetic(why)) => Some(why.to_string()),
            Err(why) => Some(why.to_string()),
        }
    };
    own.lines().enumerate().filter_map(|(at, line)| Some(Wrong { line: at + 1, why: wrong(line)? })).collect()
}

/// Whether the engine can use this line, for judging whole lists.
pub(crate) fn usable(line: &str) -> bool {
    parse_filter(line, false, options(true)).is_ok()
}

impl Rules {
    pub(crate) fn build<'a>(lists: impl IntoIterator<Item = (&'static List, &'a str)>, own: &str, mark: String) -> Rules {
        let own: String = own.lines().filter(|l| l.len() <= LONGEST_RULE).flat_map(|l| [l, "\n"]).collect();
        let lists = lists.into_iter().map(|(list, text)| (list.title, list.trusted, text)).chain([(OWN, false, own.as_str())]);
        let lists: Vec<_> = lists.map(|(title, trusted, text)| (title, trusted, meant_for_us(text))).collect();
        // `#@#.box` takes a hiding rule back for every site. The engine can do that only for one site, so the rule goes here.
        let back: HashSet<String> = lists.iter().flat_map(|(.., text)| text.lines()).filter_map(|l| l.strip_prefix("#@#")).map(str::to_string).collect();
        let endless = lists.iter().flat_map(|(.., text)| text.lines()).filter(|l| l.contains(".*") && !l.contains("##"));
        let endless = endless.flat_map(sites).map(|s| s.trim_start_matches('~')).filter(|s| s.ends_with(".*")).map(str::to_string).collect();
        // Keeps each rule's own words beside it, about 6 MB with the standard lists.
        let mut set = FilterSet::new(true);
        let mut from = vec![];
        for (title, trusted, mut text) in lists {
            if text.lines().any(|l| taken_back(l, &back)) {
                text = text.lines().filter(|l| !taken_back(l, &back)).flat_map(|l| [l, "\n"]).collect();
            }
            text += &open_hides(&text);
            set.add_filter_list(text, options(trusted));
            from.push(title);
        }
        Self::with(Engine::new_with_filter_set(set), Head { mark, from, endless })
    }

    fn with(mut engine: Engine, Head { mark, from, endless }: Head) -> Rules {
        engine.use_resources(scripts());
        Rules { engine, from, endless, mark }
    }

    /// For `open`: a line about the rules, then the rules.
    pub(crate) fn kept(&self) -> Vec<u8> {
        let mut file = serde_json::to_vec(&(&self.mark, &self.from, &self.endless)).unwrap_or_default();
        file.push(b'\n');
        file.extend(self.engine.serialize());
        file
    }

    /// Nothing if it has another mark or is damaged, which the engine's checksum finds.
    pub(crate) fn open(kept: &[u8], mark: &str) -> Option<Rules> {
        let line = kept.iter().position(|b| *b == b'\n')?;
        let (own, from, endless): (String, Vec<String>, HashSet<String>) = serde_json::from_slice(&kept[..line]).ok()?;
        let from = from.iter().map(|n| LISTS.iter().map(|l| l.title).chain([OWN]).find(|t| t == n)).collect::<Option<_>>()?;
        let mut engine = Engine::default();
        (own == mark && engine.deserialize(&kept[line + 1..]).is_ok()).then(|| Self::with(engine, Head { mark: own, from, endless }))
    }

    /// How many rules of each list are in use, and how many the engine couldn't take.
    pub fn count(&self) -> Vec<(&'static str, usize, usize)> {
        let sources = self.engine.get_debug_info().source_info;
        let count = |s: &adblock::engine::SourceInfo| (s.network_filter_count + s.cosmetic_filter_count) as usize;
        self.from.iter().zip(&sources).map(|(from, s)| (*from, count(s), s.parse_error as usize)).collect()
    }

    pub fn ask(&self, level: Level, ask: &Ask) -> Answer {
        if level == Level::Off {
            return Answer::Allow;
        }
        // Chromium allows 2 MB. They have to be read in full for every question, while the window waits.
        let ask = &Ask { url: ask.url.get(..LONGEST_ADDRESS).unwrap_or(ask.url), ..*ask };
        // A page that is on its way belongs to nobody but itself.
        let by = match ask.frame.and_then(web).or(web(ask.page)) {
            _ if ask.kind == Kind::Page => ask.url,
            Some(page) => page,
            None if ask.page.is_empty() => ask.url,
            // An empty window that a page opened: everything in it is from elsewhere.
            None => "",
        };
        let Ok(request) = Request::new(ask.url, by, ask.kind.word(), ask.method) else { return Answer::Allow };
        if level == Level::Strict && let Some(why) = strict(ask, by, &request) {
            return Answer::Block(why);
        }
        let mut said = self.engine.check_network_request(&request);
        if let Some((host, open)) = self.open_ending(by) {
            // Each of the two questions has only one of the names, and a rule may leave the other one out.
            let elsewhere = |rule: &mut FilterRuleDebugInfo| {
                rule.raw_line.as_deref().is_some_and(|l| sites(l).filter_map(|s| s.strip_prefix('~')).any(|s| ends(&host).chain(ends(&open)).any(|e| e == s)))
            };
            said.important &= said.filter.take_if(elsewhere).is_none();
            said.exception.take_if(elsewhere);
            let again = Request::new_preparsed(&request.url, &request.hostname, &open, ask.kind.word(), request.is_third_party, ask.method);
            let mut more = self.engine.check_network_request_subset(&again, said.filter.is_some(), false);
            more.important &= more.filter.take_if(elsewhere).is_none();
            more.exception.take_if(elsewhere);
            if said.filter.is_none() && !more.important && more.filter.is_some() {
                // An exception may name the site in full.
                said.exception = self.engine.check_network_request_subset(&request, true, false).exception;
            }
            said.filter = said.filter.or(more.filter);
            said.exception = said.exception.or(more.exception);
            said.redirect = said.redirect.or(more.redirect);
            said.important |= more.important;
        }
        if !said.should_block() {
            return Answer::Allow;
        }
        let rule = said.filter.unwrap_or_default();
        let at = rule.source_location.and_then(|at| self.from.get(at.source_index as usize).copied());
        // The engine joins rules that differ in little, and then no longer knows the list.
        let what = LISTS.iter().find(|l| Some(l.title) == at).map_or(What::Other, |l| l.names);
        let why = Why { rule: rule.raw_line.as_deref().map(as_written).unwrap_or_default().into(), from: at.unwrap_or("The lists"), what };
        match said.redirect.as_deref().and_then(stand_in) {
            Some(stand_in) if ask.kind != Kind::Popup && ask.kind != Kind::Page => Answer::StandIn(why, stand_in),
            _ => Answer::Block(why),
        }
    }

    /// The host of a page, and its name with an open ending (`live.news.*`), if any rule uses one that fits.
    fn open_ending(&self, url: &str) -> Option<(String, String)> {
        let parsed = adblock::url_parser::parse_url(url)?;
        let ending = parsed.domain().split_once('.')?.1;
        let open = format!("{}*", parsed.hostname().strip_suffix(ending)?);
        ends(&open).any(|e| self.endless.contains(e)).then(|| (parsed.hostname().to_string(), open.clone()))
    }

    /// What is hidden on this page and runs in it.
    pub(crate) fn page(&self, url: &str) -> UrlSpecificResources {
        self.engine.url_cosmetic_resources(url)
    }

    /// The general hiding rules for classes and ids a page really uses; sending all of them would cost every page megabytes.
    pub(crate) fn later(&self, classes: &[String], ids: &[String], except: &HashSet<String>) -> Vec<String> {
        self.engine.hidden_class_id_selectors(classes, ids, except)
    }
}

struct Head {
    mark: String,
    from: Vec<&'static str>,
    endless: HashSet<String>,
}

/// What a rule says about the sites it is for: `a.com`, `~b.com`, `c.*`.
fn sites(line: &str) -> impl Iterator<Item = &str> {
    let options = line.rsplit_once('$').map_or("", |(_, options)| options).split(',');
    options.filter_map(|o| o.strip_prefix("domain=").or(o.strip_prefix("from="))).flat_map(|s| s.split('|'))
}

/// `a.b.c`, `b.c`, `c`.
fn ends(host: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(host), |h| Some(h.split_once('.')?.1))
}

fn taken_back(line: &str, back: &HashSet<String>) -> bool {
    !line.starts_with('!') && line.split_once("##").is_some_and(|(_, selector)| back.contains(selector))
}

/// The address of a web page. `blob:https://a.example/1`, which a page made itself, is one of its site.
pub(crate) fn web(url: &str) -> Option<&str> {
    let url = url.strip_prefix("blob:").unwrap_or(url);
    (url.starts_with("https://") || url.starts_with("http://")).then_some(url)
}

/// `data:image/gif;base64,…`, as the engine hands it over.
fn stand_in(data: &str) -> Option<StandIn> {
    let (mime, body) = data.strip_prefix("data:")?.split_once(";base64,")?;
    Some(StandIn { mime: mime.into(), body: BASE64_STANDARD.decode(body).ok()? })
}

fn strict(ask: &Ask, by: &str, request: &Request) -> Option<Why> {
    let why = |rule: &str| Some(Why { rule: rule.into(), from: STRICT, what: What::Other });
    if matches!(ask.kind, Kind::Ping | Kind::Report) && request.is_third_party {
        return why("a report to another site");
    }
    // A link or an address someone opens is their own choice.
    if !matches!(ask.kind, Kind::Page | Kind::Popup) && at_home(ask.url) && !at_home(by) {
        return why("a website reaching into your home network");
    }
    None
}

/// An address of this computer or of the network it is in, as far as the address itself says so.
fn at_home(url: &str) -> bool {
    // The last one is what providers and private networks between computers use.
    let home = |ip: Ipv4Addr| ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified() || (ip.octets()[0] == 100 && ip.octets()[1] & 0xc0 == 64);
    match Url::parse(url).ok().filter(|u| matches!(u.scheme(), "http" | "https" | "ws" | "wss")).as_ref().and_then(Url::host) {
        // A name of one word is never one of the internet.
        Some(Host::Domain(name)) => name.trim_end_matches('.').rsplit_once('.').is_none_or(|(_, end)| matches!(end, "localhost" | "local" | "lan" | "internal" | "home")) || name.trim_end_matches('.').ends_with(".home.arpa"),
        Some(Host::Ipv4(ip)) => home(ip),
        Some(Host::Ipv6(ip)) => match ip.to_canonical() {
            IpAddr::V4(ip) => home(ip),
            IpAddr::V6(ip) => ip.is_loopback() || ip.is_unspecified() || ip.is_unique_local() || ip.is_unicast_link_local(),
        },
        None => false,
    }
}

//! Sources that want a key. It is the person's own, or it stays with a service (`vanta-index serve`) that asks for them; then only
//! the service sees who asked what. Every one of them is asked once for a search, so the service can hand on the answer as it is.
use super::{CHANGED, Setup, about, address, cut, each, found, json, link, names, picture, text, when};
use crate::source::{Ask, Reply, Request, Source};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use url::Url;
use vanta_core::api::search::{Group, Note, Safe, Search, SearchKind, Source as About};

/// What a service is sent.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Question {
    pub search: Search,
    /// The person's own order, in the language of Goggles.
    pub goggles: Vec<String>,
}

struct Provider {
    about: fn() -> About,
    /// What it is asked, with the key. Nothing when it has nothing to do with the question.
    ask: fn(&Ask, &str) -> Option<Request>,
    read: fn(&Ask, &Value) -> Result<Reply, String>,
    /// A key alone isn't enough: nobody has read its terms.
    unread: Option<&'static str>,
}

const PROVIDERS: &[Provider] = &[
    Provider { about: brave, ask: ask_brave, read: read_brave, unread: None },
    Provider { about: mojeek, ask: ask_mojeek, read: read_mojeek, unread: Some("Its terms have to be read first: mojeek.com/about/legal/api-terms.html") },
    Provider { about: openverse, ask: ask_openverse, read: read_openverse, unread: None },
];

enum Way {
    None,
    Key(String),
    Service(Url),
}

struct Keyed {
    provider: &'static Provider,
    way: Way,
}

/// The address of a service, if it is one.
fn service(setup: &Setup) -> Option<Url> {
    let url = Url::parse(setup.service.trim()).ok()?;
    (url.scheme() == "https" && url.domain().is_some_and(|d| d.contains('.')) && url.username().is_empty() && url.query().is_none()).then_some(url)
}

/// A key has nothing in it that could end the header or the address it goes into.
fn is_key(key: &str) -> bool {
    (8..=500).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_graphic())
}

pub(super) fn all(setup: &Setup) -> Vec<Arc<dyn Source>> {
    let keyed = PROVIDERS.iter().map(|provider| {
        let key = setup.keys.get(&(provider.about)().id).map(|k| k.trim().to_string()).filter(|k| is_key(k));
        let way = key.map(Way::Key).or_else(|| service(setup).map(Way::Service)).unwrap_or(Way::None);
        Arc::new(Keyed { provider, way }) as Arc<dyn Source>
    });
    keyed.collect()
}

/// For the service: what a provider has to be asked for somebody, and the ids it can have keys for.
pub fn request(id: &str, ask: &Ask, key: &str) -> Option<Request> {
    let provider = PROVIDERS.iter().find(|p| (p.about)().id == id && p.unread.is_none())?;
    (provider.ask)(ask, key)
}

/// Every provider whose terms were read, by id.
pub fn ids() -> Vec<String> {
    PROVIDERS.iter().filter(|p| p.unread.is_none()).map(|p| (p.about)().id).collect()
}

impl Source for Keyed {
    fn about(&self) -> About {
        let about = (self.provider.about)();
        let (sees, needs) = match &self.way {
            Way::None => (about.sees, Some("It needs a key of your own, or a service that has one.".to_string())),
            Way::Key(_) => (format!("{} And it knows whose key it is.", about.sees), None),
            Way::Service(_) => ("The service you chose gets your words and this computer's internet address, and passes on only the words.".into(), None),
        };
        About { sees, needs: self.provider.unread.map(String::from).or(needs), ..about }
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        if !had.is_empty() {
            return vec![];
        }
        let id = (self.provider.about)().id;
        let request = match &self.way {
            Way::None => None,
            Way::Key(key) => (self.provider.ask)(ask, key),
            Way::Service(at) => (self.provider.ask)(ask, "").map(|_| {
                // Where the person is stays here: the providers don't need it.
                let search = Search { near: None, lens: None, ..ask.search.clone() };
                let body = serde_json::to_vec(&Question { search, goggles: ask.goggles.to_vec() }).unwrap_or_default();
                let json = ("Content-Type".to_string(), "application/json".to_string());
                Request { headers: vec![json], body: Some(body), ..Request::get(format!("{}/v1/ask/{id}", at.as_str().trim_end_matches('/'))) }
            }),
        };
        request.into_iter().collect()
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        (self.provider.read)(ask, &json(had.first().ok_or(CHANGED)?)?)
    }
}

fn header(name: &str, value: &str) -> (String, String) {
    (name.into(), value.into())
}

/// The countries Brave can look in. Kuwait isn't one.
const BRAVES: &str = "AR AU AT BE BR CA CL DK FI FR DE GR HK IN ID IT JP KR MY MX NL NZ NO CN PL PT PH RU SA ZA ES SE CH TW TR GB US";

fn brave() -> About {
    About { filters: names(&["date", "language", "region", "safe"]), ..about("brave", "Brave Search", &[SearchKind::Web, SearchKind::News, SearchKind::Videos], "Results from Brave Search", "https://search.brave.com/") }
}

fn ask_brave(ask: &Ask, key: &str) -> Option<Request> {
    let (search, query) = (ask.search, ask.query);
    // Dates have a parameter of their own. Everything else it understands as VANTA does.
    let words: Vec<&str> = query.text.split_whitespace().filter(|w| !["before:", "after:"].iter().any(|o| w.to_lowercase().starts_with(o))).take(50).collect();
    let words = words.join(" ");
    let (words, page) = (cut(&words, 400), search.page.saturating_sub(1));
    if words.trim().is_empty() || page > 9 {
        return None;
    }
    let (path, count) = match search.kind {
        SearchKind::Web => ("web", "20"),
        SearchKind::News => ("news", "50"),
        SearchKind::Videos => ("videos", "20"),
        _ => return None,
    };
    let region = query.region.as_deref().unwrap_or("ALL");
    let country = if BRAVES.split(' ').any(|c| c == region) { region } else { "ALL" };
    let safe = match search.safe {
        Safe::Strict => "strict",
        Safe::Moderate => "moderate",
        Safe::Off => "off",
    };
    let (offset, fresh) = (page.to_string(), (query.from.is_some() || query.to.is_some()).then(|| format!("{}to{}", crate::time::day(query.from.unwrap_or(0.0)), crate::time::day(query.to.unwrap_or(ask.now)))));
    let mut asked = vec![("q", words), ("count", count), ("offset", &offset), ("country", country), ("safesearch", safe), ("text_decorations", "false")];
    let language = query.language.as_deref().unwrap_or(query.speaks);
    if ["ar", "en", "fr", "de", "es", "it", "tr", "ru", "nl", "pl", "sv", "hi"].contains(&language) {
        asked.push(("search_lang", language));
    }
    if search.as_typed {
        asked.push(("spellcheck", "0"));
    }
    if let Some(fresh) = &fresh {
        asked.push(("freshness", fresh));
    }
    // It takes three at the most and refuses a fourth.
    asked.extend(ask.goggles.iter().take(3).map(|g| ("goggles", g.as_str())));
    let mut headers = vec![header("X-Subscription-Token", key), header("Accept", "application/json")];
    if region != "ALL" {
        headers.push(header("X-Loc-Country", region));
    }
    Some(Request { headers, ..Request::get(address(&format!("https://api.search.brave.com/res/v1/{path}/search"), &asked)) })
}

/// Its results stay together, in its own order and apart from VANTA's: whether they may be mixed is to be asked in writing first.
fn read_brave(ask: &Ask, answer: &Value) -> Result<Reply, String> {
    let list = if ask.search.kind == SearchKind::Web { &answer["web"]["results"] } else { &answer["results"] };
    // Without any result the part is missing.
    let items = if list.is_null() && answer["query"].is_object() {
        vec![]
    } else {
        each(list, |r| {
            let url = link(r["url"].as_str()?)?;
            // A publisher may have asked not to show its title.
            let title = Some(text(&r["title"], 200)).filter(|t| !t.is_empty()).unwrap_or_else(|| text(&r["meta_url"]["hostname"], 200));
            let mut item = found(url, title, text(&r["description"], 400))?;
            item.date = r["page_age"].as_str().and_then(when);
            item.length = r["video"]["duration"].as_str().and_then(seconds);
            Some(item)
        })?
    };
    let unknown = ask.query.region.as_deref().is_some_and(|r| !BRAVES.split(' ').any(|c| c == r));
    let notes = if unknown { vec![Note { kind: "region".into(), what: "Brave Search".into(), count: 0 }] } else { vec![] };
    let more = answer["query"]["more_results_available"].as_bool() == Some(true) && ask.search.page < 10;
    Ok(Reply { groups: vec![Group { kind: ask.search.kind, after: 0, items }], notes, more, ..Default::default() })
}

/// `1:02:03`
fn seconds(text: &str) -> Option<u32> {
    let parts: Option<Vec<u32>> = text.split(':').map(|p| p.parse().ok().filter(|n| *n < 1000)).collect();
    parts.filter(|p| p.len() <= 3).map(|p| p.into_iter().fold(0, |all, n| all * 60 + n))
}

fn mojeek() -> About {
    About { filters: names(&["language", "region", "safe"]), ..about("mojeek", "Mojeek", &[SearchKind::Web], "Results from Mojeek", "https://www.mojeek.com/") }
}

fn ask_mojeek(ask: &Ask, key: &str) -> Option<Request> {
    let (words, page) = (super::spoken(ask), ask.search.page.max(1) - 1);
    if words.is_empty() || page > 9 {
        return None;
    }
    let from = (page * 10 + 1).to_string();
    let safe = if ask.search.safe == Safe::Off { "0" } else { "1" };
    let sites = ask.query.sites.iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(",");
    let mut asked = vec![("api_key", key), ("q", words.as_str()), ("fmt", "json"), ("t", "10"), ("s", &from), ("safe", safe)];
    if let Some(language) = &ask.query.language {
        asked.push(("lb", language));
    }
    if let Some(region) = &ask.query.region {
        asked.push(("rb", region));
    }
    if !sites.is_empty() {
        asked.push(("fi", &sites));
    }
    Some(Request { headers: vec![header("Accept", "application/json")], ..Request::get(address("https://api.mojeek.com/search", &asked)) })
}

fn read_mojeek(_: &Ask, answer: &Value) -> Result<Reply, String> {
    let answer = &answer["response"];
    let items = each(&answer["results"], |r| {
        let mut item = found(link(r["url"].as_str()?)?, text(&r["title"], 200), text(&r["desc"], 400))?;
        item.date = r["timestamp"].as_f64().filter(|s| *s > 0.0).map(|s| s * 1000.0);
        Some(item)
    })?;
    Ok(Reply { more: items.len() >= 10, items, ..Default::default() })
}

fn openverse() -> About {
    let sees = "It gets your words and this computer's internet address. Its pictures are loaded from there too.";
    About { sees: sees.into(), filters: names(&["size", "shape", "licence"]), ..about("openverse", "Openverse", &[SearchKind::Images], "Made using Openverse, but not endorsed by it", "https://openverse.org/") }
}

fn ask_openverse(ask: &Ask, key: &str) -> Option<Request> {
    let (words, page) = (super::Said::of(ask).thing(), ask.search.page.max(1));
    if words.is_empty() || page > 10 || !ask.query.sites.is_empty() {
        return None;
    }
    let (page, filters) = (page.to_string(), &ask.search.filters);
    let mut asked = vec![("q", words.as_str()), ("page_size", "20"), ("page", &page), ("mature", "false")];
    let chosen = |name: &str, all: &[&'static str]| filters.get(name).and_then(|v| all.iter().find(|a| **a == v.as_str()).copied());
    if let Some(shape) = chosen("shape", &["square", "wide", "tall"]) {
        asked.push(("aspect_ratio", shape));
    }
    if let Some(size) = chosen("size", &["small", "medium", "large"]) {
        asked.push(("size", size));
    }
    Some(Request { headers: vec![header("Authorization", &format!("Bearer {key}"))], ..Request::get(address("https://api.openverse.org/v1/images/", &asked)) })
}

fn read_openverse(ask: &Ask, answer: &Value) -> Result<Reply, String> {
    let items = each(&answer["results"], |r| {
        let licence = match (r["license"].as_str()?, text(&r["license_version"], 10)) {
            ("cc0", version) => format!("CC0 {version}"),
            ("pdm", _) => "Public domain".into(),
            (name, version) => format!("CC {} {version}", clean_licence(name)?),
        };
        let picture = picture(r["thumbnail"].as_str()?, r["url"].as_str().unwrap_or_default(), (r["width"].as_u64(), r["height"].as_u64()), text(&r["creator"], 100), licence.trim().into())?;
        let item = found(link(r["foreign_landing_url"].as_str()?)?, text(&r["title"], 200), String::new())?;
        Some(vanta_core::api::search::Found { picture: Some(picture), ..item })
    })?;
    let more = answer["page_count"].as_u64().unwrap_or(0) > u64::from(ask.search.page.max(1));
    Ok(Reply { items, more, ..Default::default() })
}

fn clean_licence(name: &str) -> Option<String> {
    (name.len() <= 12 && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')).then(|| name.to_uppercase())
}

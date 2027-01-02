//! The external sources. Each one is a `crate::source::Source`; what each may be asked, and how, is in `docs/SEARCH-SOURCES.md`.
mod code;
pub mod here;
pub mod keyed;
mod money;
#[cfg(feature = "net")]
pub mod net;
mod news;
mod others;
mod says;
mod talk;
mod weather;
mod wikimedia;

pub use says::says;

use crate::{
    index::cut,
    source::{Ask, Fetch, Request, Source},
    words,
};
use serde_json::Value;
use std::{
    collections::HashMap,
    sync::{Arc, atomic::AtomicBool},
};
use url::Url;
use vanta_core::api::{
    Id, Millis,
    search::{Found, Picture, SearchKind, Source as About, Words},
};

/// Where the results page may load pictures from, for its content policy.
pub const PICTURES: &[&str] = &["https://upload.wikimedia.org", "https://thumb.wikimedia.org", "https://api.openverse.org"];

/// What the program knows that a source may need. All of it may be empty.
#[derive(Debug, Clone, Default)]
pub struct Setup {
    /// A web or email address where the person running this can be reached. Some sources demand one.
    pub contact: String,
    /// The person's own keys by the id of the source, from protected storage.
    pub keys: HashMap<Id, String>,
    /// Address of a `vanta-index serve` that keeps keys for its people, like `https://search.example.org`.
    pub service: String,
}

/// Every source, those that are off too.
pub fn all(setup: &Setup) -> Vec<Arc<dyn Source>> {
    let contact = setup.contact.trim();
    let mut all: Vec<Arc<dyn Source>> = vec![
        Arc::new(wikimedia::Wikipedia),
        Arc::new(wikimedia::Wikidata),
        Arc::new(wikimedia::Wiktionary),
        Arc::new(wikimedia::Commons),
        Arc::new(news::GlobalVoices),
        Arc::new(talk::HackerNews),
        Arc::new(code::Github),
        Arc::new(code::Npm),
        Arc::new(weather::OpenMeteo),
        Arc::new(money::Frankfurter),
        Arc::new(money::ExchangeApi),
        Arc::new(code::Crates { contact: contact.into() }),
        Arc::new(others::FoodFacts { contact: contact.into() }),
        Arc::new(news::Gdelt),
        Arc::new(others::Sepia),
        Arc::new(talk::StackExchange),
    ];
    all.extend(keyed::all(setup));
    all
}

/// Sends nothing to anybody.
pub struct Nobody;

impl Fetch for Nobody {
    fn fetch(&self, _: &Id, _: &Request, _: &AtomicBool) -> Result<Vec<u8>, String> {
        Err("Nothing outside is asked here.".into())
    }
}

/// An answer in a form nobody here knows: the source changed it, or it isn't the source that answered.
pub const CHANGED: &str = "Its answer has a form that isn't known here.";
const WORDS_SEEN: &str = "It gets your words and this computer's internet address.";
/// No more of one answer is ever looked at.
const MOST: usize = 50;

fn about(id: &str, name: &str, kinds: &[SearchKind], credit: &str, link: &str) -> About {
    About {
        id: id.into(),
        name: name.into(),
        kinds: kinds.to_vec(),
        on: true,
        sees: WORDS_SEEN.into(),
        credit: credit.into(),
        link: link.into(),
        ..Default::default()
    }
}

fn names(all: &[&str]) -> Vec<String> {
    all.iter().map(|n| n.to_string()).collect()
}

/// An address with what was asked safely in it.
fn address(base: &str, asked: &[(&str, &str)]) -> String {
    Url::parse_with_params(base, asked).map(String::from).unwrap_or_default()
}

/// The same with one more step in its path, whatever signs are in it.
fn below(base: &str, step: &str) -> String {
    let Ok(mut url) = Url::parse(base) else { return String::new() };
    if let Ok(mut path) = url.path_segments_mut() {
        path.pop_if_empty().push(step);
    }
    url.into()
}

fn json(answer: &[u8]) -> Result<Value, String> {
    serde_json::from_slice(answer).map_err(|_| CHANGED.into())
}

/// Reads every entry of a list. When there are some and none of them can be read, the source has changed its form.
fn each<T>(list: &Value, read: impl FnMut(&Value) -> Option<T>) -> Result<Vec<T>, String> {
    let list = list.as_array().ok_or(CHANGED)?;
    let out: Vec<T> = list.iter().take(MOST).filter_map(read).collect();
    if out.is_empty() && !list.is_empty() { Err(CHANGED.into()) } else { Ok(out) }
}

/// A text in an answer, cleaned.
fn text(value: &Value, most: usize) -> String {
    value.as_str().map(|t| clean(t, most)).unwrap_or_default()
}

/// Text from outside without its marks and hidden signs, at most so many letters long.
fn clean(text: &str, most: usize) -> String {
    let mut out = String::new();
    let (mut rest, mut count, mut space) = (text, 0, false);
    while let Some(c) = rest.chars().next() {
        let mut c = c;
        let mut long = c.len_utf8();
        if c == '<' && rest[1..].starts_with(|n: char| n.is_ascii_alphabetic() || n == '/' || n == '!') {
            let name: String = rest[1..].trim_start_matches('/').chars().take_while(char::is_ascii_alphanumeric).take(12).collect::<String>().to_lowercase();
            // What is in these isn't text.
            let end = match name.as_str() {
                "script" | "style" if !rest.starts_with("</") => rest[1..].to_ascii_lowercase().find(&format!("</{name}")).map(|n| n + 1),
                _ => rest.find('>').map(|n| n + 1),
            };
            let Some(end) = end else { break };
            space |= matches!(name.as_str(), "br" | "p" | "div" | "li" | "ul" | "ol" | "dd" | "dt" | "tr" | "td" | "th" | "h1" | "h2" | "h3" | "h4");
            rest = &rest[end..];
            continue;
        }
        if c == '&'
            && let Some((sign, end)) = entity(rest)
        {
            (c, long) = (sign, end);
        }
        rest = &rest[long..];
        if c.is_whitespace() {
            space = true;
            continue;
        }
        if c.is_control() || matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}' | '\u{61c}' | '\u{fffc}'..='\u{ffff}') {
            continue;
        }
        if std::mem::take(&mut space) && !out.is_empty() {
            out.push(' ');
            count += 1;
        }
        if count >= most {
            out.push('…');
            return out;
        }
        out.push(c);
        count += 1;
    }
    out
}

/// `&amp;` and the like at the beginning of a text, and how long it is.
fn entity(text: &str) -> Option<(char, usize)> {
    let end = text.bytes().take(12).position(|b| b == b';')?;
    let name = &text[1..end];
    let sign = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "ndash" => '–',
        "mdash" => '—',
        "hellip" => '…',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "laquo" => '«',
        "raquo" => '»',
        name => {
            let number = name.strip_prefix('#')?;
            let code = number.strip_prefix(['x', 'X']).map_or_else(|| number.parse().ok(), |hex| u32::from_str_radix(hex, 16).ok());
            char::from_u32(code?)?
        }
    };
    Some((sign, end + 1))
}

fn plain(text: String) -> Vec<Words> {
    vec![Words { text, hit: false }]
}

/// An address on the web that a person may be led to.
fn link(text: &str) -> Option<String> {
    let url = Url::parse(text.trim()).ok().filter(|u| matches!(u.scheme(), "https" | "http"))?;
    let good = url.domain().is_some_and(|d| d.contains('.')) && url.username().is_empty() && url.password().is_none();
    let url = String::from(url);
    (good && url.len() <= 2000).then_some(url)
}

/// The same on one site or below it, when everything a source gives has to be there.
fn link_on(text: &str, site: &str) -> Option<String> {
    let url = link(text).filter(|u| u.starts_with("https://"))?;
    let host = Url::parse(&url).ok()?.host_str()?.to_string();
    (host == site || host.strip_suffix(site).is_some_and(|h| h.ends_with('.'))).then_some(url)
}

/// A picture the page may show, which is only from the places in `PICTURES`.
fn picture(small: &str, full: &str, size: (Option<u64>, Option<u64>), author: String, licence: String) -> Option<Picture> {
    let small = link(small).filter(|s| PICTURES.iter().any(|p| s.strip_prefix(p).is_some_and(|rest| rest.starts_with('/'))))?;
    let side = |n: Option<u64>| n.and_then(|n| u32::try_from(n).ok()).filter(|n| *n <= 100_000).unwrap_or(0);
    Some(Picture { small, full: link(full).unwrap_or_default(), width: side(size.0), height: side(size.1), author, licence })
}

/// A result, when it has a title and leads somewhere.
fn found(url: String, title: String, snippet: String) -> Option<Found> {
    let url = link(&url)?;
    (!title.is_empty()).then(|| Found { url, title: plain(title), snippet: plain(snippet), ..Default::default() })
}

/// A moment as sources write it: `2026-12-30T10:00:00Z`, `Wed, 30 Dec 2026 10:00:00 +0000`, `2026-12-30`.
fn when(text: &str) -> Option<Millis> {
    use jiff::{Timestamp, civil::DateTime, fmt::rfc2822, tz::TimeZone};
    let text = text.trim();
    let at = text.parse::<Timestamp>().ok();
    let at = at.or_else(|| rfc2822::parse(text).ok().map(|t| t.timestamp()));
    let at = at.or_else(|| Some(text.parse::<DateTime>().ok()?.to_zoned_datetime(TimeZone::UTC).ok()?.timestamp()));
    at.map(|t| t.as_millisecond() as Millis)
}

/// The words of a question that don't say what kind of answer is wanted, as they were typed.
struct Said {
    /// As it was typed, and its plain form.
    words: Vec<(String, String)>,
}

impl Said {
    fn of(ask: &Ask) -> Said {
        let text = cut(&ask.query.plain, 300);
        Said { words: words::split(text).into_iter().map(|w| (text[w.at.clone()].to_string(), w.exact)).collect() }
    }

    /// Takes one of these out (`capital of|عاصمه`, in the plain form), the longest first, and says which.
    fn take<'a>(&mut self, cues: &'a str) -> Option<&'a str> {
        let mut cues: Vec<&str> = cues.split('|').collect();
        cues.sort_by_key(|c| std::cmp::Reverse(c.split(' ').count()));
        cues.into_iter().find(|cue| {
            let parts: Vec<&str> = cue.split(' ').collect();
            let at = self.words.windows(parts.len()).position(|w| w.iter().zip(&parts).all(|(w, p)| w.1 == *p));
            at.is_some_and(|at| self.words.drain(at..at + parts.len()).count() > 0)
        })
    }

    fn take_all(&mut self, cues: &str) {
        while self.take(cues).is_some() {}
    }

    /// What is left, without the small words around it: `the capital of France` without `capital` is `France`.
    fn thing(mut self) -> String {
        let small = |w: &(String, String)| words::is_small(&w.1);
        while self.words.last().is_some_and(small) {
            self.words.pop();
        }
        let from = self.words.iter().position(|w| !small(w)).unwrap_or(0);
        self.words[from..].iter().map(|w| w.0.as_str()).collect::<Vec<_>>().join(" ")
    }
}

/// `site:` and `filetype:` leave room for a source that only has pages of these sites.
fn has_site(ask: &Ask, sites: &[&str]) -> bool {
    let below = |a: &str, b: &str| a == b || a.strip_suffix(b).is_some_and(|rest| rest.ends_with('.'));
    let any = |site: &str| sites.iter().any(|s| below(s, site) || below(site, s));
    ask.query.files.is_empty() && (ask.query.sites.is_empty() || ask.query.sites.iter().any(|s| any(&s.0)))
}

/// The person named one of these sites.
fn names_site(ask: &Ask, sites: &[&str]) -> bool {
    !ask.query.sites.is_empty() && has_site(ask, sites)
}

fn word_count(ask: &Ask) -> usize {
    ask.query.parts().map(|p| p.words.len()).sum()
}

/// The words for a source that knows quotes and `-`.
fn spoken(ask: &Ask) -> String {
    let said = |part: &crate::understand::Part, sign: &str| {
        let words: Vec<&str> = part.words.iter().filter_map(|w| ask.query.text.get(w.at.clone())).collect();
        let quotes = if part.exact || words.len() > 1 { "\"" } else { "" };
        format!("{sign}{quotes}{}{quotes}", words.join(" ").replace('"', ""))
    };
    let all = ask.query.parts().map(|p| said(p, "")).chain(ask.query.none.iter().map(|p| said(p, "-")));
    cut(&all.collect::<Vec<_>>().join(" "), 300).to_string()
}

#[cfg(test)]
mod tests;

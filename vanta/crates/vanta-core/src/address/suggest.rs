//! The list under the address bar, and the completion inside it.
use super::{Engines, Go, page_key, read, show, show_text};
use crate::{
    api::{
        Id, Millis,
        address::{Suggestion, SuggestionKind, Suggestions},
        bookmarks::Bookmark,
        history::Page,
        tabs::Tab,
    },
    calc,
    fuzzy::{Entry, Query},
    settings::{Settings, search},
};
use std::collections::HashMap;

/// What suggestions are made from. Everything but `searches` is on this computer.
pub struct Sources<'a> {
    /// The open tabs that can be switched to: this kind of window's, without the current one.
    pub tabs: &'a [&'a Tab],
    /// What `store::history::matching` found for this text. In a Ghost window too: looking is fine, keeping isn't.
    pub pages: &'a [Page],
    pub bookmarks: &'a [Bookmark],
    /// The engine's own suggestions for this text. Empty until they arrive, and then the first item stays as it was.
    pub searches: &'a [String],
    pub settings: &'a Settings,
    pub now: Millis,
}

const MOST: usize = 8;

/// How much a page matters to the person: visits count, typed ones five times, and a month halves them.
pub fn frecency(visits: u32, typed: u32, last: Millis, now: Millis) -> f64 {
    let days = ((now - last) / 86_400_000.0).max(0.0);
    (f64::from(visits) + 4.0 * f64::from(typed)) * 0.5f64.powf(days / 30.0)
}

/// `complete` is false while the person deletes.
pub fn suggest(text: &str, complete: bool, from: &Sources) -> Suggestions {
    let engines = Engines::from(from.settings);
    let typed = text.trim_start();
    let mut out = Suggestions { text: text.into(), ..Default::default() };
    if typed.trim().is_empty() {
        let mut known = known(from);
        known.sort_by(|a, b| b.worth.total_cmp(&a.worth));
        out.items = known.into_iter().filter(|k| k.kind != SuggestionKind::Tab).take(MOST).map(Known::item).collect();
        return out;
    }
    let known = known(from);
    let completion = complete.then(|| complete_address(typed, &known, from.settings)).flatten();
    let first = match completion {
        Some((url, inline)) => {
            out.inline = Some(inline).filter(|rest| !rest.is_empty());
            Some(go(&url, &known))
        }
        None => match read(typed, &engines) {
            Go::To { url, .. } => Some(go(&url, &known)),
            Go::Search { url, words, .. } => Some(search_item(words, url)),
            Go::Refused(_) => None,
        },
    };
    let searching = first.as_ref().is_some_and(|f| f.kind == SuggestionKind::Search);
    let first_key = first.as_ref().map(|f| page_key(&f.url));
    out.items.extend(first);
    if let Some(answer) = calc::answer(typed) {
        out.items.push(Suggestion { kind: SuggestionKind::Answer, title: answer.text, url: answer.copy, ..blank() });
    }

    let query = Query::strict(engines.pick(typed).1);
    let mut found: Vec<(f64, &Known)> = known
        .iter()
        // The page Enter opens isn't worth a second line, unless that line switches to its tab.
        .filter(|k| k.kind == SuggestionKind::Tab || Some(&k.key) != first_key.as_ref())
        .filter_map(|k| {
            let fit = query.score(&Entry::new(&[&k.title, &k.shown]))?;
            Some((f64::from(fit) / 1000.0 * (1.0 + (1.0 + k.worth).ln()), k))
        })
        .collect();
    if query.is_empty() {
        found.clear();
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));

    // Words for a search leave half of the list to the engine, when it has anything to say.
    let searches: Vec<Suggestion> = from
        .searches
        .iter()
        .filter(|words| out.items.first().is_none_or(|f| f.title.to_lowercase() != words.to_lowercase()))
        .map(|words| {
            let engine = engines.pick(typed).0;
            search_item(words.clone(), engine.url.replace("%s", &super::encode(words)))
        })
        .collect();
    let room = MOST - out.items.len();
    let kept = searches.len().min(if searching { room / 2 } else { 2 });
    out.items.extend(found.into_iter().take(room - kept).map(|(_, k)| k.clone().item()));
    let room = MOST - out.items.len();
    out.items.extend(searches.into_iter().take(room));
    out
}

/// One page, from wherever it is known. An open tab wins over a bookmark, a bookmark over history.
#[derive(Clone)]
struct Known {
    kind: SuggestionKind,
    key: String,
    title: String,
    url: String,
    shown: String,
    icon: Option<String>,
    tab: Option<Id>,
    worth: f64,
    /// Been there often enough, or on purpose, to be completed.
    familiar: bool,
}

impl Known {
    fn item(self) -> Suggestion {
        let Known { kind, title, url, shown, icon, tab, .. } = self;
        let title = if title.trim().is_empty() { shown.clone() } else { title };
        Suggestion { kind, title, url, shown, icon, tab }
    }
}

fn known(from: &Sources) -> Vec<Known> {
    let mut all: Vec<Known> = vec![];
    let mut by_key: HashMap<String, usize> = HashMap::new();
    let mut add = |kind, title: &str, url: &str, icon: &Option<String>, tab: Option<Id>, worth: f64, familiar: bool| {
        let key = page_key(url);
        match by_key.get(&key) {
            Some(&at) => {
                let old = &mut all[at];
                old.worth += worth;
                old.familiar |= familiar;
                old.icon = old.icon.take().or_else(|| icon.clone());
            }
            None => {
                by_key.insert(key.clone(), all.len());
                let (title, url, icon) = (title.to_string(), url.to_string(), icon.clone());
                all.push(Known { kind, key, title, shown: show_text(&url), url, icon, tab, worth, familiar });
            }
        }
    };
    for t in from.tabs.iter().filter(|t| t.snoozed_until.is_none() && t.url != "vanta://newtab") {
        add(SuggestionKind::Tab, t.name.as_ref().unwrap_or(&t.title), &t.url, &t.icon, Some(t.id.clone()), 8.0, false);
    }
    for b in from.bookmarks {
        if let Some(url) = &b.url {
            add(SuggestionKind::Bookmark, &b.title, url, &b.icon, None, 5.0, true);
        }
    }
    for p in from.pages {
        let worth = frecency(p.visits, p.typed, p.last, from.now);
        add(SuggestionKind::History, &p.title, &p.url, &p.icon, None, worth, p.typed > 0 || p.visits > 2);
    }
    all
}

/// The address the text is the beginning of, and the rest of it. First the name of a site, then, once a `/` is typed,
/// its pages.
fn complete_address(typed: &str, known: &[Known], settings: &Settings) -> Option<(String, String)> {
    if !settings.get(&search::INLINE) || typed.ends_with(' ') || typed.starts_with('?') {
        return None;
    }
    let (scheme, rest) = match typed.split_once("://") {
        Some((scheme @ ("http" | "https"), rest)) => (Some(scheme), rest),
        Some(_) => return None,
        None => (None, typed),
    };
    let rest = rest.strip_prefix("www.").unwrap_or(rest);
    if rest.is_empty() || rest.contains(' ') {
        return None;
    }
    let to_host = !rest.contains('/');
    // The worth of every page of a site counts for the site.
    let mut best: HashMap<String, (f64, String)> = HashMap::new();
    for page in known.iter().filter(|k| k.familiar) {
        let Ok(url) = url::Url::parse(&page.url) else { continue };
        if !matches!(url.scheme(), "http" | "https") || scheme.is_some_and(|s| s != url.scheme()) {
            continue;
        }
        let shown = show(&page.url);
        let (text, target) = if to_host {
            (shown.host, url[..url::Position::BeforePath].to_string() + "/")
        } else {
            (shown.host + &shown.after, page.url.clone())
        };
        let fits = text.len() >= rest.len() && text.is_char_boundary(rest.len()) && {
            let (start, slash) = (&text[..rest.len()], rest.find('/').unwrap_or(rest.len()));
            start[..slash].eq_ignore_ascii_case(&rest[..slash]) && start[slash..] == rest[slash..]
        };
        if fits {
            let entry = best.entry(text).or_insert((0.0, target));
            entry.0 += page.worth;
        }
    }
    let by_worth = |a: &(String, (f64, String)), b: &(String, (f64, String))| {
        // The shorter one among equals, and never a random one.
        a.1.0.total_cmp(&b.1.0).then_with(|| b.0.len().cmp(&a.0.len())).then_with(|| b.0.cmp(&a.0))
    };
    let (text, (_, url)) = best.into_iter().max_by(by_worth)?;
    Some((url, text[rest.len()..].to_string()))
}

fn go(url: &str, known: &[Known]) -> Suggestion {
    let key = page_key(url);
    let page = known.iter().find(|k| k.key == key);
    let shown = show_text(url);
    let title = page.map(|p| p.title.clone()).filter(|t| !t.trim().is_empty()).unwrap_or_else(|| shown.clone());
    Suggestion { kind: SuggestionKind::Go, title, url: url.into(), shown, icon: page.and_then(|p| p.icon.clone()), tab: None }
}

fn search_item(words: String, url: String) -> Suggestion {
    Suggestion { title: words, url, ..blank() }
}

fn blank() -> Suggestion {
    let text = String::new;
    Suggestion { kind: SuggestionKind::Search, title: text(), url: text(), shown: text(), icon: None, tab: None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const NOW: Millis = 1.8e12;
    const DAY: Millis = 86_400_000.0;

    fn page(url: &str, title: &str, visits: u32, typed: u32, days: f64) -> Page {
        Page { url: url.into(), title: title.into(), visits, typed, last: NOW - days * DAY, icon: None }
    }
    struct World {
        tabs: Vec<Tab>,
        pages: Vec<Page>,
        bookmarks: Vec<Bookmark>,
        searches: Vec<String>,
        settings: Settings,
    }
    fn world() -> World {
        let tab = |id: &str, url: &str, title: &str| Tab { id: id.into(), url: url.into(), title: title.into(), ..Default::default() };
        World {
            tabs: vec![tab("t1", "https://github.com/rust-lang/rust", "rust-lang/rust"), tab("t2", "vanta://newtab", "New tab")],
            pages: vec![
                page("https://github.com/", "GitHub", 40, 12, 0.0),
                page("https://www.gitignore.io/", "gitignore", 90, 0, 400.0),
                page("http://router.lan/", "Router", 3, 2, 2.0),
                page("https://en.wikipedia.org/wiki/Rust", "Rust - Wikipedia", 2, 0, 1.0),
                page("https://github.com/rust-lang/rust", "rust-lang/rust", 9, 0, 1.0),
                page("https://github.com/rust-lang/cargo", "cargo", 9, 1, 1.0),
            ],
            bookmarks: vec![
                Bookmark { title: "The Rust book".into(), url: Some("https://doc.rust-lang.org/book/".into()), ..Default::default() },
                Bookmark { title: "Rust folder".into(), ..Default::default() },
            ],
            searches: vec![],
            settings: Settings::default(),
        }
    }
    impl World {
        fn ask(&self, text: &str, complete: bool) -> Suggestions {
            let tabs: Vec<&Tab> = self.tabs.iter().collect();
            let (pages, bookmarks, searches, settings) = (&self.pages, &self.bookmarks, &self.searches, &self.settings);
            suggest(text, complete, &Sources { tabs: &tabs, pages, bookmarks, searches, settings, now: NOW })
        }
        fn kinds(&self, text: &str) -> Vec<(SuggestionKind, String)> {
            self.ask(text, true).items.into_iter().map(|i| (i.kind, i.title)).collect()
        }
    }

    #[test]
    fn a_known_site_is_completed_and_enter_goes_there() {
        let w = world();
        let s = w.ask("git", true);
        assert_eq!(s.inline.as_deref(), Some("hub.com"));
        assert_eq!(s.items[0].url, "https://github.com/");
        assert_eq!(s.items[0].title, "GitHub");
        let s = w.ask("GitHub.com/rust-lang/c", true);
        assert_eq!((s.inline.as_deref(), s.items[0].url.as_str()), (Some("argo"), "https://github.com/rust-lang/cargo"));
        let s = w.ask("router", true);
        assert_eq!((s.inline.as_deref(), s.items[0].url.as_str()), (Some(".lan"), "http://router.lan/"), "http stays http");
        let s = w.ask("github.com", true);
        assert_eq!((s.inline, s.items[0].kind), (None, SuggestionKind::Go));
    }

    #[test]
    fn nothing_is_completed_while_deleting_or_after_a_space_or_when_turned_off() {
        let mut w = world();
        for (text, complete) in [("git", false), ("git ", true), ("?git", true), ("git sta", true), ("ftp://git", true)] {
            let s = w.ask(text, complete);
            assert_eq!(s.inline, None, "{text}");
        }
        assert_eq!(w.ask("git", false).items[0].kind, SuggestionKind::Search);
        w.settings.set("search.inline", &json!(false)).unwrap();
        assert_eq!(w.ask("git", true).inline, None);
        assert_eq!(w.ask("en.wiki", true).inline, None, "a page seen twice through links isn't familiar");
    }

    #[test]
    fn places_are_merged_and_an_open_tab_wins() {
        let mut w = world();
        w.settings.set("search.inline", &json!(false)).unwrap();
        let s = w.ask("rust", true);
        let all: Vec<_> = s.items.iter().map(|i| (i.kind, i.url.as_str())).collect();
        assert_eq!(all[0].0, SuggestionKind::Search);
        assert_eq!(all[1], (SuggestionKind::Tab, "https://github.com/rust-lang/rust"));
        assert_eq!(s.items[1].tab.as_deref(), Some("t1"));
        assert_eq!(all.iter().filter(|(_, url)| url.ends_with("/rust-lang/rust")).count(), 1, "{all:?}");
        assert!(all.contains(&(SuggestionKind::Bookmark, "https://doc.rust-lang.org/book/")));
        assert!(all.contains(&(SuggestionKind::History, "https://en.wikipedia.org/wiki/Rust")));
    }

    #[test]
    fn the_engines_words_fill_in_without_moving_the_first_line() {
        let mut w = world();
        w.settings.set("search.inline", &json!(false)).unwrap();
        let before = w.ask("rust", true).items[0].clone();
        w.searches = ["rust", "Rust language", "rust game", "rust remover", "rust color"].map(String::from).to_vec();
        let s = w.ask("rust", true);
        assert_eq!(s.items[0], before);
        assert_eq!(s.items.len(), MOST);
        let searches: Vec<_> = s.items[1..].iter().filter(|i| i.kind == SuggestionKind::Search).map(|i| &i.title).collect();
        assert_eq!(searches, ["Rust language", "rust game", "rust remover"], "the same words aren't repeated");
    }

    #[test]
    fn sums_are_answered_and_code_is_not_offered() {
        let w = world();
        assert_eq!(w.kinds("2+2")[1], (SuggestionKind::Answer, "4".into()));
        assert!(w.kinds("javascript:alert(1)").is_empty());
    }

    #[test]
    fn nothing_typed_gives_the_pages_used_most() {
        let w = world();
        let s = w.ask("", true);
        assert_eq!(s.items[0].title, "GitHub");
        assert!(s.inline.is_none() && s.items.iter().all(|i| i.kind != SuggestionKind::Tab));
    }

    #[test]
    fn old_visits_fade() {
        assert!(frecency(90, 0, NOW - 400.0 * DAY, NOW) < frecency(1, 0, NOW, NOW));
        assert_eq!(frecency(1, 1, NOW + DAY, NOW), 5.0, "a clock that was wrong doesn't count against a page");
    }
}

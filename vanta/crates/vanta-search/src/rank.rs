//! Puts results in order, VANTA's own and those of every source by the same rules. Every factor is in `weights`.
use crate::{
    index::{Entry, apart, bare_title, site_and_path},
    look::{Clause, Hit, Sought},
    rules::{Ruled, Rules},
    understand::{Field, Query, Want},
    weights::{self, Factor},
    words::{self, Word},
};
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
};
use vanta_core::{
    address::page_key,
    api::{
        Id, Millis,
        search::{Found, Offer, SearchKind},
    },
};

/// What the order depends on besides the words.
pub struct Scene<'a> {
    pub query: &'a Query,
    pub sought: &'a Sought,
    pub kind: SearchKind,
    /// The person's country.
    pub region: Option<&'a str>,
    /// Where `near` is.
    pub origin: Option<(f64, f64)>,
    pub now: Millis,
    pub rules: &'a Rules,
}

/// A result being judged. One from a source has what the source said; `entry.id` is 0 then.
#[derive(Debug, Clone, Default)]
pub struct Item {
    pub entry: Entry,
    /// The same for every spelling of its address.
    pub key: String,
    /// The text of a page of the index, or a source's snippet.
    pub text: String,
    pub offer: Option<Offer>,
    title: Vec<Word>,
    names: Vec<Vec<Word>>,
    address: Vec<Word>,
    pub(crate) body: Vec<Word>,
    /// Which words of `body` are a heading, for each one.
    heads: Vec<Range<usize>>,
    /// Who found it, and for external sources at which place, from 0.
    pub sources: Vec<(Id, Option<usize>)>,
    pub parts: Vec<(Factor, f64)>,
    pub score: f64,
    /// What a lens says about it.
    pub ruled: Option<Ruled>,
    /// How much it has of the words that matter, 0 to 1.
    pub covers: f64,
    /// It has each of them in some form.
    pub has_all: bool,
}

impl Item {
    pub fn new(entry: Entry, text: String, source: Id, order: Option<usize>) -> Item {
        // The name of a site is also what stands before its `.com`, on its front page.
        let label = if is_front(&entry.url) { main_label(&entry.host) } else { "" };
        let mut item = Item {
            title: words::split(bare_title(&entry.title, &entry.site, &entry.host)),
            names: entry.names.iter().map(String::as_str).chain([label]).map(words::split).filter(|n| !n.is_empty()).collect(),
            address: words::split(&vanta_core::address::show_text(&entry.url)),
            sources: vec![(source, order)],
            key: page_key(&entry.url),
            entry,
            ..Item::default()
        };
        item.read(text);
        item
    }

    /// From an external source.
    pub fn from(found: &Found, kind: SearchKind, source: Id, order: usize, standing: Option<f64>) -> Item {
        let join = |words: &[vanta_core::api::search::Words]| words.iter().map(|w| w.text.as_str()).collect::<String>();
        let entry = Entry {
            url: found.url.clone(),
            title: join(&found.title),
            kind,
            language: found.language.as_deref().map(crate::index::language),
            host: site_and_path(&found.url).0,
            date: found.date,
            standing: standing.unwrap_or(weights::UNKNOWN_STANDING),
            place: found.place.clone(),
            picture: found.picture.clone(),
            length: found.length,
            ..Entry::default()
        };
        Item { offer: found.offer.clone(), ..Item::new(entry, join(&found.snippet), source, Some(order)) }
    }

    /// The text of a page of the index is read only when the page has a chance.
    pub fn read(&mut self, text: String) {
        self.body = words::split(&text);
        let word_at = |at: usize| self.body.partition_point(|w| w.at.start < at);
        let lines = text.split_inclusive('\n').scan(0, |at, line| Some((std::mem::replace(at, *at + line.len()), line)));
        self.heads = lines.filter(|(_, l)| l.starts_with("# ")).map(|(at, l)| word_at(at)..word_at(at + l.len())).collect();
        self.text = text;
    }

    fn part(&mut self, factor: Factor, value: f64) {
        if value != 0.0 {
            self.parts.push((factor, value * factor.weight()));
        }
    }

    /// Judges the result. `whole` is false for a first look without the text: then the text gets the benefit of the doubt.
    pub fn judge(&mut self, scene: &Scene, whole: bool) {
        let (query, sought) = (scene.query, scene.sought);
        self.parts.clear();
        let hits = |words: &[Word]| sought.hits(words);
        let (title, address, body) = (hits(&self.title), hits(&self.address), hits(&self.body));
        let names: Vec<Vec<Hit>> = self.names.iter().map(|n| hits(n)).collect();

        let total: f64 = sought.clauses.iter().map(|c| c.weight).sum();
        let best = |lists: &[&[Hit]]| -> Vec<f64> {
            let mut best = vec![0.0f64; sought.clauses.len()];
            for hit in lists.iter().copied().flatten() {
                if let Some(b) = best.get_mut(hit.clause) {
                    *b = b.max(hit.fit);
                }
            }
            best
        };
        let share = |best: &[f64]| -> f64 {
            if total <= 0.0 { 0.0 } else { best.iter().zip(&sought.clauses).map(|(b, c)| b * c.weight).sum::<f64>() / total }
        };
        let (named, _) = (names.iter().map(Vec::as_slice).chain([title.as_slice()]).map(|h| (share(&best(&[h])), h)))
            .fold((0.0, title.as_slice()), |a, b| if b.0 > a.0 { b } else { a });
        let everywhere: Vec<&[Hit]> = names.iter().map(Vec::as_slice).chain([title.as_slice(), &address, &body]).collect();
        let mut there = best(&everywhere);
        // Mentioned once in a long page is there, but hardly what the page is about.
        let mut about = best(&everywhere[..everywhere.len() - 1]);
        let often = often(&body, self.body.len(), sought);
        for hit in &body {
            if let Some(b) = about.get_mut(hit.clause) {
                *b = b.max(hit.fit * (0.7 + 0.3 * often[hit.clause]));
            }
        }
        if !whole {
            // The index found it, so the words are there; only how well isn't known yet.
            there.iter_mut().chain(&mut about).for_each(|b| *b = b.max(0.75));
        }
        let strong: f64 = sought.strong().map(|(_, c)| c.weight).sum();
        self.covers = if strong > 0.0 { sought.strong().map(|(n, c)| there[n] * c.weight).sum::<f64>() / strong } else { share(&there) };
        self.has_all = sought.strong().all(|(n, _)| there[n] > 0.0);
        self.part(Factor::Words, share(&about).powi(2));
        self.part(Factor::Title, named);

        let exact_name = self.names.iter().zip(&names).chain([(&self.title, &title)]).map(|(words, hits)| sameness(words, hits, sought)).fold(0.0, f64::max);
        self.part(Factor::Whole, exact_name);

        if whole {
            let inside = |head: &Range<usize>| body.iter().filter(|h| head.contains(&h.at)).copied().collect::<Vec<Hit>>();
            // Only what the title doesn't say already: a manual repeats its name in every heading.
            let more = |head: &Range<usize>| share(&best(&[&title, &inside(head)])) - share(&best(&[&title]));
            self.part(Factor::Heads, self.heads.iter().map(more).fold(0.0, f64::max));
            self.part(Factor::Text, share(&often));
            self.part(Factor::Close, [&title, &body].map(|h| closeness(h, sought).max(run(h, sought))).into_iter().fold(0.0, f64::max));
        }
        self.part(Factor::Address, share(&best(&[&address])));

        // A front page whose name was typed. `facebook login` counts: the cue is weak.
        let label = main_label(&self.entry.host);
        let typed: String = sought.strong().filter_map(|(_, c)| Some(c.forms.first()?.words.iter().map(|w| w.0.as_str()).collect::<String>())).collect();
        let official = if self.entry.official && exact_name > 0.9 {
            1.0
        } else if !typed.is_empty() && typed == label && is_front(&self.entry.url) {
            // Anybody can buy an address like `kuwait-hotels.com`, so it counts as much as the site is known.
            self.entry.standing
        } else {
            0.0
        };
        self.part(Factor::Official, official);
        self.part(Factor::Standing, self.entry.standing);

        let news = query.wants(Want::News) || self.entry.kind == SearchKind::News;
        if let Some(date) = self.entry.date
            && (query.wants(Want::Fresh) || news)
        {
            let days = ((scene.now - date) / 86_400_000.0).max(0.0);
            self.part(Factor::Fresh, 0.5f64.powf(days / if news { weights::NEWS_DAYS } else { weights::PAGE_DAYS }));
        }
        if query.language.is_none()
            && let Some(language) = &self.entry.language
        {
            // Who asks in Arabic mostly reads English too, and a name in Latin letters says little about the language.
            self.part(Factor::Language, if language == query.speaks { 1.0 } else if language == "en" { 0.0 } else { -1.0 });
        }
        let region = query.region.as_deref().or(scene.region);
        if let Some(region) = region {
            let ending = self.entry.host.rsplit('.').next().unwrap_or_default();
            let local = query.place.is_some() || query.wants(Want::Near) || query.wants(Want::Buy);
            let value = match self.entry.region.as_deref() {
                Some(r) if r == region => 1.0,
                _ if ending.eq_ignore_ascii_case(region) => 1.0,
                Some(_) if local => -0.7,
                _ => 0.0,
            };
            self.part(Factor::Region, value);
        }
        if let (Some(from), Some(place)) = (scene.origin, &self.entry.place)
            && (query.wants(Want::Near) || query.place.is_some())
        {
            self.part(Factor::Near, 1.0 / (1.0 + kilometres(from, (place.latitude, place.longitude)) / weights::NEAR_KM));
        }
        self.part(Factor::Fits, if fits(query, &self.entry, &self.title) { 1.0 } else { 0.0 });

        let places = self.sources.iter().filter_map(|s| s.1);
        self.part(Factor::Order, places.map(|n| 1.0 / (1.0 + n as f64 * 0.2)).fold(0.0, f64::max));
        self.part(Factor::Agreed, if self.sources.len() > 1 { 1.0 } else { 0.0 });
        self.part(Factor::You, f64::from(scene.rules.weight(&self.entry.host)));
        self.ruled = scene.rules.judge(&self.entry.url, &self.entry.title, &self.text);
        self.part(Factor::Lens, self.ruled.as_ref().map_or(0.0, |r| f64::from(r.strength)));
        self.score = self.parts.iter().map(|p| p.1).sum();
    }

    /// Nothing is there that may not be, and everything that was put in quotes is. Of a source's page only its title, address and
    /// snippet are known, so there `inbody:` can't be told.
    pub fn allows(&self, sought: &Sought) -> bool {
        let whole: Vec<(Field, Vec<Hit>)> = [(Field::Title, &self.title), (Field::Body, &self.body), (Field::Address, &self.address)]
            .into_iter()
            .map(|(field, words)| (field, sought.hits(words)))
            .chain(self.names.iter().map(|n| (Field::Title, sought.hits(n))))
            .collect();
        let there = |n: usize, field: Field| {
            whole.iter().any(|(at, hits)| {
                let counts = match field {
                    Field::Any => true,
                    Field::Page => *at != Field::Address,
                    field => *at == field,
                };
                counts && hits.iter().any(|h| h.clause == n)
            })
        };
        let forbidden = sought.none.iter().enumerate().any(|(n, c)| there(sought.clauses.len() + n, c.field));
        let whole_page = self.entry.id != 0;
        let can_tell = |c: &Clause| whole_page || c.exact || !matches!(c.field, Field::Body | Field::Page);
        let missing = sought.clauses.iter().enumerate().any(|(n, c)| c.must && can_tell(c) && !there(n, c.field));
        !forbidden && !missing
    }

    /// Its title or one of its names is what was asked and not a word more: `git-am` is another thing than `git`.
    pub fn is_it(&self, sought: &Sought) -> bool {
        self.names.iter().take(self.entry.names.len()).chain([&self.title]).any(|words| {
            let hits = sought.hits(words);
            let covered = |n: usize| hits.iter().any(|h| (h.at..h.at + h.long).contains(&n));
            sought.strong().all(|(n, _)| hits.iter().any(|h| h.clause == n)) && words.iter().enumerate().all(|(n, w)| covered(n) || matches!(w.exact.as_str(), "a" | "an" | "the"))
        })
    }

    /// Moved by the person or by the lens.
    pub fn moved(&self) -> bool {
        self.parts.iter().any(|(f, _)| matches!(f, Factor::You | Factor::Lens))
    }
}

/// How nearly a title is what was asked and nothing else, 0 to 1. Saying it twice makes it less so.
fn sameness(words: &[Word], hits: &[Hit], sought: &Sought) -> f64 {
    let mut covered = vec![false; words.len()];
    let mut found = vec![0.0f64; sought.clauses.len()];
    for hit in hits {
        if let Some(f) = found.get_mut(hit.clause) {
            if *f == 0.0 {
                covered[hit.at..hit.at + hit.long].fill(true);
            }
            *f = f.max(hit.fit);
        }
    }
    let strong: f64 = sought.strong().map(|(_, c)| c.weight).sum();
    let has: f64 = sought.strong().map(|(n, c)| c.weight * if found[n] > 0.0 { 1.0 } else { 0.0 }).sum();
    // `The Avenues` is `avenues`, but `git am` isn't quite `git`.
    let content: f64 = words.iter().zip(&covered).map(|(w, covered)| match w.exact.as_str() {
        "a" | "an" | "the" if !covered => 0.0,
        small if !covered && words::is_small(small) => 0.5,
        _ => 1.0,
    }).sum();
    if strong <= 0.0 || content == 0.0 {
        return 0.0;
    }
    (has / strong).powi(2) * covered.iter().filter(|c| **c).count() as f64 / content
}

/// How much a text is about each clause, 0 to 1: every further mention counts less, and long texts need more of them.
fn often(hits: &[Hit], long: usize, sought: &Sought) -> Vec<f64> {
    let mut times = vec![0.0f64; sought.clauses.len()];
    for hit in hits {
        if let Some(t) = times.get_mut(hit.clause) {
            *t += hit.fit;
        }
    }
    let slow = 1.2 * (0.4 + 0.6 * (long as f64 / 400.0).min(8.0));
    times.into_iter().map(|t| t / (t + slow)).collect()
}

/// 1 when all strong clauses stand side by side, less the further apart. Nothing for a question of one word.
fn closeness(hits: &[Hit], sought: &Sought) -> f64 {
    let strong: Vec<usize> = sought.strong().map(|(n, _)| n).collect();
    if strong.len() < 2 {
        return 0.0;
    }
    let mut last: HashMap<usize, usize> = HashMap::new();
    let mut best: f64 = 0.0;
    for hit in hits.iter().filter(|h| strong.contains(&h.clause)) {
        last.insert(hit.clause, hit.at);
        // From the nearest back: with each further clause the stretch grows.
        let mut places: Vec<usize> = last.values().copied().collect();
        places.sort_unstable_by(|a, b| b.cmp(a));
        places.dedup();
        for (n, place) in places.iter().enumerate().skip(1) {
            let apart = (hit.at - place) as f64 / n as f64;
            best = best.max((n + 1) as f64 / strong.len() as f64 / (1.0 + (apart - 1.0).max(0.0) * 0.25));
        }
        // One spelling stands for two typed words: `powershell`.
        if places.len() < last.len() {
            best = best.max(last.len() as f64 / strong.len() as f64);
        }
    }
    best.min(1.0)
}

/// The longest piece of what was typed that stands there word after word, small words too: `is not a function`. Under three words
/// it says nothing.
fn run(hits: &[Hit], sought: &Sought) -> f64 {
    // Where a piece ends: behind which word, and with which clause.
    let mut ends: HashMap<(usize, usize), usize> = HashMap::new();
    let mut longest = 0;
    for hit in hits.iter().filter(|h| h.clause < sought.clauses.len()) {
        let before = hit.clause.checked_sub(1).and_then(|c| ends.get(&(hit.at, c))).copied().unwrap_or(0);
        let end = ends.entry((hit.at + hit.long, hit.clause)).or_default();
        *end = (*end).max(before + 1);
        longest = longest.max(*end);
    }
    if longest < 3 { 0.0 } else { longest as f64 / sought.clauses.len() as f64 }
}

/// `/`, `/en/` or `/en-US/`
fn is_front(url: &str) -> bool {
    let path = site_and_path(url).1;
    let (language, country) = path.trim_matches('/').split_once(['-', '_']).unwrap_or((path.trim_matches('/'), ""));
    [language, country].iter().all(|p| matches!(p.len(), 0 | 2) && p.bytes().all(|b| b.is_ascii_alphabetic()))
}

/// `bbc` of `news.bbc.co.uk`.
fn main_label(host: &str) -> &str {
    family(host).split('.').next().unwrap_or_default()
}

/// The part of a host that one owner has: `bbc.co.uk` of `news.bbc.co.uk`.
pub fn family(host: &str) -> &str {
    let host = host.split(':').next().unwrap_or_default();
    let dots: Vec<usize> = host.rmatch_indices('.').map(|d| d.0).collect();
    let second = |from: usize, to: usize| matches!(&host[from + 1..to], "co" | "com" | "org" | "net" | "gov" | "edu" | "ac" | "or" | "ne" | "go" | "mil" | "sch");
    match dots.as_slice() {
        // `github.io` and the like give each of their sites to someone else.
        [last, before, rest @ ..] if second(*before, *last) && host.len() - last <= 3 || SHARED.iter().any(|s| host.ends_with(s)) => {
            rest.first().map_or(host, |at| &host[at + 1..])
        }
        [_, before, ..] => &host[before + 1..],
        _ => host,
    }
}
const SHARED: &[&str] = &[".github.io", ".gitlab.io", ".blogspot.com", ".wordpress.com", ".tumblr.com", ".substack.com", ".medium.com", ".netlify.app", ".vercel.app", ".pages.dev"];

pub fn kilometres(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (la, lb) = (a.0.to_radians(), b.0.to_radians());
    let half = ((lb - la) / 2.0).sin().powi(2) + la.cos() * lb.cos() * ((b.1 - a.1).to_radians() / 2.0).sin().powi(2);
    2.0 * 6371.0 * half.sqrt().clamp(0.0, 1.0).asin()
}

fn fits(query: &Query, entry: &Entry, title: &[Word]) -> bool {
    let has = |words: &[&str]| title.iter().any(|w| words.contains(&w.exact.as_str()));
    query.wants.iter().any(|(want, _)| match want {
        Want::HowTo => has(&["how", "guide", "tutorial", "install", "كيف", "كيفيه", "طريقه", "خطوات", "شرح", "دليل"]),
        Want::Error => has(&["error", "errors", "fix", "troubleshooting", "troubleshoot", "خطا", "حل", "مشكله", "مشاكل"]) || entry.kind == SearchKind::Discussions,
        Want::Definition | Want::Fact => !entry.short.is_empty(),
        Want::Near => entry.kind == SearchKind::Maps,
        Want::News => entry.kind == SearchKind::News,
        Want::Videos => entry.kind == SearchKind::Videos,
        Want::Pictures => entry.kind == SearchKind::Images,
        Want::Talk => entry.kind == SearchKind::Discussions,
        Want::Buy => entry.kind == SearchKind::Shopping,
        Want::Site => entry.official,
        Want::Download => has(&["download", "downloads", "install", "تحميل", "تنزيل"]),
        _ => false,
    })
}

/// The same page, or the same words on the same site.
pub fn same(a: &Item, b: &Item) -> bool {
    if a.key == b.key {
        return true;
    }
    if a.entry.kind != b.entry.kind || matches!(a.entry.kind, SearchKind::Images | SearchKind::Maps) {
        return false;
    }
    if a.entry.print != 0 && b.entry.print != 0 && a.entry.size >= 24 && b.entry.size >= 24 {
        return apart(a.entry.print, b.entry.print) <= 3;
    }
    let titles = a.title.len() >= 3 && a.title.iter().map(|w| &w.exact).eq(b.title.iter().map(|w| &w.exact));
    // `en.m.wikipedia.org` and `en.wikipedia.org`, but not the English and the Arabic page.
    let path = |i: &Item| site_and_path(&i.entry.url).1;
    titles && (family(&a.entry.host) == family(&b.entry.host) && path(a) == path(b) || overlap(&a.body, &b.body) > 0.6)
}

fn overlap(a: &[Word], b: &[Word]) -> f64 {
    if a.len() < 8 || b.len() < 8 {
        return 0.0;
    }
    let (a, b): (HashSet<&str>, HashSet<&str>) = (a.iter().map(|w| w.exact.as_str()).collect(), b.iter().map(|w| w.exact.as_str()).collect());
    // Of the shorter one: a snippet is a part of the page's text.
    a.intersection(&b).count() as f64 / a.len().min(b.len()) as f64
}

/// Adds one that may be there already. Returns false when it was: then the two are one result with both sources.
pub fn merge(items: &mut Vec<Item>, item: Item) -> bool {
    let Some(old) = items.iter_mut().find(|i| same(i, &item)) else {
        items.push(item);
        return true;
    };
    for source in item.sources {
        if !old.sources.iter().any(|s| s.0 == source.0) {
            old.sources.push(source);
        }
    }
    old.entry.date = old.entry.date.or(item.entry.date);
    old.entry.picture = old.entry.picture.take().or(item.entry.picture);
    old.offer = old.offer.take().or(item.offer);
    if old.entry.place.is_none() {
        old.entry.place = item.entry.place;
    }
    false
}

/// Puts judged items in order: the best first, but no site fills the page. `above` are the hosts that stand there already.
pub fn order(mut items: Vec<Item>, above: &[String], one_site: bool) -> Vec<Item> {
    items.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.entry.url.cmp(&b.entry.url)));
    if one_site {
        return items;
    }
    let mut times: HashMap<String, usize> = HashMap::new();
    for host in above {
        *times.entry(family(host).to_string()).or_default() += 1;
    }
    let mut out: Vec<Item> = Vec::with_capacity(items.len());
    let mut families: Vec<String> = items.iter().map(|i| family(&i.entry.host).to_string()).collect();
    while !items.is_empty() {
        let worth = |n: usize| {
            let more = (times.get(&families[n]).copied().unwrap_or(0) + 1).saturating_sub(weights::CROWD_FREE);
            items[n].score - more as f64 * weights::CROWD
        };
        // The first of equals, so the order of above stays. What comes far behind can't win: the loss is the same for all of a site.
        let best = (0..items.len().min(60)).fold(0, |a, b| if worth(b) > worth(a) { b } else { a });
        let item = items.remove(best);
        *times.entry(families.remove(best)).or_default() += 1;
        out.push(item);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::understand;
    use vanta_core::api::search::{Search, Weighed, Words};

    /// What is asked, then pages as address, title, text and standing in any order; returns the addresses in VANTA's order.
    fn ordered(asked: &str, pages: &[(&str, &str, &str, f64)]) -> Vec<String> {
        with(asked, pages.iter().map(entry).collect(), &Rules::default())
    }

    fn entry((url, title, text, standing): &(&str, &str, &str, f64)) -> (Entry, String) {
        let entry = Entry { url: url.to_string(), title: title.to_string(), host: site_and_path(url).0, standing: *standing, ..Default::default() };
        (entry, text.to_string())
    }

    fn with(asked: &str, pages: Vec<(Entry, String)>, rules: &Rules) -> Vec<String> {
        let query = understand::read(&Search { text: asked.into(), ..Default::default() });
        let sought = Sought::new(&query, None);
        let scene = Scene { query: &query, sought: &sought, kind: SearchKind::Web, region: Some("KW"), origin: None, now: 1_767_225_600_000.0, rules };
        let items = pages.into_iter().map(|(entry, text)| {
            let mut item = Item::new(entry, text, "vanta".into(), None);
            item.judge(&scene, true);
            item
        });
        order(items.collect(), &[], false).into_iter().map(|i| i.entry.url).collect()
    }

    #[test]
    fn the_better_page_comes_first() {
        let long = &format!("{} One tuple was faster. {}", "Something else is new and better. ".repeat(300), "More was done for other things. ".repeat(300));
        for (asked, best, worse) in [
            // The title before the text, however known the other one is.
            ("otter food", ("https://a.example/1", "What otters eat: food of the otter", "Fish and crabs.", 0.2), ("https://b.example/1", "My holiday", "We saw an otter. Later we had food.", 0.9)),
            // All the words before some.
            ("rust borrow checker", ("https://a.example/1", "The borrow checker", "Rust has a borrow checker.", 0.2), ("https://b.example/1", "Rust rust rust", "Rust is a language. Rust rust.", 1.0)),
            // A page about it before a long one that mentions it somewhere.
            ("python tuple", ("https://a.example/1", "Tuples", "A tuple of Python holds values. A tuple never changes.", 0.4), ("https://b.example/1", "What is new in Python", long, 0.7)),
            // A heading about it before the same words anywhere.
            ("read a file", ("https://a.example/1", "Input and output", "It is easy.\n# How to read a file\nOpen it first.", 0.4), ("https://b.example/1", "Input and output", "Open it first. Then read what is in a file, all of it.", 0.5)),
            // Close together before far apart.
            ("golden gate", ("https://a.example/1", "Bridges", "The Golden Gate is a strait.", 0.3), ("https://b.example/1", "Bridges", "The gate was open and behind it the field lay all golden in the sun.", 0.3)),
            // An error message, with the name of the thing in place of `undefined`.
            ("TypeError: undefined is not a function", ("https://a.example/1", "TypeError: \"x\" is not a function", "It was called like a function but is none.", 0.5), ("https://b.example/1", "TypeError: \"x\" is read-only", "It was undefined, and a function can not set it.", 0.5)),
            // As it was typed before another ending.
            ("news", ("https://a.example/1", "News", "News of the day.", 0.3), ("https://b.example/1", "New", "New things.", 0.3)),
            ("running", ("https://a.example/1", "Running", "Running is good.", 0.3), ("https://b.example/1", "Run", "Run well.", 0.3)),
            // The better known of equals.
            ("otters", ("https://a.example/1", "Otters", "About otters.", 0.8), ("https://b.example/1", "Otters", "About otters.", 0.2)),
            // The thing itself before something about it.
            ("kuwait", ("https://a.example/1", "Kuwait", "A country.", 0.5), ("https://b.example/1", "Kuwait hotels, Kuwait flights and Kuwait deals", "Kuwait Kuwait Kuwait.", 0.7)),
            ("الكويت", ("https://a.example/1", "الكويت", "الكويت دولة عربية.", 0.5), ("https://b.example/1", "فنادق في الكويت", "فنادق الكويت", 0.6)),
            ("git", ("https://a.example/1", "git", "Git keeps versions.", 0.4), ("https://b.example/1", "git-am", "git am applies patches to git.", 0.6)),
            // Arabic in any spelling.
            ("مدرسة السالميه", ("https://a.example/1", "مدرسه السالمية الثانوية", "", 0.3), ("https://b.example/1", "مدرسة حولي", "", 0.3)),
        ] {
            assert_eq!(ordered(asked, &[worse, best])[0], best.0, "{asked}");
            assert_eq!(ordered(asked, &[best, worse])[0], best.0, "{asked}");
        }
    }

    #[test]
    fn the_official_site_answers_its_name() {
        let bank = (Entry { official: true, names: vec!["KFH".into(), "بيتك".into()], ..entry(&("https://kfh.example/", "Kuwait Finance House", "", 0.3)).0 }, String::new());
        let blog = entry(&("https://blog.example/kfh", "KFH: everything about KFH", "KFH KFH KFH kuwait finance house بيتك", 1.0));
        for asked in ["kfh", "بيتك", "kuwait finance house", "kfh login"] {
            assert_eq!(with(asked, vec![blog.clone(), bank.clone()], &Rules::default())[0], "https://kfh.example/", "{asked}");
        }
        assert_eq!(ordered("github", &[("https://blog.example/", "GitHub explained", "github github", 0.9), ("https://github.com/", "Let's build from here", "", 0.5)])[0], "https://github.com/");
    }

    #[test]
    fn new_things_come_first_only_when_they_are_wanted() {
        let now = 1_767_225_600_000.0;
        let dated = |url: &'static str, days: f64, standing: f64| {
            let (entry, text) = entry(&(url, "Election results and photosynthesis", "The election results. Photosynthesis.", standing));
            (Entry { date: Some(now - days * 86_400_000.0), ..entry }, text)
        };
        let pages = || vec![dated("https://old.example/x", 900.0, 0.6), dated("https://new.example/x", 1.0, 0.3)];
        for (asked, first) in [("election results", "new"), ("latest photosynthesis", "new"), ("نتائج election", "new"), ("photosynthesis", "old")] {
            assert!(with(asked, pages(), &Rules::default())[0].contains(first), "{asked}");
        }
    }

    #[test]
    fn the_persons_weights_move_a_site() {
        let pages = || vec![entry(&("https://a.example/x", "Otters", "otters", 0.4)), entry(&("https://docs.b.example/x", "Otters", "otters", 0.3))];
        let rules = |weight| Rules::new(&[Weighed { domain: "b.example".into(), weight }], &[], None);
        assert_eq!(with("otters", pages(), &rules(1))[0], "https://docs.b.example/x");
        assert_eq!(with("otters", pages(), &rules(-1))[0], "https://a.example/x");
    }

    #[test]
    fn what_a_front_page_is() {
        let front = ["https://a.org", "https://a.org/", "https://a.org/en", "https://a.org/ar/", "https://a.org/en-US/"].map(is_front);
        assert_eq!((front, ["https://a.org/dhi/", "https://a.org/en/x", "https://a.org/x.html"].map(is_front)), ([true; 5], [false; 3]));
    }

    #[test]
    fn who_owns_a_host() {
        for (host, is) in [
            ("news.bbc.co.uk", "bbc.co.uk"), ("moi.gov.kw", "moi.gov.kw"), ("www.e.gov.kw", "e.gov.kw"), ("a.b.example.com", "example.com"), ("me.github.io", "me.github.io"),
            ("x.me.github.io", "me.github.io"), ("github.io", "github.io"), ("localhost", "localhost"), ("", ""), ("co.uk", "co.uk"), ("com", "com"),
        ] {
            assert_eq!(family(host), is, "{host}");
        }
    }

    #[test]
    fn one_page_from_two_sources_is_one_result() {
        let found = |url: &str, title: &str, text: &str| {
            let words = |t: &str| vec![Words { text: t.into(), hit: false }];
            Item::from(&Found { url: url.into(), title: words(title), snippet: words(text), ..Default::default() }, SearchKind::Web, url.len().to_string(), 0, None)
        };
        let base = || found("https://en.wikipedia.org/wiki/Sea_otter", "Sea otter - the whole story", "The sea otter is a marine mammal of the northern Pacific coast");
        for (other, one) in [
            (found("http://www.en.wikipedia.org/wiki/Sea_otter#Food", "Other", ""), true),
            (found("https://en.m.wikipedia.org/wiki/Sea_otter", "Sea otter - the whole story", ""), true),
            (found("https://copy.example/x", "Sea otter - the whole story", "The sea otter is a marine mammal of the northern Pacific coast and more"), true),
            (found("https://copy.example/x", "Sea otter - the whole story", "We have a film with this name, see it tonight at eight o'clock"), false),
            (found("https://en.wikipedia.org/wiki/Otter", "Otter", "The sea otter is a marine mammal of the northern Pacific coast"), false),
        ] {
            let mut items = vec![base()];
            assert_eq!(!merge(&mut items, other.clone()), one, "{}", other.entry.url);
            assert_eq!((items.len(), items[0].sources.len()), if one { (1, 2) } else { (2, 1) });
        }
    }
}

//! From an understood question to documents worth a closer look. Fast and generous: `rank` makes the order.
use crate::{
    index::{Reader, Trouble},
    names,
    understand::{ANY, Field, Part, Query, Want},
    words::{self, Word},
};
use std::collections::{HashMap, HashSet};
use vanta_core::api::{
    Millis,
    search::{Safe, Search, SearchKind},
};

/// How one thing that is looked for may be written: words that follow each other, each as `(exact, stem)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Form {
    pub words: Vec<(String, String)>,
    /// Nobody typed it: another spelling of a name, or two words written as one.
    pub other: bool,
}

/// One thing that is looked for.
#[derive(Debug, Clone, PartialEq)]
pub struct Clause {
    pub forms: Vec<Form>,
    /// How much it says: rare words more.
    pub weight: f64,
    pub weak: bool,
    pub exact: bool,
    /// No result without it.
    pub must: bool,
    pub field: Field,
}

#[derive(Debug, Clone, Default)]
pub struct Sought {
    pub clauses: Vec<Clause>,
    /// What may not be there.
    pub none: Vec<Clause>,
    /// First stem of a form to its clause and form. Clauses of `none` come after the others.
    by_stem: HashMap<String, Vec<(usize, usize)>>,
}

/// Where a clause stands in a list of words.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    pub clause: usize,
    /// The first word and how many.
    pub at: usize,
    pub long: usize,
    /// As it was typed: 1. Another ending: less. Another spelling: less still.
    pub fit: f64,
}

const STEM_FIT: f64 = 0.8;
const OTHER_FIT: f64 = 0.7;

impl Sought {
    /// `reader` tells how rare a word is and which other forms exist. Without one every word counts the same.
    pub fn new(query: &Query, reader: Option<&Reader>) -> Sought {
        let docs_with = |stem: &str| reader.and_then(|r| r.docs_with(stem).ok()).unwrap_or(0);
        let total = f64::from(reader.and_then(|r| r.documents().ok()).unwrap_or(0));
        let rare = |stem: &str| match docs_with(stem) {
            _ if total < 100.0 => 1.0,
            n => ((1.0 + total / (1.0 + f64::from(n))).ln() / (1.0 + total).ln()).max(0.1),
        };
        let clause = |parts: &[Part]| {
            let forms: Vec<Form> = parts.iter().map(|p| form(&p.words, false)).collect();
            let weight = forms.iter().map(|f| f.words.iter().filter(|w| w.1 != ANY).map(|w| rare(&w.1)).fold(0.0, f64::max)).fold(0.0, f64::max);
            let weak = parts.iter().all(|p| p.weak);
            let first = parts.first();
            Clause {
                weight: if weak { weight * 0.15 } else { weight },
                weak,
                exact: first.is_some_and(|p| p.exact),
                must: first.is_some_and(|p| p.must || p.field != Field::Any),
                field: first.map_or(Field::Any, |p| p.field),
                forms,
            }
        };
        let mut clauses: Vec<Clause> = query.all.iter().map(|parts| clause(parts)).collect();
        let none: Vec<Clause> = query.none.iter().map(|part| clause(std::slice::from_ref(part))).collect();

        // Other forms, only for plain words: what is in quotes is meant as it is.
        for (clause, parts) in clauses.iter_mut().zip(&query.all) {
            for part in parts.iter().filter(|p| !p.exact) {
                let mut add = |text: &str| {
                    let form = form(&words::split(text), true);
                    if !form.words.is_empty() && !clause.forms.iter().any(|f| f.words == form.words) {
                        clause.forms.push(form);
                    }
                };
                if part.words.len() > 1 {
                    // `wi-fi` is `wifi`
                    add(&part.words.iter().map(|w| w.exact.as_str()).collect::<String>());
                }
                let [word] = part.words.as_slice() else { continue };
                // A page about `tar` helps who asks for `tar.gz`.
                if let Some((first, _)) = word.exact.split_once('.').filter(|(first, _)| first.chars().count() >= 3 && first.chars().all(char::is_alphabetic)) {
                    add(first);
                }
                // `iphone15` is `iphone 15`
                if let Some(at) = word.exact.find(|c: char| c.is_ascii_digit()).filter(|at| *at > 1)
                    && word.exact[..at].chars().all(char::is_alphabetic)
                    && word.exact[at..].bytes().all(|b| b.is_ascii_digit())
                {
                    add(&format!("{} {}", &word.exact[..at], &word.exact[at..]));
                }
                // And, with, for: one letter in front of an Arabic word. Taken off or put on only when the index knows both.
                if words::is_arabic(&word.exact) && word.exact.chars().count() >= 3 {
                    for letter in ["و", "ب", "ل", "ف", "ك", "ا"] {
                        // `انسخ`, I copy, is also `نسخ`, but nobody who asks for copying means what I do.
                        if letter != "ا" && docs_with(&format!("{letter}{}", word.stem)) > 0 {
                            add(&format!("{letter}{}", word.stem));
                        }
                        if let Some(rest) = word.exact.strip_prefix(letter).filter(|r| r.chars().count() >= 3)
                            && docs_with(&words::stem(rest)) > 20 * docs_with(&word.stem).max(1)
                        {
                            add(rest);
                        }
                    }
                }
            }
        }
        // Names of one to four words in other letters, and two words that are also written as one.
        let single = |n: usize| match query.all.get(n).map(Vec::as_slice) {
            Some([part]) if !part.exact && part.field == Field::Any && part.words.len() == 1 => Some(part.words[0].exact.as_str()),
            _ => None,
        };
        for from in 0..clauses.len() {
            let run: Vec<&str> = (from..from + names::LONGEST).map_while(single).collect();
            let longest = (1..=run.len()).rev().map(|n| (n, names::others(&run[..n].join(" ")))).find(|(_, others)| !others.is_empty());
            let joined = if let [a, b, ..] = run.as_slice() {
                let joined = format!("{a}{b}");
                (docs_with(&words::stem(&joined)) > 0 && !words::is_small(a) && !words::is_small(b)).then(|| (2, vec![joined]))
            } else {
                None
            };
            for (long, others) in longest.into_iter().chain(joined) {
                for name in others {
                    let form = form(&words::split(&name), true);
                    // The name stands for every word of it, so each of them is found with it.
                    for clause in &mut clauses[from..from + long] {
                        if !clause.forms.iter().any(|f| f.words == form.words) {
                            clause.forms.push(form.clone());
                        }
                    }
                }
            }
        }
        let mut by_stem: HashMap<String, Vec<(usize, usize)>> = HashMap::new();
        for (c, clause) in clauses.iter().chain(&none).enumerate() {
            for (f, form) in clause.forms.iter().enumerate() {
                if let Some((_, stem)) = form.words.first() {
                    by_stem.entry(stem.clone()).or_default().push((c, f));
                }
            }
        }
        Sought { clauses, none, by_stem }
    }

    /// Where the clauses stand in these words; those of `none` have numbers from `clauses.len()`.
    pub fn hits(&self, words: &[Word]) -> Vec<Hit> {
        let mut hits = vec![];
        for (at, word) in words.iter().enumerate() {
            if let Some(places) = self.by_stem.get(&word.stem) {
                hits.extend(places.iter().filter_map(|&(c, f)| self.fits(c, f, words, at)));
            }
            // `node.js` for someone who asked for `node`.
            for more in &word.more {
                if let Some(places) = self.by_stem.get(more.as_str()) {
                    for &(c, f) in places {
                        let (clause, form) = (self.clause(c), &self.clause(c).forms[f]);
                        if form.words.len() == 1 && (!clause.exact || form.words[0].0 == *more) {
                            hits.push(Hit { clause: c, at, long: 1, fit: if form.other { OTHER_FIT } else { STEM_FIT } });
                        }
                    }
                }
            }
        }
        hits
    }

    fn clause(&self, n: usize) -> &Clause {
        self.clauses.get(n).unwrap_or_else(|| &self.none[n - self.clauses.len()])
    }

    fn fits(&self, c: usize, f: usize, words: &[Word], at: usize) -> Option<Hit> {
        let (clause, form) = (self.clause(c), &self.clause(c).forms[f]);
        let here = words.get(at..at + form.words.len())?;
        let stems = here.iter().zip(&form.words).all(|(w, (_, stem))| w.stem == *stem || stem == ANY);
        let exact = here.iter().zip(&form.words).all(|(w, (exact, _))| w.exact == *exact || exact == ANY);
        if !stems || clause.exact && !exact {
            return None;
        }
        let fit = if form.other { OTHER_FIT } else if exact { 1.0 } else { STEM_FIT };
        Some(Hit { clause: c, at, long: form.words.len(), fit })
    }

    pub fn strong(&self) -> impl Iterator<Item = (usize, &Clause)> {
        self.clauses.iter().enumerate().filter(|(_, c)| !c.weak)
    }
}

fn form(words: &[Word], other: bool) -> Form {
    Form { words: words.iter().map(|w| (w.exact.clone(), w.stem.clone())).collect(), other }
}

/// A phrase with a `*` in it is asked for in pieces; whether they stand one word apart is looked at later.
fn quoted(words: &[(String, String)]) -> String {
    let pieces = words.split(|w| w.1 == ANY).filter(|p| !p.is_empty());
    let pieces: Vec<String> = pieces.map(|p| format!("\"{}\"", p.iter().map(|w| w.1.replace('"', "")).collect::<Vec<_>>().join(" "))).collect();
    if let [one] = pieces.as_slice() { one.clone() } else { format!("({})", pieces.join(" AND ")) }
}

/// The FTS5 text for one clause, in the given columns.
fn question(clause: &Clause, columns: Option<&str>) -> String {
    let forms: Vec<String> = clause.forms.iter().map(|f| quoted(&f.words)).collect();
    let columns = match clause.field {
        Field::Any => columns,
        Field::Title => Some("title"),
        Field::Body => Some("heads body"),
        Field::Page => Some("title heads body"),
        Field::Address => Some("addr"),
    };
    match columns {
        Some(columns) => format!("{{{columns}}} : ({})", forms.join(" OR ")),
        None => format!("({})", forms.join(" OR ")),
    }
}

/// What every result has to fulfil, as FTS5 text that goes behind the words.
fn filters(query: &Query, search: &Search, kind: SearchKind, now: Millis) -> String {
    let mut out = String::new();
    let mut demand = |tags: Vec<String>| {
        if !tags.is_empty() {
            out.push_str(&format!(" AND ({})", tags.iter().map(|t| format!("\"{}\"", t.replace('"', ""))).collect::<Vec<_>>().join(" OR ")));
        }
    };
    demand(match kind {
        SearchKind::Web => vec![],
        SearchKind::Images => vec!["=kimage".into()],
        SearchKind::Videos => vec!["=kvideo".into()],
        SearchKind::News => vec!["=knews".into()],
        SearchKind::Maps => vec!["=kplace".into()],
        SearchKind::Shopping => vec!["=koffer".into()],
        SearchKind::Discussions => vec!["=ktalk".into()],
    });
    demand(query.language.iter().map(|l| format!("=l{l}")).collect());
    demand(query.sites.iter().map(|(host, _)| format!("=h{host}")).collect());
    demand(query.files.iter().map(|f| format!("=f{f}")).collect());
    if let Some(region) = query.region.as_ref().filter(|_| query.only_region) {
        let region = region.to_lowercase();
        demand(vec![format!("=r{region}"), format!("=h{region}")]);
    }
    if search.safe == Safe::Strict {
        demand(vec!["=fine".into()]);
    }
    let dated = query.from.is_some() || query.to.is_some();
    // The days are looked at later; here whole years are enough, when they are few.
    if let (Some(from), Some(to)) = (query.from.map(crate::time::year), query.to.map(crate::time::year).or(Some(crate::time::year(now))))
        && (0..=20).contains(&(to - from))
    {
        demand((from..=to).map(|y| format!("=y{y}")).collect());
    }
    let mut refuse = |tag: String| out.push_str(&format!(" NOT \"{}\"", tag.replace('"', "")));
    if kind == SearchKind::Web {
        refuse("=kimage".into());
    }
    if search.safe == Safe::Moderate {
        refuse("=adult".into());
    }
    if dated {
        refuse("=undated".into());
    }
    // A path can only be judged later, and then the site has to stay in.
    query.no_sites.iter().filter(|(_, path)| path.is_empty()).for_each(|(host, _)| refuse(format!("=h{host}")));
    query.no_files.iter().for_each(|f| refuse(format!("=f{f}")));
    out
}

#[derive(Debug, Default)]
pub struct Found {
    /// Document numbers, each once; the ones with the words in the title come first.
    pub ids: Vec<i64>,
    /// Nothing, or next to nothing, has all the words, so some have fewer.
    pub loose: bool,
}

/// How many documents are looked at more closely.
const ENOUGH: usize = 260;
/// Up to this many documents, all that fit are compared with each other. Above it the ones with the best standing are taken.
const COMPARED: u32 = 4_000;

pub fn find(reader: &Reader, query: &Query, sought: &Sought, search: &Search, kind: SearchKind, now: Millis) -> Result<Found, Trouble> {
    let filters = filters(query, search, kind, now);
    let mut out = Found::default();
    let mut seen = HashSet::new();
    let mut add = |ids: Vec<i64>, out: &mut Found| out.ids.extend(ids.into_iter().filter(|id| seen.insert(*id)));
    // `NOT` can't stand alone in FTS5, and the brackets keep `OR` inside.
    let ask = |words: &str| if words.is_empty() { format!("\"=kany\"{filters}") } else { format!("({words}){filters}") };
    let strong: Vec<&Clause> = sought.strong().map(|(_, c)| c).collect();
    if strong.is_empty() {
        // Only filters: `site:kuwait.gov filetype:pdf`.
        let any = if kind == SearchKind::Images { format!("\"=kimage\"{filters}") } else { ask("") };
        add(reader.first(&any, ENOUGH)?, &mut out);
        return Ok(out);
    }
    let all = |columns: Option<&str>, clauses: &[&Clause]| clauses.iter().map(|c| question(c, columns)).collect::<Vec<_>>().join(" AND ");
    let docs = |clause: &Clause| -> u32 {
        clause.forms.iter().map(|f| f.words.iter().filter(|w| w.1 != ANY).map(|w| reader.docs_with(&w.1).unwrap_or(0)).min().unwrap_or(0)).fold(0, u32::saturating_add)
    };
    let fewest = strong.iter().map(|c| docs(c)).min().unwrap_or(0);

    let common = fewest > COMPARED;
    // With more than two words, looking for them in every title costs more than it finds.
    let first = |words: &str, most: usize| if common && strong.len() > 2 { reader.best(words, most) } else { reader.first(words, most) };
    add(first(&ask(&all(Some("title addr"), &strong)), ENOUGH / 2)?, &mut out);
    let words = ask(&all(None, &strong));
    let exact = strong.iter().any(|c| c.exact);
    if !common {
        // Exact words are checked later and many fall out, so more are taken.
        add(reader.fitting(&words, if exact { ENOUGH * 3 } else { ENOUGH })?, &mut out);
    } else {
        add(reader.first(&words, ENOUGH)?, &mut out);
        // All words next to each other in the text, which standing alone doesn't bring up.
        if strong.len() > 1 && strong.iter().all(|c| c.forms.len() == 1) {
            let together: Vec<_> = strong.iter().flat_map(|c| c.forms[0].words.clone()).collect();
            add(first(&ask(&quoted(&together)), ENOUGH / 4)?, &mut out);
        }
    }
    // What is in quotes or beside an `AND` has to be there, so there is nothing to loosen. Nor when enough was found.
    if out.ids.len() >= 30 || strong.len() < 2 || strong.iter().all(|c| c.must) {
        return Ok(out);
    }
    out.loose = out.ids.is_empty();
    let must: Vec<&Clause> = strong.iter().copied().filter(|c| c.must).collect();
    let mut may: Vec<&Clause> = strong.iter().copied().filter(|c| !c.must).collect();
    // The words that say most. Words that are nowhere can't help; those in a single document aren't counted, but help the most.
    may.retain(|c| docs(c) > 0 || reader.first(&question(c, None), 1).is_ok_and(|ids| !ids.is_empty()));
    may.sort_by(|a, b| b.weight.total_cmp(&a.weight));
    may.truncate(5);
    let least = match may.len() {
        0 => return Ok(out),
        1 | 2 => 1,
        n => n - 1 - usize::from(n > 4),
    };
    let sets = (1u32..1 << may.len()).filter(|set| set.count_ones() as usize == least);
    let loose: Vec<String> = sets
        .map(|set| {
            let chosen: Vec<&Clause> = must.iter().copied().chain(may.iter().enumerate().filter(|(n, _)| set >> n & 1 == 1).map(|(_, c)| *c)).collect();
            format!("({})", all(None, &chosen))
        })
        .collect();
    let rarest = may.iter().map(|c| docs(c)).max().unwrap_or(0);
    let loose = ask(&loose.join(" OR "));
    add(if rarest <= COMPARED { reader.fitting(&loose, ENOUGH / 2)? } else { reader.best(&loose, ENOUGH / 2)? }, &mut out);
    Ok(out)
}

/// Every place that has the words, for those who look nearby.
pub fn places(reader: &Reader, query: &Query, sought: &Sought, search: &Search, now: Millis) -> Result<Vec<i64>, Trouble> {
    let strong: Vec<String> = sought.strong().map(|(_, c)| question(c, None)).collect();
    // The town's name isn't in most of its places.
    let named = query.place.as_ref().map(|(_, words)| words.len()).unwrap_or(0);
    let filters = filters(query, search, SearchKind::Maps, now);
    let all = if strong.is_empty() { "\"=kplace\"".into() } else { strong.join(" AND ") };
    let mut ids = reader.first(&format!("({all}){filters}"), 20_000)?;
    if named > 0 && named < strong.len() {
        let town = query.place.as_ref().map(|(_, words)| words.clone()).unwrap_or_default();
        let others: Vec<String> = sought.strong().filter(|(n, _)| !town.contains(n)).map(|(_, c)| question(c, None)).collect();
        if !others.is_empty() {
            ids.extend(reader.first(&format!("({}){filters}", others.join(" AND ")), 20_000)?);
        }
    }
    Ok(ids)
}

/// How many documents fit the words but are left out for a tag: `=undated` by a date filter, `=adult` by SafeSearch. Counts to
/// 999.
pub fn left_out(reader: &Reader, sought: &Sought, tag: &str) -> Result<u32, Trouble> {
    let strong: Vec<String> = sought.strong().map(|(_, c)| question(c, None)).collect();
    if strong.is_empty() {
        return Ok(0);
    }
    Ok(reader.first(&format!("{} AND \"{tag}\"", strong.join(" AND ")), 999)?.len() as u32)
}

/// The kinds worth a place of their own on the web page for this question.
pub fn groups(query: &Query) -> Vec<SearchKind> {
    let kinds = [
        (Want::Near, SearchKind::Maps),
        (Want::News, SearchKind::News),
        (Want::Fresh, SearchKind::News),
        (Want::Pictures, SearchKind::Images),
        (Want::Videos, SearchKind::Videos),
        (Want::Talk, SearchKind::Discussions),
    ];
    let mut out: Vec<SearchKind> = vec![];
    for (want, kind) in kinds {
        if query.wants(want) && !out.contains(&kind) {
            out.push(kind);
        }
    }
    out
}

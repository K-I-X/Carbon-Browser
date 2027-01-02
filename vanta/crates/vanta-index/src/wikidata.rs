//! Lists out of Wikidata: official websites with their names in English and Arabic, and the towns of the world. Asked from the
//! public copy of Wikidata in Freiburg, a few questions once a month.
use crate::{
    fetch::{self, encoded},
    list::{Collected, Recipe, Work},
    visited,
};
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};
use vanta_core::{
    address::page_key,
    api::search::{SearchKind, Spot},
};
use vanta_search::{index::Document, words};

#[derive(Debug, Clone, Deserialize)]
pub struct Wikidata {
    /// `sites` or `towns`.
    list: String,
    /// Only what at least this many wikis have a page about.
    links: u32,
    /// Sites: the list of visited ones. A site that isn't on it is likely dead, or somebody else's by now.
    #[serde(default)]
    visited: String,
    /// How many, the best known first.
    #[serde(default)]
    most: usize,
}

/// Of sites that aren't on the list of visited ones, only those of things this many wikis have a page about.
const WELL_KNOWN: f64 = 60.0;

const ASK: &str = "https://qlever.cs.uni-freiburg.de/api/wikidata?query=";
const PREFIXES: &str = "PREFIX wd: <http://www.wikidata.org/entity/> PREFIX wdt: <http://www.wikidata.org/prop/direct/> PREFIX wikibase: <http://wikiba.se/ontology#> \
    PREFIX rdfs: <http://www.w3.org/2000/01/rdf-schema#> PREFIX schema: <http://schema.org/> PREFIX skos: <http://www.w3.org/2004/02/skos/core#> ";
/// A name that is the same in every language, like `YouTube`, often stands there only once, as `mul`.
const WORDS: &str = "OPTIONAL { ?item rdfs:label ?own FILTER(LANG(?own) = \"en\") } OPTIONAL { ?item rdfs:label ?all FILTER(LANG(?all) = \"mul\") } BIND(COALESCE(?own, ?all) AS ?en) OPTIONAL { ?item rdfs:label ?ar FILTER(LANG(?ar) = \"ar\") } \
    OPTIONAL { ?item schema:description ?enText FILTER(LANG(?enText) = \"en\") } OPTIONAL { ?item schema:description ?arText FILTER(LANG(?arText) = \"ar\") }";

pub const CODE: &str = include_str!("wikidata.rs");

pub fn collect(recipe: &Recipe, wikidata: &Wikidata, work: &Work) -> Result<Collected, String> {
    let least = wikidata.links;
    let documents = if wikidata.list == "towns" {
        let rows = ask(&format!(
            "SELECT ?item ?at ?people ?code ?links ?en ?ar ?enText ?arText WHERE {{ ?item wdt:P1082 ?people ; wdt:P625 ?at ; wdt:P17 ?land ; wikibase:sitelinks ?links ; wdt:P31/wdt:P279* wd:Q486972 . \
             ?land wdt:P297 ?code . FILTER(?people >= 20000) FILTER(?links >= {least}) {WORDS} }}"
        ))?;
        towns(recipe, &rows, work.now)
    } else {
        let fields = "?item ?site ?links ?code ?en ?ar ?enText ?arText";
        let many = format!("?item wdt:P856 ?site ; wikibase:sitelinks ?links . FILTER(?links >= {least})");
        let kuwait = "?item wdt:P17 wd:Q817 ; wdt:P856 ?site ; wikibase:sitelinks ?links .";
        let other = |which: &str| format!("SELECT ?item ?name WHERE {{ {which} ?item skos:altLabel ?name . FILTER(LANG(?name) = \"en\" || LANG(?name) = \"ar\" || LANG(?name) = \"mul\") }}");
        let mut rows = vec![];
        let mut names = vec![];
        for which in [kuwait, &many] {
            rows.extend(ask(&format!("SELECT {fields} WHERE {{ {which} OPTIONAL {{ ?item wdt:P17 ?land . ?land wdt:P297 ?code }} {WORDS} }}"))?);
            names.extend(ask(&other(which))?);
        }
        let (list, _) = visited::newest(&wikidata.visited, work)?;
        let ranks: HashMap<String, u32> = visited::origins(&list).map(|(origin, rank)| (page_key(&origin), rank)).collect();
        let mut found = sites(recipe, &rows, &names, &ranks, work.now);
        println!("  {} sites that are visited or well known", found.len());
        found.truncate(wikidata.most);
        found
    };
    if documents.len() < 1000 {
        return Err(format!("Only {} came back, so something is wrong", documents.len()));
    }
    Ok(Collected { documents, mark: String::new(), left: None })
}

/// The rows of an answer, without the one that names the columns.
fn ask(question: &str) -> Result<Vec<Vec<String>>, String> {
    let limits = fetch::Limits { megabytes: 200, seconds: 600, tries: 2 };
    let text = fetch::content(&format!("{ASK}{}", encoded(&format!("{PREFIXES}{question}"))), limits, &["--header", "Accept: text/tab-separated-values"])?;
    let rows: Vec<Vec<String>> = String::from_utf8_lossy(&text).lines().skip(1).map(|l| l.split('\t').map(plain).collect()).collect();
    println!("  {} rows", rows.len());
    std::thread::sleep(Duration::from_secs(5));
    Ok(rows)
}

/// `"Kuwait"@en`, `<https://…>` and `"12"^^<…#int>` without what is around them.
fn plain(term: &str) -> String {
    let term = term.trim();
    if let Some(address) = term.strip_prefix('<').and_then(|t| t.strip_suffix('>')) {
        return address.to_string();
    }
    let Some(text) = term.strip_prefix('"').and_then(|t| t.rsplit_once('"')).map(|t| t.0) else { return term.to_string() };
    let mut out = String::new();
    let mut letters = text.chars();
    while let Some(letter) = letters.next() {
        out.push(if letter != '\\' { letter } else { letters.next().map_or('\\', |l| if matches!(l, 'n' | 't' | 'r') { ' ' } else { l }) });
    }
    out
}

/// Known in many languages is known by many people.
fn standing(links: &str) -> f64 {
    let links: f64 = links.parse().unwrap_or(1.0);
    0.35 + 0.57 * (links.max(1.0).ln() / 250f64.ln()).min(1.0)
}

/// Pages on somebody else's site, which is never the thing's own front page.
const HOSTS_OF_OTHERS: [&str; 15] = [
    "facebook.com", "twitter.com", "x.com", "instagram.com", "youtube.com", "linkedin.com", "t.me", "tiktok.com", "web.archive.org", "archive.org", "wikipedia.com", "sites.google.com", "play.google.com", "itunes.apple.com", "wikipedia.org",
];

fn sites(recipe: &Recipe, rows: &[Vec<String>], others: &[Vec<String>], ranks: &HashMap<String, u32>, now: f64) -> Vec<Document> {
    let mut names: HashMap<&str, Vec<String>> = HashMap::new();
    for row in others {
        if let [item, name] = &row[..] {
            let list = names.entry(item).or_default();
            if list.len() < 12 && !list.contains(name) {
                list.push(name.clone());
            }
        }
    }
    // A thing with several addresses gets the shortest: the root before a language's part of it.
    let mut of: HashMap<&str, (String, &Vec<String>)> = HashMap::new();
    for row in rows.iter().filter(|r| r.len() == 8) {
        let Some(url) = front(&row[1]) else { continue };
        match of.get(row[0].as_str()) {
            Some((old, _)) if (old.len(), old) <= (url.len(), &url) => {}
            _ => _ = of.insert(&row[0], (url, row)),
        }
    }
    let mut best: HashMap<String, (f64, Document)> = HashMap::new();
    for (url, row) in of.into_values() {
        let [item, _, links, code, english, arabic, about, about_arabic] = &row[..] else { continue };
        let title = if english.is_empty() { arabic } else { english };
        // A list of embassies has the ministry's address, but it isn't the ministry.
        if title.is_empty() || title.to_lowercase().starts_with("list of ") || title.starts_with("قائمة ") {
            continue;
        }
        let key = page_key(&url);
        let wikis: f64 = links.parse().unwrap_or(0.0);
        let rank = ranks.get(key.split(['/', '?']).next().unwrap_or_default()).copied();
        if rank.is_none() && code != "KW" && wikis < WELL_KNOWN {
            continue;
        }
        let known = standing(links);
        let mut had = HashSet::from([words::key(title)]);
        let names: Vec<String> = [arabic].into_iter().chain(names.get(item.as_str()).into_iter().flatten()).filter(|n| (2..=80).contains(&n.chars().count()) && had.insert(words::key(n))).cloned().collect();
        let document = Document {
            title: title.clone(),
            text: [about, about_arabic].into_iter().filter(|t| !t.is_empty()).cloned().collect::<Vec<_>>().join("\n"),
            short: if about.is_empty() { about_arabic.clone() } else { about.clone() },
            names,
            region: (code.len() == 2).then(|| code.clone()),
            seen: now,
            collection: recipe.id.clone(),
            official: true,
            // How much a site is visited says something about its front page, nothing about a page deep inside. That is less often what
            // somebody wants who types a name.
            standing: if key.contains('/') { known - 0.1 } else { rank.map_or(known, |r| known.max(visited::standing(r))) },
            url,
            ..Default::default()
        };
        // Several things can have one site: a company and its product. What more wikis write about is what people mean.
        match best.get(&key) {
            Some((most, known)) if (*most, &document.title) > (wikis, &known.title) => {}
            _ => _ = best.insert(key, (wikis, document)),
        }
    }
    let mut out: Vec<Document> = best.into_values().map(|(_, d)| d).collect();
    // Kuwait's own first, so that they are never cut off.
    out.sort_by(|a, b| (b.region.as_deref() == Some("KW")).cmp(&(a.region.as_deref() == Some("KW"))).then(b.standing.total_cmp(&a.standing)).then_with(|| a.url.cmp(&b.url)));
    out
}

/// The address, if it can be somebody's own front page.
fn front(site: &str) -> Option<String> {
    let host = page_key(site);
    let host = host.split(['/', '?']).next()?;
    let whole = site.starts_with("https://") || site.starts_with("http://");
    // `facebook.com/kuwait` is a page on Facebook, `facebook.com` is Facebook's own.
    let others = HOSTS_OF_OTHERS.iter().any(|o| host == *o && page_key(site) != host ||  host.strip_suffix(o).is_some_and(|h| h.ends_with('.')));
    let made_up = ["example.com", "example.org", "ejemplo.com"].contains(&host);
    if !whole || others || made_up || site.len() > 90 || site.contains(['?', '#', ' ']) || crate::keep::refuse_host(host).is_some() {
        return None;
    }
    Some(if site.matches('/').count() == 2 { format!("{site}/") } else { site.to_string() })
}

fn towns(recipe: &Recipe, rows: &[Vec<String>], now: f64) -> Vec<Document> {
    let mut best: HashMap<&str, Document> = HashMap::new();
    for row in rows {
        let [item, at, people, code, links, english, arabic, about, about_arabic] = &row[..] else { continue };
        // `Point(47.97 29.37)`: longitude first.
        let at = at.to_lowercase();
        let Some((longitude, latitude)) = at.strip_prefix("point(").and_then(|p| p.strip_suffix(')')).and_then(|p| p.split_once(' ')) else { continue };
        let (Ok(longitude), Ok(latitude)) = (longitude.parse::<f64>(), latitude.parse::<f64>()) else { continue };
        let Some(number) = item.rsplit('/').next().filter(|n| n.starts_with('Q') && !english.is_empty()) else { continue };
        let people: f64 = people.parse().unwrap_or(0.0);
        let town = Document {
            url: format!("https://www.wikidata.org/wiki/{number}"),
            title: english.clone(),
            names: Some(arabic.clone()).filter(|a| !a.is_empty()).into_iter().collect(),
            text: [about, about_arabic].into_iter().filter(|t| !t.is_empty()).cloned().collect::<Vec<_>>().join("\n"),
            short: about.clone(),
            region: Some(code.clone()),
            seen: now,
            kind: SearchKind::Maps,
            collection: recipe.id.clone(),
            site: "Wikidata".into(),
            standing: standing(links),
            adult: Some(false),
            facts: if people > 0.0 { vec![("Population".into(), format!("{people:.0}"))] } else { vec![] },
            place: Some(Spot { latitude, longitude, kind: "town".into(), ..Default::default() }),
            ..Default::default()
        };
        // A town that lies in two countries, or was counted twice, is there once.
        best.entry(item).or_insert(town);
    }
    let mut out: Vec<Document> = best.into_values().collect();
    out.sort_by(|a, b| b.standing.total_cmp(&a.standing).then_with(|| a.url.cmp(&b.url)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(text: &str) -> Vec<Vec<String>> {
        text.lines().map(|l| l.split('\t').map(plain).collect()).collect()
    }

    #[test]
    fn official_sites_get_every_name_and_the_best_known_owner() {
        let recipe = crate::list::read().unwrap().into_iter().find(|r| r.id == "websites").unwrap();
        let row = |item: u32, site: &str, links: u32, code: &str, name: &str| {
            format!("<http://www.wikidata.org/entity/Q{item}>\t<{site}>\t{links}\t\"{code}\"\t\"{name}\"@en\t\"بيت التمويل الكويتي\"@ar\t\"Islamic \\\"bank\\\"\"@en\t")
        };
        let list = rows(
            &[
                row(1, "https://www.kfh.com/en/home", 12, "KW", "Kuwait Finance House"),
                row(1, "https://www.kfh.com", 12, "KW", "Kuwait Finance House"),
                row(2, "https://www.kfh.com/", 2, "KW", "KFH app"),
                row(3, "https://www.facebook.com/x", 90, "US", "Somebody"),
                row(4, "https://www.facebook.com/", 200, "US", "Facebook"),
                row(5, "https://x.example/?a=b", 90, "US", "Something"),
                row(6, "https://dead.example/", 20, "US", "An old film"),
                row(7, "https://alive.example/", 20, "US", "A company"),
                row(8, "https://famous.example/", 90, "US", "A country"),
                row(9, "http://www.ejemplo.com/", 90, "US", "A tower"),
                row(10, "https://alive.example/embassies", 20, "US", "List of embassies"),
            ]
            .join("\n"),
        );
        let names = rows("<http://www.wikidata.org/entity/Q1>\t\"KFH\"@en\n<http://www.wikidata.org/entity/Q1>\t\"بيتك\"@ar\n<http://www.wikidata.org/entity/Q1>\t\"kuwait finance house\"@en");
        let found = sites(&recipe, &list, &names, &HashMap::from([("alive.example".to_string(), 1000)]), 1.0);
        assert_eq!(found.iter().map(|d| d.title.as_str()).collect::<Vec<_>>(), ["Kuwait Finance House", "A company", "Facebook", "A country"]);
        assert_eq!((found[0].url.as_str(), found[0].text.as_str()), ("https://www.kfh.com/", "Islamic \"bank\""));
        assert_eq!((found[0].names.clone(), found[0].region.as_deref()), (vec!["بيت التمويل الكويتي".to_string(), "KFH".into(), "بيتك".into()], Some("KW")));
        assert!(standing("300") > standing("50") && standing("300") <= 0.92);
    }

    #[test]
    fn a_town_is_where_it_is() {
        let recipe = crate::list::read().unwrap().into_iter().find(|r| r.id == "towns").unwrap();
        let list = rows("<http://www.wikidata.org/entity/Q35178>\t\"POINT(47.978 29.369)\"^^<http://www.opengis.net/ont/geosparql#wktLiteral>\t60064\t\"KW\"\t150\t\"Kuwait City\"@en\t\"مدينة الكويت\"@ar\t\"capital of Kuwait\"@en\t");
        let found = towns(&recipe, &list, 1.0);
        let spot = found[0].place.clone().unwrap();
        assert_eq!((spot.latitude, spot.longitude, found[0].names[0].as_str(), found[0].facts[0].1.as_str()), (29.369, 47.978, "مدينة الكويت", "60064"));
    }
}

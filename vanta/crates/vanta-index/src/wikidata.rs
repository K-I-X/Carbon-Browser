//! Lists out of Wikidata: official websites with their names in English and Arabic, and the towns of the world. Asked from the
//! public copy of Wikidata in Freiburg, a few questions once a month.
use crate::{
    fetch::{self, encoded},
    list::{Collected, Recipe, Work},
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
}

const ASK: &str = "https://qlever.cs.uni-freiburg.de/api/wikidata?query=";
const PREFIXES: &str = "PREFIX wd: <http://www.wikidata.org/entity/> PREFIX wdt: <http://www.wikidata.org/prop/direct/> PREFIX wikibase: <http://wikiba.se/ontology#> \
    PREFIX rdfs: <http://www.w3.org/2000/01/rdf-schema#> PREFIX schema: <http://schema.org/> PREFIX skos: <http://www.w3.org/2004/02/skos/core#> ";
const WORDS: &str = "OPTIONAL { ?item rdfs:label ?en FILTER(LANG(?en) = \"en\") } OPTIONAL { ?item rdfs:label ?ar FILTER(LANG(?ar) = \"ar\") } \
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
        let other = |which: &str| format!("SELECT ?item ?name WHERE {{ {which} ?item skos:altLabel ?name . FILTER(LANG(?name) = \"en\" || LANG(?name) = \"ar\") }}");
        let mut rows = vec![];
        let mut names = vec![];
        for which in [kuwait, &many] {
            rows.extend(ask(&format!("SELECT {fields} WHERE {{ {which} OPTIONAL {{ ?item wdt:P17 ?land . ?land wdt:P297 ?code }} {WORDS} }}"))?);
            names.extend(ask(&other(which))?);
        }
        sites(recipe, &rows, &names, work.now)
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
const HOSTS_OF_OTHERS: [&str; 14] = [
    "facebook.com", "twitter.com", "x.com", "instagram.com", "youtube.com", "linkedin.com", "t.me", "tiktok.com", "web.archive.org", "archive.org", "sites.google.com", "play.google.com", "itunes.apple.com", "wikipedia.org",
];

fn sites(recipe: &Recipe, rows: &[Vec<String>], others: &[Vec<String>], now: f64) -> Vec<Document> {
    let mut names: HashMap<&str, Vec<String>> = HashMap::new();
    for row in others {
        if let [item, name] = &row[..] {
            let list = names.entry(item).or_default();
            if list.len() < 12 && !list.contains(name) {
                list.push(name.clone());
            }
        }
    }
    let mut best: HashMap<String, Document> = HashMap::new();
    for row in rows {
        let [item, site, links, code, english, arabic, about, about_arabic] = &row[..] else { continue };
        let Some(url) = front(site) else { continue };
        let title = if english.is_empty() { arabic } else { english };
        if title.is_empty() {
            continue;
        }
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
            standing: standing(links),
            url: url.clone(),
            ..Default::default()
        };
        // Several things can have one site: a company and its product. The better known one is what people mean.
        let known = best.entry(page_key(&url)).or_insert_with(|| document.clone());
        if known.standing < document.standing {
            *known = document;
        }
    }
    let mut out: Vec<Document> = best.into_values().collect();
    out.sort_by(|a, b| b.standing.total_cmp(&a.standing).then_with(|| a.url.cmp(&b.url)));
    out
}

/// The address, if it can be somebody's own front page.
fn front(site: &str) -> Option<String> {
    let host = page_key(site);
    let host = host.split(['/', '?']).next()?;
    let whole = site.starts_with("https://") || site.starts_with("http://");
    let others = HOSTS_OF_OTHERS.iter().any(|o| host == *o || host.strip_suffix(o).is_some_and(|h| h.ends_with('.')));
    if !whole || others || site.len() > 90 || site.contains(['?', '#', ' ']) || crate::keep::refuse_host(host).is_some() {
        return None;
    }
    Some(if site.matches('/').count() == 2 { format!("{site}/") } else { site.to_string() })
}

fn towns(recipe: &Recipe, rows: &[Vec<String>], now: f64) -> Vec<Document> {
    let mut best: HashMap<&str, Document> = HashMap::new();
    for row in rows {
        let [item, at, people, code, links, english, arabic, about, about_arabic] = &row[..] else { continue };
        // `Point(47.97 29.37)`: longitude first.
        let Some((longitude, latitude)) = at.strip_prefix("Point(").and_then(|p| p.strip_suffix(')')).and_then(|p| p.split_once(' ')) else { continue };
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
        let list = rows(
            "<http://www.wikidata.org/entity/Q1>\t<https://www.kfh.com>\t12\t\"KW\"\t\"Kuwait Finance House\"@en\t\"بيت التمويل الكويتي\"@ar\t\"Islamic \\\"bank\\\"\"@en\t\n\
             <http://www.wikidata.org/entity/Q2>\t<https://www.kfh.com/>\t2\t\t\"KFH app\"@en\t\t\t\n\
             <http://www.wikidata.org/entity/Q3>\t<https://www.facebook.com/x>\t90\t\t\"X\"@en\t\t\t\n\
             <http://www.wikidata.org/entity/Q4>\t<https://x.example/?a=b>\t90\t\t\"Y\"@en\t\t\t",
        );
        let names = rows("<http://www.wikidata.org/entity/Q1>\t\"KFH\"@en\n<http://www.wikidata.org/entity/Q1>\t\"بيتك\"@ar\n<http://www.wikidata.org/entity/Q1>\t\"kuwait finance house\"@en");
        let found = sites(&recipe, &list, &names, 1.0);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].url.as_str(), found[0].title.as_str(), found[0].text.as_str()), ("https://www.kfh.com/", "Kuwait Finance House", "Islamic \"bank\""));
        assert_eq!((found[0].names.clone(), found[0].region.as_deref()), (vec!["بيت التمويل الكويتي".to_string(), "KFH".into(), "بيتك".into()], Some("KW")));
        assert!(standing("300") > standing("50") && standing("300") <= 0.92);
    }

    #[test]
    fn a_town_is_where_it_is() {
        let recipe = crate::list::read().unwrap().into_iter().find(|r| r.id == "towns").unwrap();
        let list = rows("<http://www.wikidata.org/entity/Q35178>\t\"Point(47.978 29.369)\"^^<http://www.opengis.net/ont/geosparql#wktLiteral>\t60064\t\"KW\"\t150\t\"Kuwait City\"@en\t\"مدينة الكويت\"@ar\t\"capital of Kuwait\"@en\t");
        let found = towns(&recipe, &list, 1.0);
        let spot = found[0].place.clone().unwrap();
        assert_eq!((spot.latitude, spot.longitude, found[0].names[0].as_str(), found[0].facts[0].1.as_str()), (29.369, 47.978, "مدينة الكويت", "60064"));
    }
}

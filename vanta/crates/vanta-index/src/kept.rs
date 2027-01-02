//! Sites of Kuwait with the names people type, from a list written by hand (`kuwait.tsv`). Many of them don't answer programs from
//! abroad. Each one counts only while it stands on the public list of visited sites, so no address is ours alone.
use crate::{
    list::{Collected, Recipe, Work},
    visited,
};
use serde::Deserialize;
use std::collections::HashMap;
use vanta_core::{address::page_key, api::Millis};
use vanta_search::index::Document;

#[derive(Debug, Clone, Deserialize)]
pub struct Kept {
    /// The list of visited sites that has to have them.
    visited: String,
}

const SITES: &str = include_str!("../kuwait.tsv");
pub const CODE: &str = concat!(include_str!("kept.rs"), include_str!("../kuwait.tsv"));

pub fn collect(recipe: &Recipe, kept: &Kept, work: &Work) -> Result<Collected, String> {
    let (list, mark) = visited::newest(&kept.visited, work)?;
    let documents = read(recipe, SITES, &list, work.now);
    println!("  {} of {} stand on the list of visited sites", documents.len(), SITES.lines().filter(|l| !l.starts_with('#')).count());
    Ok(Collected { documents, mark, left: None })
}

fn read(recipe: &Recipe, sites: &str, visited: &str, now: Millis) -> Vec<Document> {
    let mut ranks: HashMap<String, (String, u32)> = HashMap::new();
    for (origin, rank) in visited::origins(visited) {
        let best = ranks.entry(page_key(&origin)).or_insert_with(|| (origin.clone(), rank));
        if rank < best.1 {
            *best = (origin, rank);
        }
    }
    let site = |line: &str| {
        let [host, english, arabic, others, about, about_arabic] = line.split('\t').collect::<Vec<_>>()[..] else { return None };
        let (origin, rank) = ranks.get(host)?;
        Some(Document {
            url: format!("{origin}/"),
            title: english.to_string(),
            names: [arabic].into_iter().chain(others.split('|')).filter(|n| !n.is_empty()).map(str::to_string).collect(),
            text: format!("{about}.\n{about_arabic}."),
            short: about.to_string(),
            region: Some("KW".into()),
            seen: now,
            collection: recipe.id.clone(),
            site: english.to_string(),
            official: true,
            standing: visited::standing(*rank).max(0.8),
            adult: Some(false),
            ..Default::default()
        })
    };
    sites.lines().filter(|l| !l.starts_with('#')).filter_map(site).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_site_counts_only_while_it_is_visited() {
        let recipe = crate::list::read().unwrap().into_iter().find(|r| r.id == "kuwait-sites").unwrap();
        let found = read(&recipe, SITES, "origin,rank\nhttps://www.moi.gov.kw,1000\nhttps://moi.gov.kw,5000\nhttps://other.example,1000\n", 1.0);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].url.as_str(), found[0].title.as_str(), found[0].names[0].as_str()), ("https://www.moi.gov.kw/", "Ministry of Interior", "وزارة الداخلية"));
        let hosts: Vec<&str> = SITES.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').next().unwrap_or_default()).collect();
        let all = hosts.iter().map(|h| format!("https://{h},1000\n")).collect::<String>();
        assert_eq!(read(&recipe, SITES, &all, 1.0).len(), hosts.len(), "a line has the wrong number of columns, or a host is refused or there twice");
    }
}

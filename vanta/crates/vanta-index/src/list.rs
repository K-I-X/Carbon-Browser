//! The list of collections, `collections.json`, and what is known of each one from the last time.
use crate::{commons, git, kept, osm, overture, visited, wiki, wikidata};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf, time::Instant};
use vanta_core::api::Millis;
use vanta_search::index::Document;

/// Somewhere documents come from, as the list describes it.
#[derive(Debug, Clone, Deserialize)]
pub struct Recipe {
    pub id: String,
    pub name: String,
    pub licence: String,
    pub credit: String,
    pub link: String,
    /// Days until it is looked at again.
    pub every: f64,
    /// How well known its pages are, 0 to 1, when nothing better is known.
    pub standing: f64,
    /// How much text is kept of a page.
    pub letters: usize,
    pub from: From,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum From {
    Git(git::Git),
    Visited(visited::Visited),
    Wiki(wiki::Wiki),
    Commons(commons::Commons),
    Kept(kept::Kept),
    Osm(osm::Osm),
    Overture(overture::Overture),
    Wikidata(wikidata::Wikidata),
}

impl From {
    /// The code that reads it. When it changes, what was read with the old one is read again.
    pub fn code(&self) -> &'static str {
        match self {
            From::Git(_) => git::CODE,
            From::Kept(_) => kept::CODE,
            From::Osm(_) => osm::CODE,
            From::Overture(_) => overture::CODE,
            From::Wikidata(_) => wikidata::CODE,
            // A month's work is not thrown away for a changed line; `--again` does that.
            From::Visited(_) | From::Wiki(_) | From::Commons(_) => "",
        }
    }
}

pub fn read() -> Result<Vec<Recipe>, String> {
    serde_json::from_str(include_str!("../collections.json")).map_err(|e| format!("collections.json: {e}"))
}

/// What a collection knew when it was last looked at.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Last {
    pub at: Millis,
    /// Where its source stood: a commit, a month.
    pub mark: String,
    /// Of the recipe and of the code that read it.
    pub recipe: i64,
    pub documents: usize,
    /// Why it isn't complete or couldn't be renewed.
    pub trouble: Option<String>,
}

pub type State = BTreeMap<String, Last>;

/// Where the builder works, and until when.
pub struct Work {
    pub folder: PathBuf,
    pub now: Millis,
    /// Long steps stop here and go on next time.
    pub until: Instant,
}

impl Work {
    pub fn is_over(&self) -> bool {
        Instant::now() >= self.until
    }
}

pub struct Collected {
    /// All of them, old ones that still count too.
    pub documents: Vec<Document>,
    pub mark: String,
    /// What is still to be done next time.
    pub left: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_can_be_read_and_every_collection_says_whose_it_is() {
        let all = read().unwrap();
        for r in &all {
            assert!(!r.name.is_empty() && !r.licence.is_empty() && !r.credit.is_empty() && r.link.starts_with("https://"), "{}", r.id);
            assert!(r.every >= 1.0 && (0.0..=1.0).contains(&r.standing) && r.letters > 0, "{}", r.id);
            assert_eq!(all.iter().filter(|o| o.id == r.id).count(), 1, "{}", r.id);
        }
    }
}

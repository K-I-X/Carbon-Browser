//! Programs and packages, only when a question is about one. Who wrote them is left out while reading: these services hold
//! names and email addresses that nobody here needs.
use super::{CHANGED, Said, about, address, each, found, has_site, json, link_on, names_site, text, when};
use crate::source::{Ask, Reply, Request, Source};
use serde_json::Value;
use vanta_core::api::search::{Found, SearchKind, Source as About};

const WEB: &[SearchKind] = &[SearchKind::Web];

/// Asks when a word says that it is wanted or the person named its site. Returns the words without that.
fn wanted(ask: &Ask, had: &[Vec<u8>], cues: &str, site: &str) -> Option<String> {
    if !had.is_empty() || ask.search.page > 1 || !has_site(ask, &[site]) {
        return None;
    }
    let mut said = Said::of(ask);
    let cue = said.take(cues).is_some();
    said.take_all(cues);
    let words = said.thing();
    ((cue || names_site(ask, &[site])) && !words.is_empty() && words.len() <= 200).then_some(words)
}

/// `Rust, MIT, 12345 stars` behind what it says about itself.
fn with_facts(says: String, facts: &[String]) -> String {
    let facts: Vec<&str> = facts.iter().map(String::as_str).filter(|f| !f.is_empty()).collect();
    match (says.is_empty(), facts.is_empty()) {
        (_, true) => says,
        (true, _) => facts.join(", "),
        _ => format!("{says} ({})", facts.join(", ")),
    }
}

pub struct Github;

impl Source for Github {
    fn about(&self) -> About {
        about("github", "GitHub", WEB, "GitHub", "https://github.com/")
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        const CUES: &str = "github|repo|repository|repositories|open source|source code|library|libraries|framework|sdk|مفتوح المصدر|مكتبه برمجيه|كود";
        let Some(words) = wanted(ask, had, CUES, "github.com") else { return vec![] };
        let accept = ("Accept".to_string(), "application/vnd.github+json".to_string());
        vec![Request { headers: vec![accept], ..Request::get(address("https://api.github.com/search/repositories", &[("q", &words), ("per_page", "10")])) }]
    }

    fn read(&self, _: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let answer = json(had.first().ok_or(CHANGED)?)?;
        let items = each(&answer["items"], |repo| {
            let licence = text(&repo["license"]["spdx_id"], 40);
            let facts = [
                text(&repo["language"], 40),
                // It says so when it can't tell.
                if licence == "NOASSERTION" { String::new() } else { licence },
                repo["stargazers_count"].as_u64().map(|n| format!("{n} stars")).unwrap_or_default(),
            ];
            let mut item = found(link_on(repo["html_url"].as_str()?, "github.com")?, text(&repo["full_name"], 150), with_facts(text(&repo["description"], 300), &facts))?;
            item.date = repo["pushed_at"].as_str().and_then(when);
            Some(item)
        })?;
        Ok(Reply { items, ..Default::default() })
    }
}

pub struct Npm;

impl Source for Npm {
    fn about(&self) -> About {
        about("npm", "npm", WEB, "npm", "https://www.npmjs.com/")
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let Some(words) = wanted(ask, had, "npm|npm package|node package|node module|nodejs package", "npmjs.com") else { return vec![] };
        vec![Request::get(address("https://registry.npmjs.org/-/v1/search", &[("text", &words), ("size", "10")]))]
    }

    fn read(&self, _: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let answer = json(had.first().ok_or(CHANGED)?)?;
        let items = each(&answer["objects"], |object| {
            let package = &object["package"];
            let weekly = object["downloads"]["weekly"].as_u64().map(|n| format!("{n} downloads a week")).unwrap_or_default();
            packaged(package, link_on(package["links"]["npm"].as_str()?, "npmjs.com")?, [text(&package["version"], 40), text(&package["license"], 40), weekly])
        })?;
        Ok(Reply { items, ..Default::default() })
    }
}

fn packaged(package: &Value, url: String, facts: [String; 3]) -> Option<Found> {
    let mut item = found(url, text(&package["name"], 150), with_facts(text(&package["description"], 300), &facts))?;
    item.date = package["date"].as_str().or(package["updated_at"].as_str()).and_then(when);
    Some(item)
}

/// Packages for Rust. It wants to know whom to write to.
pub struct Crates {
    pub contact: String,
}

impl Source for Crates {
    fn about(&self) -> About {
        About { needs: super::others::needs_contact(&self.contact), sees: super::others::TELLS_CONTACT.into(), ..about("crates", "crates.io", WEB, "crates.io", "https://crates.io/") }
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let Some(words) = wanted(ask, had, "crate|crates|cargo|rust library|rust crate", "crates.io") else { return vec![] };
        vec![super::others::with_contact(&self.contact, address("https://crates.io/api/v1/crates", &[("q", &words), ("per_page", "10")]))]
    }

    fn read(&self, _: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let answer = json(had.first().ok_or(CHANGED)?)?;
        let items = each(&answer["crates"], |package| {
            let name = package["name"].as_str().filter(|n| n.len() <= 64 && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'))?;
            let lately = package["recent_downloads"].as_u64().map(|n| format!("{n} recent downloads")).unwrap_or_default();
            packaged(package, format!("https://crates.io/crates/{name}"), [text(&package["max_version"], 40), String::new(), lately])
        })?;
        Ok(Reply { items, ..Default::default() })
    }
}

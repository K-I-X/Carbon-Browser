//! What people say to each other.
use super::{CHANGED, Said, about, address, each, found, has_site, json, link_on, names, news::reply, text, when};
use crate::{
    source::{Ask, Reply, Request, Source},
    understand::Want,
};
use std::time::Duration;
use vanta_core::api::search::{SearchKind, Source as About};

const TALK: &str = "hacker news|hackernews|forum|discussion|discussions|opinions|reddit";
const PAGE: usize = 20;

/// Hacker News, searched by Algolia.
pub struct HackerNews;

impl Source for HackerNews {
    fn about(&self) -> About {
        About {
            filters: names(&["date", "order"]),
            ..about("hackernews", "Hacker News", &[SearchKind::Discussions, SearchKind::Web], "Hacker News, search by Algolia", "https://hn.algolia.com/")
        }
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let (query, view) = (ask.query, ask.search.kind == SearchKind::Discussions);
        // Everything there is in English.
        let english = query.speaks == "en" && query.language.as_deref().is_none_or(|l| l == "en");
        let mut said = Said::of(ask);
        said.take_all(TALK);
        let words = said.thing();
        let wanted = view || query.wants(Want::Talk) && ask.search.page <= 1;
        if !had.is_empty() || !wanted || !english || words.is_empty() || !has_site(ask, &["news.ycombinator.com"]) {
            return vec![];
        }
        let newest = ask.search.filters.get("order").is_some_and(|o| o == "date");
        let base = if newest { "https://hn.algolia.com/api/v1/search_by_date" } else { "https://hn.algolia.com/api/v1/search" };
        let mut when = vec![];
        if let Some(from) = query.from {
            when.push(format!("created_at_i>={}", (from / 1000.0) as i64));
        }
        if let Some(to) = query.to {
            when.push(format!("created_at_i<{}", (to / 1000.0) as i64));
        }
        let (page, when, count) = (ask.search.page.saturating_sub(1).min(40).to_string(), when.join(","), PAGE.to_string());
        let mut asked = vec![("query", words.as_str()), ("tags", "story"), ("hitsPerPage", &count), ("page", &page)];
        if !when.is_empty() {
            asked.push(("numericFilters", &when));
        }
        // Three of six live questions took longer than the usual four seconds. Late answers stand below, so waiting costs nothing.
        vec![Request { wait: Duration::from_secs(7), ..Request::get(address(base, &asked)) }]
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let answer = json(had.first().ok_or(CHANGED)?)?;
        let items = each(&answer["hits"], |hit| {
            let id: u64 = hit["objectID"].as_str()?.parse().ok()?;
            let says = format!("{} points, {} comments", hit["points"].as_u64().unwrap_or(0), hit["num_comments"].as_u64().unwrap_or(0));
            let mut thread = found(format!("https://news.ycombinator.com/item?id={id}"), text(&hit["title"], 200), says)?;
            thread.date = hit["created_at"].as_str().and_then(when);
            thread.language = Some("en".into());
            Some(thread)
        })?;
        let more = answer["nbPages"].as_u64().unwrap_or(0) > u64::from(ask.search.page.max(1));
        Ok(Reply { more: more && ask.search.kind == SearchKind::Discussions, ..reply(ask, SearchKind::Discussions, items) })
    }
}

/// Stack Overflow and its sisters. Off until somebody has read the terms.
pub struct StackExchange;

impl Source for StackExchange {
    fn about(&self) -> About {
        About {
            needs: Some("Its terms have to be read first: stackoverflow.com/legal/api-terms-of-use".into()),
            filters: names(&["date"]),
            ..about("stackexchange", "Stack Overflow", &[SearchKind::Discussions, SearchKind::Web], "Stack Overflow, CC BY-SA 4.0", "https://stackoverflow.com/help/licensing")
        }
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let query = ask.query;
        let wanted = ask.search.kind == SearchKind::Discussions || query.wants(Want::Error);
        if !had.is_empty() || !wanted || query.speaks != "en" || ask.search.page > 1 || query.plain.is_empty() || !has_site(ask, &["stackoverflow.com"]) {
            return vec![];
        }
        let base = "https://api.stackexchange.com/2.3/search/advanced";
        vec![Request::get(address(base, &[("site", "stackoverflow"), ("q", &Said::of(ask).thing()), ("order", "desc"), ("sort", "relevance"), ("pagesize", "10")]))]
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let answer = json(had.first().ok_or(CHANGED)?)?;
        let items = each(&answer["items"], |item| {
            let solved = if item["is_answered"].as_bool() == Some(true) { "answered" } else { "no accepted answer" };
            let says = format!("{} votes, {} answers, {solved} (CC BY-SA 4.0)", item["score"].as_i64().unwrap_or(0), item["answer_count"].as_u64().unwrap_or(0));
            let mut thread = found(link_on(item["link"].as_str()?, "stackoverflow.com")?, text(&item["title"], 200), says)?;
            thread.date = item["last_activity_date"].as_f64().map(|s| s * 1000.0);
            thread.language = Some("en".into());
            Some(thread)
        })?;
        Ok(reply(ask, SearchKind::Discussions, items))
    }
}

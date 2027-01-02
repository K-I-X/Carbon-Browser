//! News. Little of it may be passed on, so the sources say how little they have.
use super::{CHANGED, Said, about, address, clean, each, found, has_site, json, link, link_on, names, text, when};
use crate::{
    source::{Ask, Reply, Request, Source},
    understand::Want,
};
use vanta_core::api::search::{Found, Group, SearchKind, Source as About};

/// The words that only say that news are wanted.
const NEWS: &str = "news|breaking news|headlines|latest|today|اخبار|خبر عاجل|عاجل|اخر|اليوم|احدث";

/// Results on a view of their own are the results; on the web page they are a part of it.
pub(super) fn reply(ask: &Ask, kind: SearchKind, items: Vec<Found>) -> Reply {
    if ask.search.kind == SearchKind::Web {
        Reply { groups: vec![Group { kind, after: 0, items }], ..Default::default() }
    } else {
        Reply { items, ..Default::default() }
    }
}

/// What stands between `<name>` and `</name>` in a piece of a feed.
fn between<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let (open, close) = (format!("<{name}>"), format!("</{name}>"));
    let from = text.find(&open)? + open.len();
    let inside = &text[from..from + text[from..].find(&close)?];
    let inside = inside.trim();
    Some(inside.strip_prefix("<![CDATA[").and_then(|t| t.strip_suffix("]]>")).unwrap_or(inside))
}

/// Reports by volunteers from many countries, in English and Arabic.
pub struct GlobalVoices;

impl Source for GlobalVoices {
    fn about(&self) -> About {
        About {
            holds: Some("About ten reports a week by volunteers from many countries: background, no breaking news.".into()),
            filters: names(&["date", "language", "order"]),
            ..about("globalvoices", "Global Voices", &[SearchKind::News, SearchKind::Web], "Global Voices, CC BY", "https://globalvoices.org/about/global-voices-attribution-policy/")
        }
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let site = if ask.query.language.as_deref().unwrap_or(ask.query.speaks) == "ar" { "ar.globalvoices.org" } else { "globalvoices.org" };
        let other = ask.query.language.as_deref().is_some_and(|l| !matches!(l, "ar" | "en"));
        let wanted = ask.search.kind == SearchKind::News || ask.query.wants(Want::News);
        if !had.is_empty() || !wanted || other || ask.search.page > 1 || !has_site(ask, &[site]) {
            return vec![];
        }
        let mut said = Said::of(ask);
        said.take_all(NEWS);
        let words = said.thing();
        let url = if words.is_empty() { format!("https://{site}/feed/") } else { address(&format!("https://{site}/"), &[("s", &words), ("feed", "rss2")]) };
        // The whole stories are in the answer.
        vec![Request { most: 3 * 1024 * 1024, ..Request::get(url) }]
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let feed = had.first().and_then(|h| std::str::from_utf8(h).ok()).filter(|f| f.contains("<rss")).ok_or(CHANGED)?;
        let all: Vec<&str> = feed.split("<item>").skip(1).take(30).collect();
        let items: Vec<Found> = all
            .iter()
            .filter_map(|item| {
                let item = item.split("</item>").next()?;
                let url = link_on(&clean(between(item, "link")?, 2000), "globalvoices.org")?;
                let author = between(item, "dc:creator").map(|a| clean(a, 80)).filter(|a| !a.is_empty()).map(|a| format!("{a}, ")).unwrap_or_default();
                // The feed ends each one with a line on where it was first published.
                let says = clean(between(item, "description")?, 400);
                let mut story = found(url, clean(between(item, "title")?, 200), format!("{says} ({author}Global Voices, CC BY)"))?;
                story.date = between(item, "pubDate").and_then(when);
                Some(story)
            })
            .collect();
        if items.is_empty() && !all.is_empty() {
            return Err(CHANGED.into());
        }
        Ok(reply(ask, SearchKind::News, items))
    }
}

/// News of the whole world. Its terms can't be read at the moment, so it stays off.
pub struct Gdelt;

impl Source for Gdelt {
    fn about(&self) -> About {
        About {
            needs: Some("Its terms have to be read first: gdeltproject.org/about.html".into()),
            filters: names(&["date"]),
            ..about("gdelt", "GDELT", &[SearchKind::News], "The GDELT Project", "https://www.gdeltproject.org/")
        }
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let mut said = Said::of(ask);
        said.take_all(NEWS);
        let mut words = said.thing();
        // It finds English words only, and refuses short ones.
        if !had.is_empty() || ask.query.speaks != "en" || words.len() < 3 || ask.search.page > 1 {
            return vec![];
        }
        match ask.query.language.as_deref() {
            Some("ar") => words += " sourcelang:arabic",
            Some("en") => words += " sourcelang:english",
            Some(_) => return vec![],
            None => {}
        }
        if ask.query.only_region && ask.query.region.as_deref() == Some("KW") {
            words += " sourcecountry:kuwait";
        }
        vec![Request::get(address(
            "https://api.gdeltproject.org/api/v2/doc/doc",
            &[("query", &words), ("mode", "artlist"), ("format", "json"), ("maxrecords", "50"), ("sort", "hybridrel"), ("timespan", "1w")],
        ))]
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let answer = json(had.first().ok_or(CHANGED)?)?;
        // Nothing found is `{}`.
        if answer.as_object().is_some_and(serde_json::Map::is_empty) {
            return Ok(Reply::default());
        }
        let items = each(&answer["articles"], |a| {
            let mut story = found(link(a["url"].as_str()?)?, text(&a["title"], 200), String::new())?;
            story.date = a["seendate"].as_str().and_then(seen);
            Some(story)
        })?;
        Ok(reply(ask, SearchKind::News, items))
    }
}

/// `20270102T091500Z`
fn seen(text: &str) -> Option<f64> {
    let (day, time) = text.split_once('T')?;
    let part = |t: &str, from: usize, to: usize| t.get(from..to).map(str::to_string);
    when(&format!("{}-{}-{}T{}:{}:00Z", part(day, 0, 4)?, part(day, 4, 6)?, part(day, 6, 8)?, part(time, 0, 2)?, part(time, 2, 4)?))
}

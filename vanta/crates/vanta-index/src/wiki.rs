//! Articles of Wikipedia and Wikivoyage: the beginning of the most read ones, and of all about Kuwait. What is read comes from
//! the hourly page views Wikimedia publishes; the texts from each wiki's own API, twenty pages at a time, one request after the
//! other.
use crate::{
    fetch::{self, encoded},
    list::{Collected, Recipe, Work},
    marks::sentence,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::{Duration, Instant},
};
use vanta_core::api::{
    Millis,
    search::{Picture, Spot},
};
use vanta_search::index::Document;

#[derive(Debug, Clone, Deserialize)]
pub struct Wiki {
    /// `en.wikipedia.org`
    pub host: String,
    /// The wiki's name in the page views: `en`, `ar`, `en.voy`.
    views: String,
    /// How many of the most read ones.
    most: usize,
    /// The language whose title is kept as another name.
    #[serde(default)]
    other: String,
    /// Countries, and the search that finds all articles about them: those belong in whether they are read or not.
    #[serde(default)]
    also: Vec<(String, String)>,
    /// Part of a run this may take.
    minutes: u64,
}

/// Every wiki whose page views are kept when the lists are read, so they are read once for all.
const VIEWS: [&str; 3] = ["en", "ar", "en.voy"];
/// Hours of the last month that stand for all of it, as day and hour: every weekday and every part of the day.
const HOURS: [(i8, i8); 10] = [(2, 1), (5, 18), (8, 11), (11, 5), (14, 20), (17, 8), (20, 15), (23, 22), (25, 13), (27, 17)];
/// After every answer of Wikimedia's. Twenty articles take them about two seconds, so this makes some 25 requests a minute of the 200
/// that are allowed.
pub const PAUSE: Duration = Duration::from_millis(400);
/// The API gives the beginning of at most this many pages at once.
const AT_ONCE: usize = 20;
/// Days after which an article is read again.
const AGAIN: f64 = 90.0;

pub fn collect(recipe: &Recipe, wiki: &Wiki, old: Vec<Document>, work: &Work) -> Result<Collected, String> {
    let until = work.until.min(Instant::now() + Duration::from_secs(wiki.minutes * 60));
    let (month, read) = most_read(&wiki.views, work)?;
    let mut wanted: Vec<(String, f64)> = vec![];
    let mut had: HashSet<String> = HashSet::new();
    for (n, title) in read.iter().take(wiki.most).enumerate() {
        had.insert(title.clone());
        wanted.push((title.clone(), standing(n, wiki.most)));
    }
    let place: HashMap<&String, usize> = read.iter().enumerate().map(|(n, t)| (t, n)).collect();
    // Titles that led to nothing, or to an article that is there under another title, aren't asked again until the next month.
    let memory = work.folder.join(format!("{}.json", recipe.id));
    let mut nothing: Nothing = std::fs::read(&memory).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default();
    if nothing.month != month {
        nothing = Nothing { month: month.clone(), titles: HashSet::new(), about: nothing.about };
    }
    let mut trouble = None;
    let mut about: HashMap<String, &String> = HashMap::new();
    for (country, search) in &wiki.also {
        // Their search is often too busy. Then the titles it found the last time do.
        match titles_of(wiki, search) {
            Ok(titles) => _ = nothing.about.insert(country.clone(), titles),
            Err(e) => trouble = Some(e),
        }
        for title in nothing.about.get(country).into_iter().flatten().cloned() {
            about.insert(title.clone(), country);
            if had.insert(title.clone()) {
                let n = place.get(&title).copied().unwrap_or(read.len());
                wanted.push((title, standing(n, wiki.most).min(0.45)));
            }
        }
    }
    let mut pages: HashMap<String, Document> = old.into_iter().filter_map(|d| Some((title_of(&d.url)?, d))).collect();
    let mut due: Vec<&(String, f64)> =
        wanted.iter().filter(|(t, _)| !nothing.titles.contains(t) && pages.get(t).is_none_or(|p| work.now - p.seen > AGAIN * 86_400_000.0)).collect();
    // New ones first, Kuwait's before the others, in the order they are read; then the ones read longest ago.
    let seen = |title: &String| pages.get(title).map_or(0.0, |p| p.seen);
    due.sort_by(|(a, _), (b, _)| seen(a).total_cmp(&seen(b)).then(about.contains_key(b).cmp(&about.contains_key(a))));
    let before = ASKED.load(Relaxed);
    let mut asked = 0;
    for some in due.chunks(AT_ONCE) {
        if Instant::now() >= until {
            break;
        }
        match ask(wiki, some.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>().join("|")) {
            Ok(found) => {
                let found: HashMap<String, Document> = found.iter().filter_map(|p| article(recipe, wiki, p, work.now)).collect();
                for (title, _) in some {
                    if !found.contains_key(title) {
                        pages.remove(title);
                        nothing.titles.insert(title.clone());
                    }
                }
                pages.extend(found);
                asked += some.len();
            }
            Err(e) => {
                trouble = Some(e);
                break;
            }
        }
        std::thread::sleep(PAUSE);
    }
    std::fs::write(&memory, serde_json::to_vec(&nothing).map_err(|e| e.to_string())?).map_err(|e| format!("{}: {e}", memory.display()))?;
    let left = due.len() - asked;
    println!("  {} wanted, {asked} asked now in {} requests, {} led to nothing of their own", wanted.len(), ASKED.load(Relaxed) - before, nothing.titles.len());
    let wanted: HashMap<String, f64> = wanted.into_iter().collect();
    let mut documents: Vec<Document> = pages
        .into_iter()
        .filter_map(|(title, mut page)| {
            page.standing = *wanted.get(&title)?;
            page.region = about.get(&title).map(|c| (*c).clone());
            Some(page)
        })
        .collect();
    documents.sort_by(|a, b| b.standing.total_cmp(&a.standing).then_with(|| a.url.cmp(&b.url)));
    let left = match trouble {
        Some(e) => Some(format!("{left} articles are still to be read: {e}")),
        None => (left > 0).then(|| format!("{left} articles are still to be read")),
    };
    Ok(Collected { documents, mark: month, left })
}

#[derive(Default, Serialize, Deserialize)]
struct Nothing {
    month: String,
    titles: HashSet<String>,
    /// What the search for a country found the last time.
    #[serde(default)]
    about: HashMap<String, Vec<String>>,
}

/// By the place among the most read: the first ones are far better known than the rest, and the last ones still known.
fn standing(place: usize, most: usize) -> f64 {
    0.9 - 0.45 * ((place + 1) as f64).ln() / (most.max(2) as f64).ln().max(1.0)
}

/// Titles of one wiki, most read first, with the month they are of. Reads the month's files when that wasn't done yet.
fn most_read(wiki: &str, work: &Work) -> Result<(String, Vec<String>), String> {
    let now = jiff::Timestamp::from_millisecond(work.now as i64).map_err(|e| e.to_string())?.to_zoned_datetime(jiff::tz::TimeZone::UTC).date();
    let last = now.first_of_month().saturating_sub(jiff::Span::new().months(1));
    let (year, month) = (last.strftime("%Y").to_string(), last.strftime("%Y-%m").to_string());
    let list = |wiki: &str, month: &str| -> PathBuf { work.folder.join(format!("read-{wiki}-{month}.txt")) };
    if !list(wiki, &month).exists() {
        let mut views: HashMap<&str, HashMap<String, f64>> = VIEWS.iter().map(|w| (*w, HashMap::new())).collect();
        let file = work.folder.join("views.gz");
        for (day, hour) in HOURS {
            let compact = month.replace('-', "");
            let url = format!("https://dumps.wikimedia.org/other/pageviews/{year}/{month}/pageviews-{compact}{day:02}-{hour:02}0000.gz");
            std::fs::write(&file, fetch::content(&url, fetch::Limits { megabytes: 200, ..fetch::LARGE }, &[])?).map_err(|e| format!("{}: {e}", file.display()))?;
            count(&fetch::run("gzip", &["-dc", &file.to_string_lossy()])?, &mut views);
            std::thread::sleep(PAUSE);
        }
        _ = std::fs::remove_file(&file);
        for (wiki, titles) in views {
            let mut titles: Vec<(String, f64)> = titles.into_iter().filter(|(_, n)| *n >= 2.0).collect();
            titles.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            titles.truncate(150_000);
            let text = titles.into_iter().map(|(t, _)| t).collect::<Vec<_>>().join("\n");
            std::fs::write(list(wiki, &month), text).map_err(|e| e.to_string())?;
        }
    }
    let text = std::fs::read_to_string(list(wiki, &month)).map_err(|e| e.to_string())?;
    Ok((month, text.lines().map(str::to_string).collect()))
}

/// Lines like `en.m Kuwait_City 123 0`. The root is added up, so a day's sensation doesn't count as much as what is read always.
fn count(hour: &[u8], views: &mut HashMap<&str, HashMap<String, f64>>) {
    for line in hour.split(|b| *b == b'\n') {
        let mut parts = line.split(|b| *b == b' ');
        let (Some(wiki), Some(title), Some(number)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let Ok(wiki) = std::str::from_utf8(wiki) else { continue };
        // `en.m` is the same wiki on a phone, `en.m.voy` too.
        let wiki = match wiki.split_once(".m") {
            Some((language, rest)) if rest.is_empty() || rest.starts_with('.') => format!("{language}{rest}"),
            _ => wiki.to_string(),
        };
        let Some(titles) = views.get_mut(wiki.as_str()) else { continue };
        let Ok(title) = std::str::from_utf8(title) else { continue };
        let number: f64 = std::str::from_utf8(number).ok().and_then(|n| n.parse().ok()).unwrap_or(0.0);
        if is_article(title) {
            *titles.entry(title.replace('_', " ")).or_default() += number.sqrt();
        }
    }
}

/// `Talk:Kuwait` and `خاص:بحث` are no articles; `Avatar:_Fire_and_Ash` is one.
fn is_article(title: &str) -> bool {
    let space = title.split_once(':').is_some_and(|(name, rest)| !name.is_empty() && !rest.starts_with('_') && !rest.is_empty());
    !space && !title.contains(['#', '<', '>', '[', ']', '|', '{', '}']) && title.len() < 250 && !matches!(title, "-" | "Main_Page" | "الصفحة_الرئيسية" | "undefined" | "index.php")
}

/// Requests so far, for the log.
static ASKED: AtomicUsize = AtomicUsize::new(0);

/// Asks an API of Wikimedia's. It says when it is too busy; then it gets time, and after the third time we stop for today.
pub fn api(host: &str, query: &str) -> Result<Value, String> {
    let url = format!("https://{host}/w/api.php?action=query&format=json&formatversion=2&maxlag=5&{query}");
    for wait in [10, 30, 0] {
        ASKED.fetch_add(1, Relaxed);
        let answer: Value = serde_json::from_slice(&fetch::content(&url, fetch::USUAL, &[])?).map_err(|e| format!("{host}: {e}"))?;
        let Some(code) = answer["error"]["code"].as_str() else { return Ok(answer) };
        if !matches!(code, "maxlag" | "ratelimited" | "readonly" | "cirrussearch-too-busy-error" | "cirrussearch-backend-error") || wait == 0 {
            return Err(format!("{host}: {code}"));
        }
        std::thread::sleep(Duration::from_secs(wait));
    }
    Err(format!("{host} is too busy"))
}

/// The pages of an answer, and what has to be asked with to go on. Some lists come in several answers for the same pages.
pub fn pages(host: &str, query: &str, rounds: usize) -> Result<Vec<Value>, String> {
    let mut all: Vec<Value> = vec![];
    let mut more = String::new();
    for _ in 0..rounds {
        let mut answer = api(host, &format!("{query}{more}"))?;
        for page in answer["query"]["pages"].as_array_mut().map(std::mem::take).unwrap_or_default() {
            let same = all.iter().position(|p| p["title"] == page["title"]);
            match (same, page) {
                (Some(at), Value::Object(new)) => {
                    for (name, value) in new {
                        match (&mut all[at][&name], value) {
                            (Value::Array(list), Value::Array(more)) => list.extend(more),
                            (old, value) => *old = value,
                        }
                    }
                }
                (_, page) => all.push(page),
            }
        }
        let Some(next) = answer["continue"].as_object() else { break };
        more = next.iter().map(|(n, v)| format!("&{n}={}", encoded(v.as_str().map_or_else(|| v.to_string(), str::to_string).as_str()))).collect();
        std::thread::sleep(PAUSE);
    }
    Ok(all)
}

/// All articles a search of the wiki's own finds, at most a few thousand.
fn titles_of(wiki: &Wiki, search: &str) -> Result<Vec<String>, String> {
    let mut out = vec![];
    for page in 0..8 {
        let answer = api(&wiki.host, &format!("list=search&srnamespace=0&srlimit=500&srprop=&srinfo=&sroffset={}&srsearch={}", page * 500, encoded(search)))?;
        let found: Vec<String> = answer["query"]["search"].as_array().into_iter().flatten().filter_map(|p| p["title"].as_str()).map(str::to_string).collect();
        let last = found.len() < 500;
        out.extend(found);
        std::thread::sleep(PAUSE);
        if last {
            break;
        }
    }
    Ok(out)
}

fn ask(wiki: &Wiki, titles: String) -> Result<Vec<Value>, String> {
    let other = if wiki.other.is_empty() { String::new() } else { format!("&lllang={}&lllimit=500", wiki.other) };
    let query = format!(
        "prop=extracts|pageprops|description|coordinates|pageimages|revisions{}&exintro=1&explaintext=1&exlimit={AT_ONCE}&colimit=500&piprop=name&pilimit=50&pilicense=free&rvprop=timestamp\
         &ppprop=disambiguation|wikibase_item{other}&titles={}",
        if wiki.other.is_empty() { "" } else { "|langlinks" },
        encoded(&titles)
    );
    pages(&wiki.host, &query.replace('|', "%7C"), 4)
}

/// An article's title and what the index keeps of it.
fn article(recipe: &Recipe, wiki: &Wiki, page: &Value, now: Millis) -> Option<(String, Document)> {
    let title = page["title"].as_str()?.to_string();
    if page["missing"] == true || page["ns"] != 0 {
        return None;
    }
    let language = wiki.host.split('.').next().unwrap_or_default();
    let unclear = page["pageprops"].get("disambiguation").is_some();
    let text: String = page["extract"].as_str()?.lines().map(tidy).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n");
    // A list of meanings helps nobody here, and a few words are a stub.
    if unclear || text.chars().count() < 60 {
        return None;
    }
    let short = page["description"].as_str().unwrap_or_default().trim();
    let other = page["langlinks"][0]["title"].as_str().map(str::to_string);
    let place = page["coordinates"][0]["lat"].as_f64().zip(page["coordinates"][0]["lon"].as_f64()).filter(|_| page["coordinates"][0]["globe"].as_str().unwrap_or("earth") == "earth");
    let document = Document {
        url: format!("https://{}/wiki/{}", wiki.host, address(&title)),
        text: shortened(&text, recipe.letters),
        // `Mercury (planet)` is called Mercury.
        names: title.split_once(" (").map(|(bare, _)| bare.to_string()).into_iter().chain(other).collect(),
        title: title.clone(),
        short: short.chars().take(200).collect(),
        language: Some(language.to_string()),
        date: page["revisions"][0]["timestamp"].as_str().and_then(|t| t.parse::<jiff::Timestamp>().ok()).map(|t| t.as_millisecond() as Millis),
        seen: now,
        collection: recipe.id.clone(),
        site: if wiki.host.ends_with("wikivoyage.org") { "Wikivoyage".into() } else if language == "ar" { "ويكيبيديا".into() } else { "Wikipedia".into() },
        standing: recipe.standing,
        adult: Some(false),
        place: place.map(|(latitude, longitude)| Spot { latitude, longitude, ..Default::default() }),
        // Only the file's name. Its author and licence come from Commons, and without them it doesn't go in.
        picture: page["pageimage"].as_str().map(|file| Picture { full: file.to_string(), ..Default::default() }),
        ..Default::default()
    };
    Some((title, document))
}

/// Without what is left over where sounds and other scripts stood: `Kuwait ( ; Arabic: الكويت) is`.
fn tidy(line: &str) -> String {
    let mut text = line.split_whitespace().collect::<Vec<_>>().join(" ");
    for (from, to) in [("( ; ", "("), ("(; ", "("), ("( , ", "("), ("(, ", "("), ("( ", "("), (" ;)", ")"), (" )", ")"), ("()", ""), (" ,", ","), (" .", "."), ("  ", " ")] {
        text = text.replace(from, to);
    }
    text.trim().to_string()
}

/// Whole paragraphs, and of the last one whole sentences.
fn shortened(text: &str, letters: usize) -> String {
    let mut out = String::new();
    let mut left = letters;
    for line in text.lines() {
        let kept = sentence(line, left);
        if kept.is_empty() {
            break;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(kept);
        left = left.saturating_sub(kept.chars().count());
        if kept.len() < line.len() || left < 80 {
            break;
        }
    }
    out
}

/// A title in an address, as the wiki writes it. Arabic letters stay: the engine and the browser encode them the same way.
fn address(title: &str) -> String {
    title.replace(' ', "_").replace('%', "%25").replace('?', "%3F").replace('#', "%23").replace('"', "%22")
}

pub fn title_of(url: &str) -> Option<String> {
    let title = url.split_once("/wiki/")?.1;
    Some(title.replace("%22", "\"").replace("%23", "#").replace("%3F", "?").replace("%25", "%").replace('_', " "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn page_views_are_added_up_over_phones_and_without_what_is_no_article() {
        let mut views: HashMap<&str, HashMap<String, f64>> = VIEWS.iter().map(|w| (*w, HashMap::new())).collect();
        count("en Kuwait_City 100 0\nen.m Kuwait_City 25 0\nen Talk:Kuwait 900 0\nen Avatar:_Fire_and_Ash 4 0\nar.m الكويت 9 0\nen.m.voy Kuwait 16 0\nde Kuwait 5 0\nen Main_Page 9 0\nen \n\nar خاص:بحث 9 0".as_bytes(), &mut views);
        assert_eq!(views["en"], HashMap::from([("Kuwait City".to_string(), 15.0), ("Avatar: Fire and Ash".into(), 2.0)]));
        assert_eq!(views["ar"], HashMap::from([("الكويت".to_string(), 3.0)]));
        assert_eq!(views["en.voy"], HashMap::from([("Kuwait".to_string(), 4.0)]));
        assert!(standing(0, 50_000) > 0.89 && standing(49_999, 50_000) > 0.4 && standing(10, 50_000) > standing(11, 50_000));
    }

    #[test]
    fn an_article_keeps_its_names_place_and_date() {
        let recipe = crate::list::read().unwrap().into_iter().find(|r| r.id == "wikipedia-en").unwrap();
        let crate::list::From::Wiki(wiki) = &recipe.from else { panic!("no wiki") };
        let page = json!({"ns": 0, "title": "Mercury (planet)", "description": "First planet from the Sun",
            "extract": "Mercury ( ; Arabic: عطارد) is the first planet from the Sun and the smallest in the Solar System.\n\nIt has no moons , and few know that it is hot.",
            "langlinks": [{"lang": "ar", "title": "عطارد"}], "coordinates": [{"lat": 1.0, "lon": 2.0, "globe": "mercury"}], "pageimage": "Mercury.jpg",
            "revisions": [{"timestamp": "2026-12-01T00:00:00Z"}]});
        let (title, found) = article(&recipe, wiki, &page, 7.0).unwrap();
        assert_eq!((title.as_str(), found.url.as_str()), ("Mercury (planet)", "https://en.wikipedia.org/wiki/Mercury_(planet)"));
        assert_eq!(found.text, "Mercury (Arabic: عطارد) is the first planet from the Sun and the smallest in the Solar System.\nIt has no moons, and few know that it is hot.");
        assert_eq!((found.names, found.date, found.place), (vec!["Mercury".to_string(), "عطارد".into()], Some(1_796_083_200_000.0), None));
        let mut unclear = page.clone();
        unclear["pageprops"] = json!({"disambiguation": ""});
        assert!(article(&recipe, wiki, &unclear, 7.0).is_none() && article(&recipe, wiki, &json!({"ns": 0, "title": "X", "missing": true}), 7.0).is_none());
        assert_eq!(title_of("https://en.wikipedia.org/wiki/What%3F_100%25").as_deref(), Some("What? 100%"));
        assert_eq!(address("What? 100%"), "What%3F_100%25");
    }
}

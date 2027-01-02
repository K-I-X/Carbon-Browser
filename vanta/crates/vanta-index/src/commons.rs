//! Pictures and videos from Wikimedia Commons: the picture at the top of each article that is in the index, further pictures of the
//! most read ones, and the videos articles use most. Each with author, licence and size; without those it stays out.
use crate::{
    fetch::encoded,
    list::{Collected, Recipe, Work},
    marks::{entities, sentence},
    wiki::{self, PAUSE, pages},
};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::LazyLock,
    time::{Duration, Instant},
};
use vanta_core::api::{
    Millis,
    search::{Picture, SearchKind},
};
use vanta_search::{index::Document, words};

#[derive(Debug, Clone, Deserialize)]
pub struct Commons {
    /// Collections of articles whose pictures are wanted. They stand above this one in the list.
    #[serde(default)]
    pub of: Vec<String>,
    /// Further pictures of this many of the most read articles.
    #[serde(default)]
    deeper: usize,
    /// Videos instead, this many.
    #[serde(default)]
    videos: usize,
    minutes: u64,
}

const HOST: &str = "commons.wikimedia.org";
/// Files in one question.
const AT_ONCE: usize = 50;
/// 330 is one of the widths Wikimedia keeps ready; any other would have to be made for us.
const ABOUT: &str = "prop=imageinfo&iiprop=url%7Csize%7Cmime%7Cextmetadata%7Ctimestamp&iiurlwidth=330&iiextmetadatalanguage=en\
    &iiextmetadatafilter=LicenseShortName%7CArtist%7CImageDescription%7CObjectName%7CDateTimeOriginal%7CRestrictions";

/// Files and the small versions of them. Nothing else is shown as a picture of Commons'.
const SERVERS: [&str; 2] = ["https://upload.wikimedia.org/", "https://thumb.wikimedia.org/"];

/// Which articles a picture belongs to, and files that were asked for in vain.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Memory {
    /// The rules `nothing` was judged by. With others it's judged anew.
    rules: i64,
    /// File, and the addresses of its articles.
    files: BTreeMap<String, Vec<String>>,
    nothing: HashSet<String>,
    /// Articles whose further pictures are known.
    deeper: HashSet<String>,
}

/// An article as far as its picture needs it.
struct Article {
    title: String,
    names: Vec<String>,
    region: Option<String>,
    standing: f64,
}

pub fn collect(recipe: &Recipe, commons: &Commons, old: Vec<Document>, articles: &[Document], work: &Work) -> Result<Collected, String> {
    let until = work.until.min(Instant::now() + Duration::from_secs(commons.minutes * 60));
    if commons.videos > 0 {
        return videos(recipe, commons.videos, until, work.now);
    }
    let file = work.folder.join(format!("{}.json", recipe.id));
    let mut memory: Memory = std::fs::read(&file).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default();
    let rules = crate::build::vanta_hash(include_str!("commons.rs"));
    if memory.rules != rules {
        (memory.rules, memory.nothing) = (rules, HashSet::new());
    }
    let known: HashMap<&str, Article> = articles
        .iter()
        .map(|a| (a.url.as_str(), Article { title: a.title.clone(), names: a.names.clone(), region: a.region.clone(), standing: a.standing }))
        .collect();
    for list in memory.files.values_mut() {
        list.retain(|url| known.contains_key(url.as_str()));
    }
    memory.files.retain(|_, list| !list.is_empty());
    for article in articles {
        if let Some(name) = article.picture.as_ref().map(|p| p.full.replace('_', " ")) {
            let list = memory.files.entry(name).or_default();
            if !list.contains(&article.url) {
                list.push(article.url.clone());
            }
        }
    }
    let mut trouble = None;
    // The further pictures of the best known articles, a part of them in each run: half of its time.
    let half = Instant::now() + until.saturating_duration_since(Instant::now()) / 2;
    let mut best: Vec<&Document> = articles.iter().collect();
    best.sort_by(|a, b| b.standing.total_cmp(&a.standing));
    best.truncate(commons.deeper);
    // Everything about Kuwait counts as well known here.
    best.extend(articles.iter().filter(|a| a.region.as_deref() == Some("KW")));
    let due: Vec<&&Document> = best.iter().filter(|a| !memory.deeper.contains(&a.url)).collect();
    let mut asked = 0;
    'sides: for host in articles.iter().filter_map(|a| a.url.split('/').nth(2)).collect::<HashSet<_>>() {
        for some in due.iter().filter(|a| a.url.split('/').nth(2) == Some(host)).collect::<Vec<_>>().chunks(20) {
            if Instant::now() >= half {
                break 'sides;
            }
            let titles = some.iter().map(|a| a.title.as_str()).collect::<Vec<_>>().join("|");
            match pages(host, &format!("prop=images&imlimit=500&titles={}", encoded(&titles)), 6) {
                Ok(found) => {
                    for page in found {
                        let Some(article) = some.iter().find(|a| page["title"] == a.title.as_str()) else { continue };
                        for name in page["images"].as_array().into_iter().flatten().filter_map(|i| i["title"].as_str()?.split_once(':')).map(|t| t.1.to_string()).filter(|n| is_photo(n)).take(25) {
                            let list = memory.files.entry(name).or_default();
                            if !list.contains(&article.url) {
                                list.push(article.url.clone());
                            }
                        }
                    }
                    memory.deeper.extend(some.iter().map(|a| a.url.clone()));
                    asked += some.len();
                }
                Err(e) => {
                    trouble = Some(e);
                    break 'sides;
                }
            }
            std::thread::sleep(PAUSE);
        }
    }
    let not_deeper = due.len().saturating_sub(asked);
    // A file in a hundred articles is a flag or a sign, and says nothing about any of them.
    memory.files.retain(|_, list| list.len() < 60);

    let mut have: HashMap<String, Document> = old.into_iter().filter_map(|d| Some((wiki::title_of(&d.url)?.split_once(':')?.1.to_string(), d))).filter(|(name, _)| memory.files.contains_key(name)).collect();
    let standing = |name: &str| memory.files.get(name).into_iter().flatten().filter_map(|u| known.get(u.as_str())).map(|a| a.standing).fold(0.0, f64::max);
    let mut wanted: Vec<&String> = memory.files.keys().filter(|f| !have.contains_key(*f) && !memory.nothing.contains(*f)).collect();
    wanted.sort_by(|a, b| standing(b).total_cmp(&standing(a)).then_with(|| a.cmp(b)));
    let (mut done, mut nothing) = (0, vec![]);
    for some in wanted.chunks(AT_ONCE) {
        if Instant::now() >= until {
            break;
        }
        let titles = some.iter().map(|f| format!("File:{f}")).collect::<Vec<_>>().join("|");
        match pages(HOST, &format!("{ABOUT}&titles={}", encoded(&titles)), 3) {
            Ok(found) => {
                let mut found: HashMap<String, Document> = found.iter().filter_map(|p| read(recipe, p, work.now)).collect();
                for name in some {
                    match found.remove(*name) {
                        Some(picture) => _ = have.insert((*name).clone(), picture),
                        None => nothing.push((*name).clone()),
                    }
                }
                done += some.len();
            }
            Err(e) => {
                trouble = Some(e);
                break;
            }
        }
        std::thread::sleep(PAUSE);
    }
    let left = wanted.len() - done;
    for (name, picture) in &mut have {
        name_after(picture, memory.files.get(name).into_iter().flatten().filter_map(|u| known.get(u.as_str())).collect());
    }
    memory.nothing.extend(nothing);
    std::fs::write(&file, serde_json::to_vec(&memory).map_err(|e| e.to_string())?).map_err(|e| format!("{}: {e}", file.display()))?;
    println!("  {} files of articles, {} without author, licence or size", memory.files.len(), memory.nothing.len());
    let mut documents: Vec<Document> = have.into_values().collect();
    documents.sort_by(|a, b| b.standing.total_cmp(&a.standing).then_with(|| a.url.cmp(&b.url)));
    let left = (left > 0 || not_deeper > 0 || trouble.is_some()).then(|| format!("{left} files and {not_deeper} articles are still to be asked for{}", trouble.map_or_else(String::new, |t| format!(": {t}"))));
    Ok(Collected { documents, mark: String::new(), left })
}

/// A picture is found by what its articles are about, in both languages, besides its own words.
fn name_after(picture: &mut Document, mut articles: Vec<&Article>) {
    articles.sort_by(|a, b| b.standing.total_cmp(&a.standing));
    picture.standing = articles.first().map_or(0.3, |a| a.standing);
    picture.region = articles.iter().find_map(|a| a.region.clone());
    let mut had = HashSet::from([words::key(&picture.title)]);
    picture.names = articles.iter().take(4).flat_map(|a| [&a.title].into_iter().chain(&a.names)).filter(|n| had.insert(words::key(n))).take(8).cloned().collect();
}

/// Photographs and paintings. Drawings (`.svg`) are mostly flags, signs and maps.
fn is_photo(name: &str) -> bool {
    let name = name.to_lowercase();
    let sign = ["flag of", "coat of arms", "logo", "icon", "symbol", "locator", "blank", "signature", "map of", "button", "question book", "edit-clear", "wiki"];
    [".jpg", ".jpeg", ".png", ".webp", ".tif", ".tiff"].iter().any(|e| name.ends_with(e)) && !sign.iter().any(|s| name.contains(s))
}

fn without_tags(html: &str) -> String {
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<(?:style|script)\b.*?</(?:style|script)>|<[^>]*>").expect("a rule of our own"));
    entities(&entities(&TAG.replace_all(html, " "))).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A file's name and what the index keeps of it. `None` when it isn't at Commons, or doesn't say who made it and what one may do.
fn read(recipe: &Recipe, page: &Value, now: Millis) -> Option<(String, Document)> {
    let name = page["title"].as_str()?.split_once(':')?.1.to_string();
    let info = &page["imageinfo"][0];
    let said = |field: &str| without_tags(info["extmetadata"][field]["value"].as_str().unwrap_or_default());
    let (licence, author) = (said("LicenseShortName"), said("Artist"));
    let open = ["cc by", "cc-by", "cc0", "public domain", "pd", "gfdl", "fal", "attribution", "ogl", "no restrictions", "mit", "apache", "bsd", "gpl"];
    if !open.iter().any(|o| licence.to_lowercase().starts_with(o)) || author.is_empty() || author.eq_ignore_ascii_case("unknown") || author.to_lowercase().starts_with("unknown author") {
        return None;
    }
    let (width, height) = (info["width"].as_u64()? as u32, info["height"].as_u64()? as u32);
    // Behind a `?` stands only who asked for the address.
    let address = |field: &str| info[field].as_str().and_then(|u| u.split('?').next()).filter(|u| SERVERS.iter().any(|s| u.starts_with(s)));
    let (small, full) = (address("thumburl")?, address("url")?);
    let video = info["mime"].as_str().unwrap_or_default().starts_with("video/") || info["duration"].as_f64().is_some_and(|d| d > 0.0) && full.ends_with(".webm") | full.ends_with(".ogv");
    if width.max(height) < 300 {
        return None;
    }
    let bare = name.rsplit_once('.').map_or(name.as_str(), |n| n.0).replace('_', " ");
    let about = said("ImageDescription");
    let date = info["timestamp"].as_str().and_then(|t| t.parse::<jiff::Timestamp>().ok()).map(|t| t.as_millisecond() as Millis);
    Some((
        name,
        Document {
            url: info["descriptionurl"].as_str()?.to_string(),
            title: bare,
            text: sentence(&about, recipe.letters).to_string(),
            seen: now,
            date,
            kind: if video { SearchKind::Videos } else { SearchKind::Images },
            collection: recipe.id.clone(),
            licence: licence.clone(),
            site: "Wikimedia Commons".into(),
            standing: recipe.standing,
            adult: Some(false),
            picture: Some(Picture { small: small.to_string(), full: full.to_string(), width, height, author: sentence(&author, 120).to_string(), licence }),
            length: info["duration"].as_f64().filter(|d| video && *d >= 1.0).map(|d| d.round() as u32),
            ..Default::default()
        },
    ))
}

/// The videos that most pages link to, by Commons' own search. It gives no more than ten thousand.
fn videos(recipe: &Recipe, most: usize, until: Instant, now: Millis) -> Result<Collected, String> {
    let mut documents: Vec<Document> = vec![];
    let mut left = None;
    for round in 0..most.min(10_000).div_ceil(AT_ONCE) {
        if Instant::now() >= until {
            left = Some(format!("only the first {} were asked for", round * AT_ONCE));
            break;
        }
        let question = format!("{ABOUT}&generator=search&gsrnamespace=6&gsrsort=incoming_links_desc&gsrsearch=filetype%3Avideo&gsrlimit={AT_ONCE}&gsroffset={}", round * AT_ONCE);
        match pages(HOST, &question, 1) {
            Ok(found) if found.is_empty() => break,
            Ok(mut found) => {
                found.sort_by_key(|p| p["index"].as_u64());
                let place = documents.len();
                documents.extend(found.iter().filter_map(|p| read(recipe, p, now)).map(|(_, d)| d).filter(|d| d.kind == SearchKind::Videos).enumerate().map(|(n, d)| Document {
                    standing: 0.8 - 0.4 * ((place + n) as f64 / most as f64),
                    ..d
                }));
            }
            Err(e) if documents.is_empty() => return Err(e),
            Err(e) => {
                left = Some(e);
                break;
            }
        }
        std::thread::sleep(PAUSE);
    }
    Ok(Collected { documents, mark: String::new(), left })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_picture_needs_author_licence_and_size_and_gets_its_articles_names() {
        let recipe = crate::list::read().unwrap().into_iter().find(|r| r.id == "pictures").unwrap();
        let page = json!({"title": "File:Kuwait Towers.jpg", "imageinfo": [{"width": 3000, "height": 2000, "mime": "image/jpeg", "timestamp": "2026-12-01T00:00:00Z",
            "thumburl": "https://thumb.wikimedia.org/a/330px-K.jpg?utm_source=x", "url": "https://upload.wikimedia.org/a/K.jpg", "descriptionurl": "https://commons.wikimedia.org/wiki/File:Kuwait_Towers.jpg",
            "extmetadata": {"LicenseShortName": {"value": "CC BY-SA 4.0"}, "Artist": {"value": "<a href=\"//x\">Some &amp; One</a>"}, "ImageDescription": {"value": "<p>The towers\nat night</p>"}}}]});
        let (name, mut found) = read(&recipe, &page, 1.0).unwrap();
        let picture = found.picture.clone().unwrap();
        assert_eq!((name.as_str(), picture.author.as_str(), picture.licence.as_str(), picture.width), ("Kuwait Towers.jpg", "Some & One", "CC BY-SA 4.0", 3000));
        assert_eq!(picture.small, "https://thumb.wikimedia.org/a/330px-K.jpg");
        assert_eq!((found.kind, found.title.as_str(), found.text.as_str()), (SearchKind::Images, "Kuwait Towers", "The towers at night"));
        let article = |title: &str, name: &str, standing| Article { title: title.into(), names: vec![name.into()], region: Some("KW".into()), standing };
        name_after(&mut found, vec![&article("Kuwait", "الكويت", 0.7), &article("Kuwait Towers", "أبراج الكويت", 0.5)]);
        assert_eq!((found.names.clone(), found.standing), (vec!["Kuwait".to_string(), "الكويت".into(), "أبراج الكويت".into()], 0.7));
        for (field, value) in [("LicenseShortName", "Fair use"), ("LicenseShortName", ""), ("Artist", ""), ("Artist", "Unknown author")] {
            let mut bad = page.clone();
            bad["imageinfo"][0]["extmetadata"][field]["value"] = json!(value);
            assert!(read(&recipe, &bad, 1.0).is_none(), "{field} {value}");
        }
        let mut elsewhere = page.clone();
        elsewhere["imageinfo"][0]["thumburl"] = json!("https://evil.example/x.jpg");
        assert!(read(&recipe, &elsewhere, 1.0).is_none());
        let mut video = page.clone();
        video["imageinfo"][0]["mime"] = json!("video/webm");
        video["imageinfo"][0]["duration"] = json!(61.4);
        let (_, video) = read(&recipe, &video, 1.0).unwrap();
        assert_eq!((video.kind, video.length), (SearchKind::Videos, Some(61)));
        assert!(is_photo("A.JPG") && !is_photo("Flag of Kuwait.png") && !is_photo("A.svg"));
    }
}

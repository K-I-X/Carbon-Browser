//! Front pages of the sites people visit, from Google's Chrome UX Report: only title, description and language, one page of each
//! site, after its robots.txt, and with a week or more between two visits.
use crate::{
    fetch::{self, Got},
    keep,
    list::{Collected, Recipe, Work},
    marks::{entities, sentence},
};
use regex::{Captures, Regex};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::{LazyLock, Mutex, atomic::AtomicUsize, atomic::Ordering},
};
use vanta_core::{address::page_key, api::Millis};
use vanta_search::{index::Document, words};

#[derive(Debug, Clone, Deserialize)]
pub struct Visited {
    /// Lists of `origin,rank` and how many of the first ones count. `{month}` is the newest month there is.
    lists: Vec<(String, u32)>,
    /// Sites that end like this count wherever they stand.
    always: String,
}

/// Sites asked at the same time. Each one gets a single request at a time.
const AT_ONCE: usize = 24;
/// Days between two visits of a site, and until one that didn't answer is asked again.
const AGAIN: f64 = 35.0;

/// When a site was last asked, and its page's ETag.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Asked {
    at: Millis,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    etag: String,
    /// Why there is no page of it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    why: String,
}

pub fn collect(recipe: &Recipe, visited: &Visited, old: Vec<Document>, work: &Work) -> Result<Collected, String> {
    let mut ranks: HashMap<String, f64> = HashMap::new();
    let mut month = String::new();
    for (n, (list, most)) in visited.lists.iter().enumerate() {
        let (text, which) = newest(list, work)?;
        month = month.max(which);
        for (origin, rank) in origins(&text) {
            let always = origin.ends_with(&visited.always);
            if rank > *most && !always {
                continue;
            }
            // The world's thousand most visited are better known than Kuwait's.
            let standing = standing(rank) - if n == 0 { 0.08 } else { 0.0 };
            let known = ranks.entry(origin).or_insert(standing);
            *known = known.max(standing);
        }
    }
    let memory = work.folder.join("visited.json");
    let mut asked: BTreeMap<String, Asked> = std::fs::read(&memory).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default();
    asked.retain(|origin, _| ranks.contains_key(origin));
    let mut pages: HashMap<String, Document> = old.into_iter().map(|d| (d.url.clone(), d)).collect();
    // A rule about titles holds for pages fetched before it too. Most of them aren't asked again for weeks.
    for page in pages.values_mut() {
        (page.title, page.names) = called(&page.title, &page.site, &page_key(&page.url));
    }

    let mut due: Vec<(&String, f64)> = ranks.iter().map(|(o, s)| (o, *s)).filter(|(o, _)| asked.get(*o).is_none_or(|a| work.now - a.at > AGAIN * 86_400_000.0)).collect();
    // Never asked before, then the longest ago; the best known first.
    due.sort_by(|a, b| {
        let at = |o: &String| asked.get(o).map_or(0.0, |a| a.at);
        at(a.0).total_cmp(&at(b.0)).then(b.1.total_cmp(&a.1)).then(a.0.cmp(b.0))
    });
    let next = AtomicUsize::new(0);
    let found = Mutex::new(vec![]);
    println!("  {} sites on the lists, {} are due", ranks.len(), due.len());
    std::thread::scope(|scope| {
        for _ in 0..AT_ONCE {
            scope.spawn(|| {
                while let Some((origin, _)) = due.get(next.fetch_add(1, Ordering::Relaxed)).filter(|_| !work.is_over()) {
                    let etag = asked.get(*origin).map_or("", |a| a.etag.as_str());
                    let page = ask(origin, etag);
                    found.lock().unwrap_or_else(|e| e.into_inner()).push(((*origin).clone(), page));
                }
            });
        }
    });
    let found = found.into_inner().unwrap_or_else(|e| e.into_inner());
    let left = due.len() - found.len();
    for (origin, page) in found {
        let mut now = Asked { at: work.now, ..Default::default() };
        let url = format!("{origin}/");
        match page {
            Ok(Some((front, etag))) => {
                now.etag = etag;
                pages.insert(url.clone(), front.document(recipe, &url, work.now));
            }
            // Nothing new there.
            Ok(None) => {
                now.etag = asked.get(&origin).map_or_else(String::new, |a| a.etag.clone());
                if let Some(page) = pages.get_mut(&url) {
                    page.seen = work.now;
                }
            }
            Err(why) => {
                // A site that is down today keeps its page once; the next time it goes.
                if why != NO_ANSWER || asked.get(&origin).is_some_and(|a| a.why == NO_ANSWER) {
                    pages.remove(&url);
                }
                now.why = why;
            }
        }
        asked.insert(origin, now);
    }
    std::fs::write(&memory, serde_json::to_vec(&asked).map_err(|e| e.to_string())?).map_err(|e| format!("{}: {e}", memory.display()))?;
    let mut why: BTreeMap<&str, usize> = BTreeMap::new();
    for a in asked.values().filter(|a| !a.why.is_empty()) {
        *why.entry(a.why.as_str()).or_default() += 1;
    }
    println!("  {} sites asked so far, {} have a page; without one: {why:?}", asked.len(), pages.len());

    let mut documents: Vec<Document> = pages.into_values().collect();
    for page in &mut documents {
        page.standing = ranks.get(page.url.trim_end_matches('/')).copied().unwrap_or(0.0);
    }
    documents.retain(|d| d.standing > 0.0);
    documents.sort_by(|a, b| b.standing.total_cmp(&a.standing).then_with(|| a.url.cmp(&b.url)));
    Ok(Collected { documents, mark: month, left: (left > 0).then(|| format!("{left} sites still have to be asked")) })
}

/// The list, and which month it is of.
pub fn newest(list: &str, work: &Work) -> Result<(String, String), String> {
    let today = jiff::Timestamp::from_millisecond(work.now as i64).map_err(|e| e.to_string())?.to_zoned_datetime(jiff::tz::TimeZone::UTC).date();
    let mut trouble = String::new();
    for back in 1..=(if list.contains("{month}") { 4 } else { 1 }) {
        let month = today.first_of_month().saturating_sub(jiff::Span::new().months(back)).strftime("%Y%m").to_string();
        match fetch::content(&list.replace("{month}", &month), fetch::USUAL, &[]) {
            Ok(packed) => {
                let file = work.folder.join("list.csv.gz");
                std::fs::write(&file, packed).map_err(|e| format!("{}: {e}", file.display()))?;
                let text = fetch::run("gzip", &["-dc", &file.to_string_lossy()])?;
                return Ok((String::from_utf8_lossy(&text).into_owned(), month));
            }
            Err(e) => trouble = e,
        }
    }
    Err(trouble)
}

pub fn origins(list: &str) -> impl Iterator<Item = (String, u32)> + '_ {
    list.lines().filter_map(|line| {
        let (origin, rank) = line.split_once(',')?;
        let host = origin.strip_prefix("https://")?;
        (keep::refuse_host(host).is_none() && host.len() < 80).then(|| Some((origin.to_string(), rank.trim().parse().ok()?)))?
    })
}

/// The report only says among how many a site is: the first 1,000, 5,000, 10,000 …
pub fn standing(rank: u32) -> f64 {
    match rank {
        0..=1000 => 0.95,
        1001..=5000 => 0.85,
        5001..=10_000 => 0.78,
        10_001..=100_000 => 0.62,
        _ => 0.5,
    }
}

const NO_ANSWER: &str = "no answer";

/// The front page with its ETag, or `None` when it hasn't changed.
fn ask(origin: &str, etag: &str) -> Result<Option<(Front, String)>, String> {
    let robots = match fetch::get(&format!("{origin}/robots.txt"), fetch::SMALL, &[]) {
        Ok(Got { status: 200..=299, body, .. }) => String::from_utf8_lossy(&body[..body.len().min(500_000)]).into_owned(),
        // There is none, so nothing is forbidden.
        Ok(Got { status: 400..=499, .. }) => String::new(),
        Ok(_) | Err(_) => return Err(NO_ANSWER.into()),
    };
    if !allowed(&robots, "/") {
        return Err("robots.txt says no".into());
    }
    let had = format!("If-None-Match: {etag}");
    let mut more = vec!["--header", "Accept: text/html", "--include"];
    if !etag.is_empty() && !etag.contains(['\r', '\n']) {
        more.extend(["--header", &had]);
    }
    let got = fetch::get(&format!("{origin}/"), fetch::SMALL, &more).map_err(|_| NO_ANSWER.to_string())?;
    match got.status {
        200 => {}
        304 => return Ok(None),
        401 | 403 | 429 | 451 => return Err("it refuses programs".into()),
        _ => return Err(NO_ANSWER.into()),
    }
    // Somewhere else now: that site has its own place in the list, or none.
    let base = |url: &str| page_key(url).split(['/', '?']).next().unwrap_or_default().to_string();
    if base(&got.url) != base(origin) {
        return Err("it leads to another site".into());
    }
    let (head, body) = heads(&got.body);
    if head.to_lowercase().lines().any(|l| l.starts_with("x-robots-tag:") && (l.contains("noindex") || l.contains("none"))) {
        return Err("it asks not to be listed".into());
    }
    let etag = head.lines().filter_map(|l| l.split_once(':')).rfind(|(n, _)| n.eq_ignore_ascii_case("etag")).map_or("", |e| e.1.trim());
    let front = Front::read(&text_of(body, &head));
    if front.hidden {
        return Err("it asks not to be listed".into());
    }
    if front.adult {
        return Err("adult, by its own label".into());
    }
    if front.title.is_empty() && front.about.is_empty() {
        return Err("it has no title without running its code".into());
    }
    Ok(Some((front, etag.chars().take(200).collect())))
}

/// Divides what curl wrote: the last of the heads (there is one for each redirect), and the page.
fn heads(mut body: &[u8]) -> (String, &[u8]) {
    let mut head = String::new();
    while body.starts_with(b"HTTP/") {
        let Some(at) = body.windows(4).position(|w| w == b"\r\n\r\n") else { break };
        head = String::from_utf8_lossy(&body[..at]).into_owned();
        body = &body[at + 4..];
    }
    (head, body)
}

/// Nearly everything is UTF-8. Old Arabic pages are Windows-1256, and in the wrong letters they would be nonsense.
fn text_of(body: &[u8], head: &str) -> String {
    let begin = String::from_utf8_lossy(&body[..body.len().min(2048)]).to_lowercase();
    if begin.contains("windows-1256") || head.to_lowercase().contains("windows-1256") {
        return body.iter().map(|b| if *b < 128 { *b as char } else { WINDOWS_1256[usize::from(*b - 128)] }).collect();
    }
    String::from_utf8_lossy(body).into_owned()
}

#[rustfmt::skip]
const WINDOWS_1256: [char; 128] = [
    '€','پ','‚','ƒ','„','…','†','‡','ˆ','‰','ٹ','‹','Œ','چ','ژ','ڈ','گ','‘','’','“','”','•','–','—','ک','™','ڑ','›','œ','\u{200c}','\u{200d}','ں',
    '\u{a0}','،','¢','£','¤','¥','¦','§','¨','©','ھ','«','¬','\u{ad}','®','¯','°','±','²','³','´','µ','¶','·','¸','¹','؛','»','¼','½','¾','؟',
    'ہ','ء','آ','أ','ؤ','إ','ئ','ا','ب','ة','ت','ث','ج','ح','خ','د','ذ','ر','ز','س','ش','ص','ض','×','ط','ظ','ع','غ','ـ','ف','ق','ك',
    'à','ل','â','م','ن','ه','و','ç','è','é','ê','ë','ى','ي','î','ï','ً','ٌ','ٍ','َ','ô','ُ','ِ','÷','ّ','ù','ْ','û','ü','\u{200e}','\u{200f}','ے',
];

/// Names of programs, and the rules for them: whether it allows, and what.
type Group<'a> = (Vec<String>, Vec<(bool, &'a str)>);

/// Whether robots.txt lets us fetch `path`: the group for us or else the one for everybody, and in it the longest rule that fits.
fn allowed(robots: &str, path: &str) -> bool {
    let mut groups: Vec<Group> = vec![];
    let mut agents_open = false;
    for line in robots.trim_start_matches('\u{feff}').lines() {
        let line = line.split('#').next().unwrap_or_default();
        let Some((name, value)) = line.split_once(':') else { continue };
        let value = value.trim();
        match name.trim().to_lowercase().as_str() {
            "user-agent" => {
                if !agents_open {
                    groups.push((vec![], vec![]));
                }
                agents_open = true;
                if let Some(group) = groups.last_mut() {
                    group.0.push(value.to_lowercase());
                }
            }
            rule @ ("allow" | "disallow") => {
                agents_open = false;
                if let Some(group) = groups.last_mut().filter(|_| !value.is_empty()) {
                    group.1.push((rule == "allow", value));
                }
            }
            _ => {}
        }
    }
    let of = |who: &dyn Fn(&str) -> bool| groups.iter().filter(|g| g.0.iter().any(|a| who(a))).flat_map(|g| g.1.iter()).copied().collect::<Vec<_>>();
    let ours = groups.iter().any(|g| g.0.iter().any(|a| a == "open-index-builder"));
    let rules = if ours { of(&|a| a == "open-index-builder") } else { of(&|a| a == "*") };
    let best = rules.iter().filter(|(_, rule)| fits(rule, path)).max_by_key(|(allow, rule)| (rule.len(), *allow));
    best.is_none_or(|(allow, _)| *allow)
}

/// `*` stands for anything, `$` for the end.
fn fits(rule: &str, path: &str) -> bool {
    let (rule, whole) = rule.strip_suffix('$').map_or((rule, false), |r| (r, true));
    let mut parts = rule.split('*');
    let Some(mut rest) = path.strip_prefix(parts.next().unwrap_or_default()) else { return false };
    let mut last = "";
    for part in parts {
        let Some(at) = rest.find(part) else { return false };
        rest = &rest[at + part.len()..];
        last = part;
    }
    !whole || rest.is_empty() || rule.contains('*') && rest.ends_with(last)
}

/// What a front page says about itself.
#[derive(Debug, Default, PartialEq)]
struct Front {
    title: String,
    about: String,
    site: String,
    language: String,
    hidden: bool,
    adult: bool,
}

impl Front {
    fn read(page: &str) -> Front {
        static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?is)<(html|meta)\b((?:[^>"']|"[^"]*"|'[^']*')*)>|<title[^>]*>(.*?)</title\s*>"#).expect("a rule of our own"));
        static ATTRIBUTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?s)([\w:-]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+))"#).expect("a rule of our own"));
        static COMMENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?is)<!--.*?-->|<(?:script|style|svg)\b.*?</(?:script|style|svg)\s*>").expect("a rule of our own"));
        let page = COMMENT.replace_all(page, "");
        let mut front = Front::default();
        let mut meta: HashMap<String, String> = HashMap::new();
        for found in TAG.captures_iter(&page) {
            if let Some(title) = found.get(3) {
                if front.title.is_empty() {
                    front.title = clean(title.as_str(), 200);
                }
                continue;
            }
            let attributes: HashMap<String, String> = ATTRIBUTE
                .captures_iter(&found[2])
                .map(|a: Captures| (a[1].to_lowercase(), a.get(2).or(a.get(3)).or(a.get(4)).map_or_else(String::new, |v| v.as_str().to_string())))
                .collect();
            if found[1].eq_ignore_ascii_case("html") {
                front.language = attributes.get("lang").or(attributes.get("xml:lang")).cloned().unwrap_or_default();
            } else if let (Some(name), Some(content)) = (attributes.get("name").or(attributes.get("property")), attributes.get("content")) {
                meta.entry(name.to_lowercase()).or_insert_with(|| content.clone());
            }
        }
        let said = |names: &[&str]| names.iter().filter_map(|n| meta.get(*n)).map(|t| clean(t, 1000)).find(|t| !t.is_empty()).unwrap_or_default();
        if front.title.is_empty() {
            front.title = said(&["og:title", "twitter:title"]);
        }
        front.about = said(&["description", "og:description", "twitter:description"]);
        front.site = said(&["og:site_name", "application-name"]);
        front.hidden = ["robots", "open-index-builder"].iter().filter_map(|n| meta.get(*n)).any(|r| r.to_lowercase().split(',').any(|r| matches!(r.trim(), "noindex" | "none")));
        front.adult = said(&["rating"]).to_lowercase().contains("adult") || said(&["rating"]).contains("RTA-5042");
        front
    }

    fn document(&self, recipe: &Recipe, url: &str, now: Millis) -> Document {
        let host = page_key(url);
        let arabic = |t: &str| t.chars().filter(|c| ('\u{600}'..='\u{6ff}').contains(c)).count() * 2 > t.chars().filter(|c| c.is_alphabetic()).count();
        let all = format!("{} {}", self.title, self.about);
        let said = self.language.split(['-', '_']).next().unwrap_or_default().to_lowercase();
        // Many Arabic pages still say `en`, because their template did.
        let language = if all.chars().any(char::is_alphabetic) && arabic(&all) && !matches!(said.as_str(), "fa" | "ur" | "ckb" | "ps") { "ar".into() } else { said };
        let (title, names) = called(&self.title, &self.site, &host);
        Document {
            url: url.into(),
            title,
            text: sentence(&self.about, recipe.letters).to_string(),
            names,
            language: (language.len() == 2 || language.len() == 3).then_some(language).filter(|l| l != "ar" || arabic(&all)),
            region: host.ends_with(".kw").then(|| "KW".into()),
            seen: now,
            collection: recipe.id.clone(),
            site: self.site.clone(),
            official: true,
            ..Default::default()
        }
    }
}

/// What a front page is called, and its other names.
fn called(title: &str, site: &str, host: &str) -> (String, Vec<String>) {
    let title = Some(telling(title)).filter(|t| !t.is_empty()).or((!site.is_empty()).then(|| site.to_string())).unwrap_or_else(|| host.to_string());
    // `gist.github.com` says it belongs to GitHub, but it isn't what `GitHub` means.
    let Some(label) = label(host) else { return (title, vec![]) };
    // `kfh` of `kfh.com`: a site is often called by its address.
    let names = [site, label].into_iter().filter(|n| !n.is_empty() && n.chars().count() < 60);
    let mut had = HashSet::new();
    (title, names.filter(|n| had.insert(words::key(n))).map(str::to_string).collect())
}

/// A title without what says nothing: `Home | Talabat terms` and `GitHub · Change is constant · GitHub`. Empty if nothing is left.
fn telling(title: &str) -> String {
    const NOTHING: [&str; 16] =
        ["", "home", "homepage", "home page", "welcome", "index", "main", "main page", "default", "untitled", "الرئيسية", "الصفحة الرئيسية", "الرئيسيه", "الصفحه الرئيسيه", "صفحة البداية", "اهلا وسهلا"];
    const TROUBLE: [&str; 6] = ["browser is deprecated", "unsupported browser", "browser not supported", "browser is not supported", "enable javascript", "upgrade your browser"];
    let low = title.to_lowercase();
    if TROUBLE.iter().any(|t| low.contains(t)) {
        return String::new();
    }
    static BETWEEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+[|·•–—:-]+\s+|\s*[|]\s*").expect("a rule of our own"));
    let (mut out, mut had, mut from, mut between) = (String::new(), HashSet::new(), 0, "");
    for found in BETWEEN.find_iter(title).map(|m| (m.start(), m.end(), m.as_str())).chain([(title.len(), title.len(), "")]) {
        let part = title[from..found.0].trim();
        let bare = part.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        // Shops like to put every word they want to be found by into their title.
        let fits = out.is_empty() || out.chars().count() + part.chars().count() < 90;
        if !NOTHING.contains(&bare.as_str()) && fits && had.insert(bare) {
            if !out.is_empty() {
                out.push_str(between);
            }
            out.push_str(part);
        }
        (from, between) = (found.1, found.2);
    }
    // A shop's page for Kuwait that calls itself only `Kuwait` isn't Kuwait.
    if ["kuwait", "kw", "الكويت", "uae", "global", "english", "العربية"].contains(&out.to_lowercase().as_str()) { String::new() } else { out }
}

/// The part of a host that is its name: `kfh` of `kfh.com`, `moi` of `moi.gov.kw`.
pub fn label(host: &str) -> Option<&str> {
    static SECOND: LazyLock<HashSet<&str>> = LazyLock::new(|| HashSet::from(["com", "co", "gov", "edu", "org", "net", "ac", "mil", "gob", "or", "ne"]));
    let parts: Vec<&str> = host.split('.').collect();
    let mut n = parts.len().checked_sub(2)?;
    if n > 0 && parts.len() > 2 && SECOND.contains(parts[n]) && parts[n + 1].len() == 2 {
        n -= 1;
    }
    // `maps.google.com` isn't Google, so it has no such name.
    (n == 0 && parts[n].len() > 1).then(|| parts[n])
}

fn clean(text: &str, most: usize) -> String {
    let text = entities(&entities(text));
    let text: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).filter(|c| *c != '\u{fffd}').collect();
    sentence(&text.split_whitespace().collect::<Vec<_>>().join(" "), most).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn robots_txt_is_obeyed() {
        for (robots, yes) in [
            ("", true),
            ("User-agent: *\nDisallow:\n", true),
            ("User-agent: *\nDisallow: /\n", false),
            ("User-agent: *\nDisallow: /\nAllow: /$\n", true),
            ("User-agent: *\nDisallow: /*\n", false),
            ("User-agent: *\nDisallow: /private\n", true),
            ("User-Agent: GPTBot\nUser-agent: *\nDisallow: / # all\n", false),
            ("User-agent: GPTBot\nDisallow: /\n\nUser-agent: *\nDisallow: /x\n", true),
            ("User-agent: *\nDisallow: /\n\nUser-agent: open-index-builder\nAllow: /\n", true),
            ("User-agent: Open-Index-Builder\nDisallow: /\n\nUser-agent: *\nAllow: /\n", false),
        ] {
            assert_eq!(allowed(robots, "/"), yes, "{robots}");
        }
        assert!(fits("/a*b$", "/axxb") && !fits("/a*b$", "/axxbc") && fits("/a*b$", "/abb") && !fits("/b", "/a"));
    }

    #[test]
    fn a_front_page_says_what_it_is() {
        let page = "<!doctype html><HTML lang='en-US'><head><!-- <title>No</title> --><script>var t='<title>no</title>'</script>\
            <meta charset=utf-8><title>\n Kuwait Finance House &amp; Co </title><meta content=\"Banking &quot;made&quot; easy > now\" name=description>\
            <meta property='og:site_name' content='KFH'></head><svg><title>icon</title></svg>";
        let front = Front::read(page);
        assert_eq!(
            front,
            Front { title: "Kuwait Finance House & Co".into(), about: "Banking \"made\" easy > now".into(), site: "KFH".into(), language: "en-US".into(), ..Default::default() }
        );
        let recipe = crate::list::read().unwrap().into_iter().find(|r| r.id == "visited").unwrap();
        let page = front.document(&recipe, "https://www.kfh.com/", 1.0);
        assert_eq!((page.names, page.language.as_deref(), page.region), (vec!["KFH".to_string()], Some("en"), None));
        let arabic = Front { title: "وزارة الداخلية".into(), language: "en".into(), ..Default::default() }.document(&recipe, "https://www.moi.gov.kw/", 1.0);
        assert_eq!((arabic.names, arabic.language.as_deref(), arabic.region.as_deref()), (vec!["moi".to_string()], Some("ar"), Some("KW")));
        let home = Front { title: "Home".into(), ..Default::default() }.document(&recipe, "https://www.kfh.com/", 1.0);
        assert_eq!(home.title, "kfh.com");
        let gist = Front { title: "Discover gists · GitHub".into(), site: "GitHub".into(), ..Default::default() }.document(&recipe, "https://gist.github.com/", 1.0);
        assert!(gist.names.is_empty(), "{:?}", gist.names);
        for (title, telling_) in [
            ("GitHub · Change is constant. · GitHub · GitHub", "GitHub · Change is constant."),
            ("Home | Talabat terms", "Talabat terms"),
            ("وزارة التربية - الرئيسية", "وزارة التربية"),
            ("Your browser is deprecated. Please upgrade.", ""),
            ("Home", ""),
            ("Home | Kuwait", ""),
            ("Deliveroo | Kuwait", "Deliveroo | Kuwait"),
            ("X-cite: Shop online", "X-cite: Shop online"),
        ] {
            assert_eq!((telling(title).as_str(), telling(telling_).as_str()), (telling_, telling_));
        }
        assert!(Front::read("<meta name='robots' content='NOINDEX, follow'>").hidden && !Front::read("<meta name=robots content=index>").hidden);
        assert!(Front::read("<meta name=rating content='RTA-5042-1996-1400-1577-RTA'>").adult);
    }

    /// Really asks: `cargo test -p vanta-index -- --ignored`.
    #[test]
    #[ignore = "needs the network"]
    fn the_newest_list_comes_and_is_unpacked() {
        let folder = std::env::temp_dir().join(format!("vanta-list-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let now = jiff::Timestamp::now().as_millisecond() as f64;
        let work = Work { folder: folder.clone(), now, until: std::time::Instant::now() };
        let (list, month) = newest("https://raw.githubusercontent.com/zakird/crux-top-lists/main/data/country/kw/{month}.csv.gz", &work).unwrap();
        assert!(month.len() == 6 && origins(&list).count() > 20_000, "{month}");
        let since = fetch::renew("https://raw.githubusercontent.com/zakird/crux-top-lists/main/README.md", &folder.join("x"), "", fetch::USUAL).unwrap();
        assert!(since.is_some() && folder.join("x").exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn the_list_leaves_out_doors_and_unsafe_sites_and_old_arabic_is_read() {
        let list = "origin,rank\nhttps://kfh.com,1000\nhttp://plain.example,1000\nhttps://login.a.com,1000\nhttps://10.0.0.1,5000\nhttps://moi.gov.kw,50000\n";
        assert_eq!(origins(list).collect::<Vec<_>>(), [("https://kfh.com".to_string(), 1000), ("https://moi.gov.kw".into(), 50000)]);
        assert_eq!(text_of(b"<meta charset=windows-1256><title>\xc7\xe1\xdf\xe6\xed\xca</title>", ""), "<meta charset=windows-1256><title>الكويت</title>");
        assert_eq!(heads(b"HTTP/1.1 301 x\r\nA: b\r\n\r\nHTTP/2 200\r\nETag: \"q\"\r\n\r\npage"), ("HTTP/2 200\r\nETag: \"q\"".to_string(), &b"page"[..]));
        assert_eq!((label("kfh.com"), label("moi.gov.kw"), label("maps.google.com")), (Some("kfh"), Some("moi"), None));
    }
}

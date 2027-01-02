//! The Wikimedia Foundation's sites. They are told where to reach us (see `net`), nobody else is. Everything in them is text
//! from outside, and every picture has an author and a licence of its own.
//! `maxlag` isn't sent: by their manual a program may leave it out when a person is waiting, and it only says no for the sake of
//! edits. When they ask for a pause (`Retry-After`), they get it.
use super::{CHANGED, Said, about, address, below, clean, each, found, has_site, json, link_on, names, names_site, news::reply, picture, plain, spoken, text, when, word_count};
use crate::{
    source::{Ask, Reply, Request, Source},
    understand::Want,
    words::{self, key},
};
use serde_json::{Value, json};
use vanta_core::{
    api::search::{About as Thing, Answer, Card, Found, Safe, SearchKind, Source as About},
    calc,
};

/// The editions that are asked when somebody wants that language.
const EDITIONS: &[&str] = &["en", "ar", "fr", "de", "es", "it", "pt", "nl", "sv", "pl", "tr", "fa", "ur", "hi", "bn", "id", "ru", "uk", "zh", "ja", "ko", "he"];

fn edition(language: Option<&str>, speaks: &'static str) -> Option<&'static str> {
    language.map_or(Some(speaks), |l| EDITIONS.iter().copied().find(|e| *e == l))
}

/// Something else answers these, or nobody does.
fn is_for_others(ask: &Ask) -> bool {
    [Want::Weather, Want::Time, Want::Money, Want::Translate].iter().any(|w| ask.query.wants(*w)) || calc::answer(&ask.query.text).is_some() || super::money::is_meant(ask)
}

/// An extra that the rest can do without.
fn extra(url: String) -> Request {
    Request { spare: true, ..Request::get(url) }
}

pub struct Wikipedia;

impl Wikipedia {
    /// The first page, when it is exactly what was asked about.
    fn exact<'a>(ask: &Ask, pages: &'a Value) -> Option<&'a Value> {
        let first = pages["pages"].get(0)?;
        let mut said = Said::of(ask);
        said.take_all("what is|what are|who is|who was|definition|meaning|wikipedia|ما هو|ما هي|ماهو|ماهي|من هو|من هي|شنو|معني|تعريف|ويكيبيديا");
        let thing = key(&said.thing());
        let same = |name: &str| !thing.is_empty() && first[name].as_str().is_some_and(|t| key(t) == thing);
        (same("title") || same("matched_title")).then_some(first)
    }
}

impl Source for Wikipedia {
    fn about(&self) -> About {
        About {
            sees: "Wikipedia gets your words and this computer's internet address.".into(),
            filters: names(&["language"]),
            ..about("wikipedia", "Wikipedia", &[SearchKind::Web], "Wikipedia, CC BY-SA 4.0", "https://creativecommons.org/licenses/by-sa/4.0/")
        }
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let Some(edition) = edition(ask.query.language.as_deref(), ask.query.speaks) else { return vec![] };
        let host = format!("{edition}.wikipedia.org");
        match had {
            [] => {
                let words = spoken(ask);
                // A whole sentence finds nothing in an encyclopedia.
                if words.is_empty() || word_count(ask) > 12 || ask.search.page > 1 || is_for_others(ask) || !has_site(ask, &[&host]) {
                    return vec![];
                }
                let most = if names_site(ask, &[&host]) { "20" } else { "5" };
                vec![Request::get(address(&format!("https://{host}/w/rest.php/v1/search/page"), &[("q", &words), ("limit", most)]))]
            }
            [pages] => {
                let Ok(pages) = json(pages) else { return vec![] };
                let title = Self::exact(ask, &pages).and_then(|p| p["key"].as_str());
                title.map(|t| extra(below(&format!("https://{host}/api/rest_v1/page/summary"), t))).into_iter().collect()
            }
            [_, summary] => {
                let file = json(summary).ok().and_then(|s| file_of(s["originalimage"]["source"].as_str().or(s["thumbnail"]["source"].as_str())?));
                file.map(|f| extra(files(&[("titles", &format!("File:{f}"))]))).into_iter().collect()
            }
            _ => vec![],
        }
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let edition = edition(ask.query.language.as_deref(), ask.query.speaks).unwrap_or("en");
        let base = format!("https://{edition}.wikipedia.org/wiki");
        let pages = json(had.first().ok_or(CHANGED)?)?;
        let items = each(&pages["pages"], |page| {
            let (short, excerpt) = (text(&page["description"], 120), text(&page["excerpt"], 300));
            let says = if short.is_empty() { excerpt } else { format!("{short}. {excerpt}") };
            let mut item = found(below(&base, page["key"].as_str()?), text(&page["title"], 200), says)?;
            item.language = Some(edition.into());
            Some(item)
        })?;
        let about = had.get(1).and_then(|s| json(s).ok()).filter(|s| s["type"] == "standard").and_then(|summary| {
            let first = Self::exact(ask, &pages)?;
            let words = text(&summary["extract"], 600);
            let picture = had.get(2).and_then(|f| json(f).ok()).and_then(|f| pictures(&f, Safe::Moderate).ok()?.into_iter().next()?.picture);
            (!words.is_empty()).then(|| Thing {
                title: text(&summary["title"], 200),
                short: text(&summary["description"], 120),
                text: words,
                picture,
                url: below(&base, first["key"].as_str().unwrap_or_default()),
                ..Default::default()
            })
        });
        Ok(Reply { items, about, ..Default::default() })
    }

    fn suggest(&self, text: &str, language: Option<&str>) -> Option<Request> {
        let speaks = if text.chars().any(|c| words::is_arabic(c.encode_utf8(&mut [0; 4]))) { "ar" } else { "en" };
        let (edition, text) = (edition(language, speaks).unwrap_or(speaks), clean(text, 100));
        (text.chars().count() > 1).then(|| Request::get(address(&format!("https://{edition}.wikipedia.org/w/rest.php/v1/search/title"), &[("q", &text), ("limit", "6")])))
    }

    fn suggestions(&self, answer: &[u8]) -> Vec<String> {
        json(answer).and_then(|a| each(&a["pages"], |p| Some(text(&p["title"], 100)).filter(|t| !t.is_empty()))).unwrap_or_default()
    }
}

/// The name of a file on Commons by the address of its picture. Other files there aren't free: they are quoted.
fn file_of(url: &str) -> Option<String> {
    // Behind the `?` stands who asked for the address. Small ones have a server of their own.
    let path = url.split('?').next()?.strip_prefix("https://")?.split_once("/wikipedia/commons/").filter(|p| ["upload.wikimedia.org", "thumb.wikimedia.org"].contains(&p.0))?.1;
    let parts: Vec<&str> = path.split('/').collect();
    let name = match parts[..] {
        ["thumb", _, _, name, _] | [_, _, name] => name,
        _ => return None,
    };
    // The address has it as an address needs it.
    let name = name.replace('+', "%2B").replace('&', "%26");
    let (name, _) = url::form_urlencoded::parse(name.as_bytes()).next()?;
    Some(name.into_owned()).filter(|n| n.len() <= 300 && !n.contains('|'))
}

/// Asks Commons about files. 330 is one of the widths that its servers keep ready.
fn files(which: &[(&str, &str)]) -> String {
    let mut asked = vec![("action", "query"), ("format", "json"), ("prop", "imageinfo"), ("iiprop", "url|size|mime|extmetadata"), ("iiurlwidth", "330")];
    asked.extend(which);
    address("https://commons.wikimedia.org/w/api.php", &asked)
}

/// Commons doesn't say which pictures are for adults, so their names and labels have to.
const ADULT: &[&str] = &[
    "nude", "nudes", "nudity", "naked", "topless", "bottomless", "erotic", "erotica", "porn", "pornography", "pornographic", "sex", "sexual", "intercourse", "masturbation", "masturbating", "penis", "penises", "vulva",
    "vagina", "genitalia", "genitals", "ejaculation", "orgasm", "fellatio", "cunnilingus", "anal", "nipples", "breasts", "buttocks", "fetish", "bdsm", "bondage", "striptease", "stripper", "hentai", "عاري", "عاريه", "جنس",
    "جنسي", "اباحي",
];

fn is_adult(texts: &[&str]) -> bool {
    // File names hold their words together: `Nude_sample-2.jpg`.
    let apart = |t: &str| t.replace(|c: char| !c.is_alphabetic(), " ");
    texts.iter().any(|t| words::split(&apart(t)).iter().any(|w| ADULT.contains(&w.exact.as_str())))
}

/// Every free picture or video in an answer of Commons, in its order.
fn pictures(answer: &Value, safe: Safe) -> Result<Vec<Found>, String> {
    if answer["error"].is_object() {
        return Err("It is too busy right now.".into());
    }
    // Nothing found is an answer without `query`.
    let Some(pages) = answer.get("query").map(|q| &q["pages"]) else {
        return if answer.is_object() { Ok(vec![]) } else { Err(CHANGED.into()) };
    };
    let mut pages: Vec<&Value> = pages.as_object().ok_or(CHANGED)?.values().collect();
    pages.sort_by_key(|p| p["index"].as_i64().unwrap_or(0));
    let (mut out, mut known) = (vec![], false);
    for page in pages.into_iter().take(super::MOST) {
        let (info, title) = (&page["imageinfo"][0], text(&page["title"], 300));
        let (meta, url) = (&info["extmetadata"], info["descriptionurl"].as_str().unwrap_or_default());
        let Some(url) = link_on(url, "commons.wikimedia.org") else { continue };
        known = true;
        let (licence, says) = (text(&meta["LicenseShortName"]["value"], 60), text(&meta["ImageDescription"]["value"], 300));
        if licence.is_empty() || safe != Safe::Off && is_adult(&[&title, &says, &text(&meta["Categories"]["value"], 2000)]) {
            continue;
        }
        let (small, full) = (info["thumburl"].as_str().unwrap_or_default(), info["url"].as_str().unwrap_or_default());
        let picture = picture(small, full, (info["width"].as_u64(), info["height"].as_u64()), text(&meta["Artist"]["value"], 100), licence);
        let name = title.split_once(':').map_or(title.as_str(), |t| t.1);
        let name = name.rsplit_once('.').map_or(name, |n| n.0).replace('_', " ");
        let (Some(picture), Some(item)) = (picture, found(url, name, says)) else { continue };
        let length = info["duration"].as_f64().filter(|s| (0.0..1e7).contains(s)).map(|s| s.round() as u32);
        let date = meta["DateTimeOriginal"]["value"].as_str().and_then(|d| when(&clean(d, 40).replace(' ', "T")));
        out.push(Found { picture: Some(picture), length, date, ..item });
    }
    if known { Ok(out) } else { Err(CHANGED.into()) }
}

/// Free pictures and videos.
pub struct Commons;

impl Commons {
    fn wants(ask: &Ask) -> Option<SearchKind> {
        match ask.search.kind {
            SearchKind::Web if ask.query.wants(Want::Pictures) => Some(SearchKind::Images),
            SearchKind::Web if ask.query.wants(Want::Videos) => Some(SearchKind::Videos),
            SearchKind::Images | SearchKind::Videos => Some(ask.search.kind),
            _ => None,
        }
    }

    fn page_size(ask: &Ask) -> u32 {
        if ask.search.kind == SearchKind::Images { 40 } else { 20 }
    }
}

impl Source for Commons {
    fn about(&self) -> About {
        About {
            sees: "Wikimedia Commons gets your words and this computer's internet address. Its pictures are loaded from there too.".into(),
            filters: names(&["size", "shape", "licence", "length"]),
            ..about("commons", "Wikimedia Commons", &[SearchKind::Images, SearchKind::Videos, SearchKind::Web], "Wikimedia Commons, licence and author with each picture", "https://commons.wikimedia.org/wiki/Commons:Licensing")
        }
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let Some(kind) = Self::wants(ask).filter(|_| had.is_empty() && has_site(ask, &["commons.wikimedia.org"])) else { return vec![] };
        let page = ask.search.page.max(1) - 1;
        let mut said = Said::of(ask);
        said.take_all("images of|pictures of|photos of|pics of|images|pictures|photos|image|picture|photo|video of|videos of|video|videos|صور|صوره|فيديو|فيديوهات|مقطع");
        let words = said.thing();
        if words.is_empty() || page > 10 || page > 0 && ask.search.kind == SearchKind::Web {
            return vec![];
        }
        let type_ = if kind == SearchKind::Videos { "filetype:video" } else { "filetype:bitmap|drawing" };
        let (size, from) = (Self::page_size(ask), (page * Self::page_size(ask)).to_string());
        vec![Request::get(files(&[("generator", "search"), ("gsrnamespace", "6"), ("gsrsearch", &format!("{type_} {words}")), ("gsrlimit", &size.to_string()), ("gsroffset", &from)]))]
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let answer = json(had.first().ok_or(CHANGED)?)?;
        let items = pictures(&answer, ask.search.safe)?;
        let more = answer["continue"].is_object() && ask.search.kind != SearchKind::Web;
        Ok(Reply { more, ..reply(ask, Self::wants(ask).unwrap_or_default(), items) })
    }
}

/// What a word means.
pub struct Wiktionary;

impl Wiktionary {
    fn word(ask: &Ask) -> Option<String> {
        if ask.search.kind != SearchKind::Web || ask.search.page > 1 || !has_site(ask, &["en.wiktionary.org"]) {
            return None;
        }
        let mut said = Said::of(ask);
        // `what is` alone asks for the thing, not for the word.
        said.take("define|meaning|meaning of|definition|definition of|dictionary|معني|معني كلمه|تعريف|ما معني|شنو معني")?;
        said.take_all("what is the|what is|what does|mean|word|the word|كلمه|ما هو|ما هي|في القاموس");
        let word = said.thing();
        (!word.is_empty() && word.split(' ').count() <= 3 && word.len() <= 80).then(|| word.to_lowercase())
    }
}

impl Source for Wiktionary {
    fn about(&self) -> About {
        About {
            sees: "Wiktionary gets the word and this computer's internet address.".into(),
            ..about("wiktionary", "Wiktionary", &[SearchKind::Web], "Wiktionary, CC BY-SA 4.0", "https://creativecommons.org/licenses/by-sa/4.0/")
        }
    }

    fn cards(&self, ask: &Ask) -> Vec<&'static str> {
        Self::word(ask).map(|_| "definition").into_iter().collect()
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        // A word it doesn't know is an error to it and an empty answer here.
        let word = Self::word(ask).filter(|_| had.is_empty());
        word.map(|w| extra(below("https://en.wiktionary.org/api/rest_v1/page/definition", &w))).into_iter().collect()
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let (Some(word), Some(answer)) = (Self::word(ask), had.first().filter(|h| !h.is_empty())) else { return Ok(Reply::default()) };
        let answer = json(answer)?;
        let all = answer.as_object().ok_or(CHANGED)?;
        let language = if ask.query.speaks == "ar" { "ar" } else { "en" };
        let Some(parts) = all.get(language).or_else(|| all.values().next()) else { return Ok(Reply::default()) };
        let senses: Vec<Value> = each(parts, |part| {
            let name = text(&part["partOfSpeech"], 30).to_lowercase();
            let senses = part["definitions"].as_array()?.iter().filter_map(|sense| {
                let says = text(&sense["definition"], 400);
                let example = text(&sense["parsedExamples"][0]["example"], 200);
                (!says.is_empty()).then(|| json!({"part": name, "text": says, "example": example}))
            });
            Some(senses.take(3).collect::<Vec<_>>())
        })?
        .concat();
        if senses.is_empty() {
            return Ok(Reply::default());
        }
        let url = below("https://en.wiktionary.org/wiki", &word);
        let data = json!({"word": word, "senses": senses.into_iter().take(6).collect::<Vec<_>>()});
        Ok(Reply { cards: vec![Card { kind: "definition".into(), title: word, data, url, at: Some(ask.now), ..Default::default() }], ..Default::default() })
    }
}

/// What can be known about a thing: the property, its name in both languages, and the words that ask for it alone.
const FACTS: &[(&str, &str, &str, &str)] = &[
    ("P36", "Capital", "العاصمة", "capital|capital city|عاصمه"),
    ("P1082", "Population", "عدد السكان", "population|عدد سكان|عدد السكان|how many people live in"),
    ("P2046", "Area", "المساحة", "area|land area|how big|مساحه"),
    ("P37", "Official language", "اللغة الرسمية", "official language|language spoken in|اللغه الرسميه|لغه"),
    ("P38", "Currency", "العملة", "currency|عمله"),
    ("P35", "Head of state", "رئيس الدولة", "president|king|queen|emir|amir|sultan|head of state|رييس|ملك|امير|سلطان"),
    ("P6", "Head of government", "رئيس الحكومة", "prime minister|head of government|mayor|رييس وزراء|رييس الوزراء"),
    ("P571", "Founded", "التأسيس", "founded|when was founded|established|independence|تاسست|تاسيس"),
    ("P112", "Founder", "المؤسس", "founder|founders|who founded|موسس"),
    ("P169", "Chief executive", "الرئيس التنفيذي", "ceo|chief executive|الرييس التنفيذي"),
    ("P159", "Headquarters", "المقر", "headquarters|headquartered|مقر"),
    ("P569", "Born", "الميلاد", "born|birthday|date of birth|how old|ولد|تاريخ ميلاد|عمر"),
    ("P570", "Died", "الوفاة", "died|die|date of death|توفي|مات"),
    ("P106", "Occupation", "المهنة", ""),
    ("P27", "Citizenship", "الجنسية", "nationality|جنسيه"),
    ("P2048", "Height", "الارتفاع", "how tall|height|ارتفاع|طول"),
    ("P2044", "Elevation", "الارتفاع عن البحر", "how high|elevation"),
    ("P50", "Author", "المؤلف", "author|who wrote|مولف"),
    ("P57", "Director", "المخرج", "director|who directed|مخرج"),
    ("P577", "Published", "النشر", "release date|released|published"),
    ("P178", "Developer", "المطوّر", "developer|who developed|مطور"),
];
/// Times, which are read with how exact they are, and sizes, which are read in metres.
const TIMES: &[&str] = &["P571", "P569", "P570", "P577"];
const SIZES: &[&str] = &["P2046", "P2048", "P2044"];

/// Facts about things, one by one.
pub struct Wikidata;

/// What is asked about, and the one fact that is wanted, if it is one.
fn asked(ask: &Ask) -> Option<(String, Option<usize>)> {
    if ask.search.kind != SearchKind::Web || ask.search.page > 1 || word_count(ask) > 10 || is_for_others_than_facts(ask) || !has_site(ask, &["www.wikidata.org"]) {
        return None;
    }
    let mut said = Said::of(ask);
    said.take_all("what is the|what is|who is the|who is|who was|when was|when did|when is|where is|what are|كم|ما هو|ما هي|ماهي|ماهو|من هو|من هي|متي|شنو|wikidata");
    // `prime minister` before `minister`, whichever line it is in.
    let mut cues: Vec<(usize, &str)> = FACTS.iter().enumerate().flat_map(|(n, f)| f.3.split('|').filter(|c| !c.is_empty()).map(move |c| (n, c))).collect();
    cues.sort_by_key(|c| std::cmp::Reverse(c.1.split(' ').count()));
    let fact = cues.into_iter().find(|(_, cue)| said.take(cue).is_some()).map(|f| f.0);
    let thing = said.thing();
    // A thing alone has a short name, and who wants something else with it doesn't want a list of facts.
    let others = [Want::HowTo, Want::Error, Want::Buy, Want::Talk, Want::News, Want::Pictures, Want::Videos, Want::Download, Want::Site, Want::Near];
    let alone = word_count(ask) <= 5 && !others.iter().any(|w| ask.query.wants(*w));
    (!thing.is_empty() && thing.len() <= 120 && (fact.is_some() || alone)).then_some((thing, fact))
}

/// `currency of Kuwait` is about money and is still a fact.
fn is_for_others_than_facts(ask: &Ask) -> bool {
    [Want::Weather, Want::Time, Want::Translate].iter().any(|w| ask.query.wants(*w)) || calc::answer(&ask.query.text).is_some() || super::money::is_meant(ask)
}

/// The first hit, when its name is what was asked about.
fn entity(thing: &str, answer: &Value) -> Option<(String, String, String)> {
    let first = answer["search"].get(0)?;
    let id = first["id"].as_str().filter(|i| i.len() <= 12 && i.strip_prefix('Q').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())))?;
    let said = [&first["match"]["text"], &first["label"]].into_iter().filter_map(Value::as_str).any(|t| key(t) == key(thing));
    said.then(|| (id.to_string(), text(&first["label"], 150), text(&first["description"], 150)))
}

fn question(id: &str, language: &str, which: &[&str]) -> String {
    let pairs = |all: &[&str], from: &str| all.iter().filter(|p| which.contains(p)).map(|p| format!("(p:{p} {from}:{p})")).collect::<Vec<_>>().join(" ");
    let plain: Vec<&str> = FACTS.iter().map(|f| f.0).filter(|p| !TIMES.contains(p) && !SIZES.contains(p)).collect();
    // Only what is valid now: the best rank, and no end of its time.
    format!(
        "SELECT ?p ?v ?vLabel ?e ?at WHERE {{ \
         {{ VALUES (?p ?s) {{ {} }} wd:{id} ?p ?st. ?st ?s ?v }} \
         UNION {{ VALUES (?p ?s) {{ {} }} wd:{id} ?p ?st. ?st ?s ?n. ?n wikibase:timeValue ?v; wikibase:timePrecision ?e }} \
         UNION {{ VALUES (?p ?s) {{ {} }} wd:{id} ?p ?st. ?st ?s ?n. ?n wikibase:quantityAmount ?v }} \
         ?st a wikibase:BestRank. FILTER NOT EXISTS {{ ?st pq:P582 ?end }} OPTIONAL {{ ?st pq:P585 ?at }} \
         SERVICE wikibase:label {{ bd:serviceParam wikibase:language \"{language},en\" }} }} LIMIT 80",
        pairs(&plain, "ps"),
        pairs(TIMES, "psv"),
        pairs(SIZES, "psn"),
    )
}

/// `4,800,000`
fn grouped(n: f64) -> String {
    let digits = format!("{n:.0}");
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// One value in words.
fn value(property: &str, row: &Value, arabic: bool) -> Option<String> {
    let raw = row["v"]["value"].as_str()?;
    if TIMES.contains(&property) {
        // 9 is a year, 10 a month, 11 a day. Anything less exact is no date.
        let day = raw.trim_start_matches('+').get(..10)?;
        return match row["e"]["value"].as_str()?.parse().ok()? {
            9 => day.get(..4).map(str::to_string),
            10 => day.get(..7).map(str::to_string),
            11.. => Some(day.to_string()),
            _ => None,
        };
    }
    if property == "P1082" || SIZES.contains(&property) {
        let n: f64 = raw.parse().ok().filter(|n: &f64| n.is_finite() && *n > 0.0)?;
        let (n, unit) = match property {
            "P1082" => (n, ""),
            "P2046" if n >= 1e6 => (n / 1e6, if arabic { " كم²" } else { " km²" }),
            "P2046" => (n, if arabic { " م²" } else { " m²" }),
            _ => (n, if arabic { " م" } else { " m" }),
        };
        let digits = if n < 100.0 { format!("{}", (n * 100.0).round() / 100.0) } else { grouped(n) };
        return Some(digits + unit);
    }
    // Without a name in either language it is only a number.
    Some(text(&row["vLabel"]["value"], 120)).filter(|t| !t.is_empty() && !(t.starts_with('Q') && t[1..].bytes().all(|b| b.is_ascii_digit())))
}

impl Source for Wikidata {
    fn about(&self) -> About {
        About {
            sees: "Wikidata gets the name of what you ask about and this computer's internet address.".into(),
            ..about("wikidata", "Wikidata", &[SearchKind::Web], "Wikidata, CC0", "https://www.wikidata.org/wiki/Wikidata:Licensing")
        }
    }

    fn ask(&self, ask: &Ask, had: &[Vec<u8>]) -> Vec<Request> {
        let Some((thing, fact)) = asked(ask) else { return vec![] };
        let language = ask.query.speaks;
        match had {
            [] => vec![Request::get(address(
                "https://www.wikidata.org/w/api.php",
                &[("action", "wbsearchentities"), ("search", &thing), ("language", language), ("uselang", language), ("limit", "3"), ("format", "json")],
            ))],
            [answer] => {
                let id = json(answer).ok().and_then(|a| entity(&thing, &a)).map(|e| e.0);
                let all: Vec<&str> = fact.map_or_else(|| FACTS.iter().map(|f| f.0).collect(), |n| vec![FACTS[n].0]);
                id.map(|id| extra(address("https://query.wikidata.org/sparql", &[("format", "json"), ("query", &question(&id, language, &all))]))).into_iter().collect()
            }
            _ => vec![],
        }
    }

    fn read(&self, ask: &Ask, had: &[Vec<u8>]) -> Result<Reply, String> {
        let answer = json(had.first().ok_or(CHANGED)?)?;
        if answer["error"].is_object() {
            return Err("It is too busy right now.".into());
        }
        if !answer["search"].is_array() {
            return Err(CHANGED.into());
        }
        let Some((thing, fact)) = asked(ask) else { return Ok(Reply::default()) };
        let (Some((id, name, short)), Some(rows)) = (entity(&thing, &answer), had.get(1).filter(|h| !h.is_empty())) else { return Ok(Reply::default()) };
        let rows = json(rows)?;
        let rows = rows["results"]["bindings"].as_array().ok_or(CHANGED)?;
        let arabic = ask.query.speaks == "ar";
        let mut facts: Vec<(String, String)> = vec![];
        for (property, english, in_arabic, _) in FACTS {
            let mut values: Vec<String> = vec![];
            for row in rows.iter().filter(|r| r["p"]["value"].as_str().is_some_and(|p| p.rsplit('/').next() == Some(property))) {
                let Some(mut value) = value(property, row, arabic) else { continue };
                // How many people lived there is true for a year.
                if let Some(year) = row["at"]["value"].as_str().and_then(|a| a.get(..4)).filter(|_| *property == "P1082") {
                    value += &format!(" ({year})");
                }
                if values.len() < 3 && !values.contains(&value) {
                    values.push(value);
                }
            }
            if *property == "P1082" {
                // The newest one, when it keeps several.
                values.sort_by(|a, b| b.rsplit('(').next().cmp(&a.rsplit('(').next()));
                values.truncate(1);
            }
            if !values.is_empty() {
                facts.push((if arabic { in_arabic } else { english }.to_string(), values.join(if arabic { "، " } else { ", " })));
            }
        }
        let url = format!("https://www.wikidata.org/wiki/{id}");
        if fact.is_some() {
            let answers = facts.into_iter().take(1).map(|(what, value)| Answer { kind: "fact".into(), asked: format!("{name}: {what}"), text: plain(value), url: url.clone(), title: name.clone(), ..Default::default() });
            return Ok(Reply { answers: answers.collect(), ..Default::default() });
        }
        // One or two facts are no list.
        let title = if short.is_empty() { name } else { format!("{name}, {short}") };
        let cards = (facts.len() > 2).then(|| Card { kind: "facts".into(), title, data: json!({"facts": facts}), url, at: Some(ask.now), ..Default::default() });
        Ok(Reply { cards: cards.into_iter().collect(), ..Default::default() })
    }
}

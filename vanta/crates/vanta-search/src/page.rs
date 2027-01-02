//! What whoever serves the results page needs, the program and `vanta-index serve --page` alike: the address as a `Search`, the
//! first results put into the page, and the page's headers. The address is read as in `ui/src/search/address.ts`.
use crate::{index::cut, run::You, shortcuts::{self, Shortcut}, time};
use serde::de::DeserializeOwned;
use std::{collections::HashMap, fs::File, io::Read, path::Path};
use vanta_core::{
    address::encode,
    api::{
        Millis,
        search::{Safe, Search, SearchBoot, SearchKind, Source},
    },
};

const DAY: Millis = 86_400_000.0;
/// VANTA's own map has this name, beside the index and beside the page.
pub const MAP: &str = "vanta-map.pmtiles";

/// The map as one of the sources, when it is there. The page draws it only then.
pub fn map(index: &Path, you: &You) -> Option<Source> {
    let mut begins = [0; 8];
    File::open(index.with_file_name(MAP)).ok()?.read_exact(&mut begins).ok()?;
    let says = |english: &str, arabic: &str| if you.arabic { arabic } else { english }.to_string();
    // The third version of its format, the one the page reads.
    (begins == *b"PMTiles\x03").then(|| Source {
        id: "vanta-map".into(),
        name: says("VANTA's map", "خريطة VANTA"),
        kinds: vec![SearchKind::Maps],
        own: true,
        on: !you.off.iter().any(|o| o == "vanta-map"),
        sees: says("Nobody does. The map is a file on this computer.", "لا أحد. الخريطة ملف على هذا الحاسوب."),
        credit: "© OpenStreetMap contributors".into(),
        link: "https://www.openstreetmap.org/copyright".into(),
        needs: None,
        holds: Some(says("Kuwait in detail, the rest of the world in outline.", "الكويت بالتفصيل، وبقية العالم بخطوط عامة.")),
        filters: vec![],
    })
}

/// What the person's settings say; an address that says nothing means these.
#[derive(Debug, Clone, Default)]
pub struct Usual {
    pub language: Option<String>,
    pub region: Option<String>,
    pub near: Option<String>,
    pub safe: Safe,
}

/// The names a kind can be filtered by, with the values there are. None: any short word.
fn filters(kind: SearchKind) -> &'static [(&'static str, &'static [&'static str])] {
    match kind {
        SearchKind::Web => &[],
        SearchKind::Images => &[
            ("size", &["small", "medium", "large"]),
            ("shape", &["square", "wide", "tall"]),
            ("colour", &["colour", "grey", "red", "orange", "yellow", "green", "blue", "purple", "brown", "black", "white"]),
            ("type", &["photo", "drawing", "animated", "transparent"]),
            ("licence", &["public", "share", "shareCommercially", "modify", "modifyCommercially"]),
        ],
        SearchKind::Videos => &[("length", &["short", "medium", "long"]), ("order", &["date"])],
        SearchKind::News => &[("outlet", &[]), ("order", &["date"])],
        SearchKind::Maps => &[("open", &["now"])],
        SearchKind::Shopping => &[("price", &[]), ("shop", &[]), ("stock", &["yes"])],
        SearchKind::Discussions => &[("order", &["date"])],
    }
}

/// The part after the `?` as a search. An address can come from anywhere, so what makes no sense is as if it weren't there.
pub fn read(query: &str, usual: &Usual, now: Millis) -> Search {
    let mut has: HashMap<String, String> = HashMap::new();
    for (name, value) in url::form_urlencoded::parse(query.as_bytes()).take(100) {
        has.entry(name.into_owned()).or_insert(value.into_owned());
    }
    let get = |name: &str| has.get(name).map(String::as_str);
    let short = |name: &str| get(name).filter(|v| !v.is_empty() && v.chars().count() <= 80 && !v.contains(char::is_control)).map(String::from);
    let or = |name: &str, good: fn(&str) -> bool, other: &Option<String>| match get(name) {
        Some(value) => Some(value).filter(|v| good(v)).map(String::from),
        None => other.clone(),
    };
    let kind: SearchKind = named(get("kind")).unwrap_or_default();
    let midnight = |name: &str| get(name).filter(|v| v.len() == 10 && v.as_bytes()[4] == b'-').and_then(time::date);
    let ago = get("from").and_then(|f| f.strip_suffix('d')).filter(|n| ["1", "7", "31", "365"].contains(n)).and_then(|n| n.parse::<Millis>().ok());
    let page = get("page").map(|p| p.split(|c: char| !c.is_ascii_digit()).next().unwrap_or_default());
    Search {
        text: cut(get("q").unwrap_or_default(), crate::understand::LONGEST).to_string(),
        as_typed: get("typed") == Some("1"),
        plain: get("rules") == Some("0"),
        page: page.and_then(|p| p.parse().ok()).unwrap_or(1).clamp(1, 100),
        language: or("lang", is_language, &usual.language),
        region: or("region", |v| v.len() == 2 && v.bytes().all(|b| b.is_ascii_uppercase()), &usual.region),
        safe: named(get("safe")).unwrap_or(usual.safe),
        near: if has.contains_key("near") { short("near") } else { usual.near.clone() },
        from: ago.map(|days| now - days * DAY).or_else(|| midnight("from")),
        // The last day counts too.
        to: midnight("to").map(|day| day + DAY - 1.0),
        lens: short("lens"),
        filters: filters(kind)
            .iter()
            .filter_map(|(name, values)| Some((name.to_string(), short(name).filter(|v| values.is_empty() || values.contains(&v.as_str()))?)))
            .collect(),
        kind,
    }
}

/// Where a `!` shortcut leads: another site's own search, or one of VANTA's own views as an address relative to the page.
pub fn leads(text: &str, own: &[Shortcut], arabic: bool) -> Option<String> {
    if let Some((shortcut, words)) = shortcuts::take(text, own, arabic) {
        return Some(shortcut.go(&words));
    }
    let (kind, words) = shortcuts::view(text)?;
    Some(format!("?q={}&kind={}", encode(&words), serde_json::to_value(kind).ok()?.as_str()?))
}

/// Whether the page is in Arabic when the person left that open: most letters are, not counting `site:` and its like. As `isArabic` in
/// `ui/src/search/words.ts`.
pub fn is_arabic(text: &str) -> bool {
    let operator = |w: &&str| w.split_once(':').is_some_and(|(name, _)| !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphabetic()));
    let letters = || text.split_whitespace().filter(|w| !operator(w)).flat_map(str::chars).filter(|c| c.is_alphabetic());
    let arabic = letters().filter(|c| matches!(c, '\u{600}'..='\u{77f}' | '\u{8a0}'..='\u{8ff}' | '\u{fb50}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}')).count();
    arabic > letters().filter(|c| *c < '\u{250}').count()
}

fn named<T: DeserializeOwned>(value: Option<&str>) -> Option<T> {
    serde_json::from_value(value?.into()).ok()
}

fn is_language(text: &str) -> bool {
    let mut parts = text.split('-');
    parts.next().is_some_and(|p| matches!(p.len(), 2..=3) && p.bytes().all(|b| b.is_ascii_lowercase()))
        && parts.all(|p| matches!(p.len(), 2..=8) && p.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Puts the first results into the built page. They are data in there: no `<` of theirs can end the element they stand in.
pub fn fill(page: &str, boot: &SearchBoot) -> String {
    let data = serde_json::to_string(boot).unwrap_or_else(|_| "null".into()).replace('<', "\\u003c");
    page.replacen(">null</script>", &format!(">{data}</script>"), 1)
}

/// The headers every answer of the page carries. `pictures` are the origins pictures may come from.
pub fn headers(pictures: &[&str]) -> Vec<(&'static str, String)> {
    let policy = format!(
        "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self' data: blob: {}; connect-src 'self'; worker-src 'self'; \
         base-uri 'none'; form-action 'self'; frame-ancestors 'none'",
        pictures.join(" ")
    );
    vec![("Content-Security-Policy", policy), ("Referrer-Policy", "no-referrer".into()), ("X-Content-Type-Options", "nosniff".into())]
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Millis = 1_798_891_200_000.0;

    fn at(query: &str) -> Search {
        read(query, &Usual::default(), NOW)
    }

    #[test]
    fn an_address_is_the_whole_search() {
        assert_eq!(at("q=sea%20otters"), Search { text: "sea otters".into(), page: 1, ..Default::default() });
        let all = at("q=%D9%82%D8%B7+a&kind=images&page=3&typed=1&lang=ar-KW&region=KW&from=2026-01-01&to=2026-01-31&safe=strict&near=Salmiya&lens=vanta-code&rules=0&size=large&length=short&licence=x");
        assert_eq!((all.text.as_str(), all.kind, all.page, all.as_typed, all.plain, all.safe), ("قط a", SearchKind::Images, 3, true, true, Safe::Strict));
        assert_eq!((all.language.as_deref(), all.region.as_deref(), all.near.as_deref(), all.lens.as_deref()), (Some("ar-KW"), Some("KW"), Some("Salmiya"), Some("vanta-code")));
        assert_eq!((all.from, all.to), (time::date("2026-01-01"), time::date("2026-02-01").map(|t| t - 1.0)));
        // A filter of another kind, and one with a value that doesn't exist, are left out.
        assert_eq!(all.filters.into_iter().collect::<Vec<_>>(), [("size".to_string(), "large".to_string())]);
        assert_eq!(at("q=x&from=7d").from, Some(NOW - 7.0 * DAY));
        assert_eq!(at("q=x&kind=news&outlet=BBC").filters["outlet"], "BBC");
    }

    #[test]
    fn what_makes_no_sense_is_as_if_it_was_not_there() {
        let odd = at("q=x&q=y&kind=zoo&page=-4&lang=EN&region=kw&from=2026-13-01&to=8d&safe=no&near=%00&lens=");
        assert_eq!(odd, Search { text: "x".into(), page: 1, ..Default::default() });
        assert_eq!((at("page=2abc").page, at("page=999999999999").page, at("page=500").page), (2, 1, 100));
        assert_eq!(at(&format!("q={}", "x".repeat(5000))).text.len(), crate::understand::LONGEST);
        for wrong in ["", "&&&=", "%", "%FF%FE=%FF", "q=%E2%82"] {
            at(wrong);
        }
    }

    #[test]
    fn settings_count_where_the_address_is_silent() {
        let usual = Usual { language: Some("ar".into()), region: Some("KW".into()), near: Some("Salmiya".into()), safe: Safe::Strict };
        let search = read("q=x&region=", &usual, NOW);
        assert_eq!((search.language.as_deref(), search.region, search.near.as_deref(), search.safe), (Some("ar"), None, Some("Salmiya"), Safe::Strict));
    }

    #[test]
    fn a_shortcut_leads_to_a_site_or_to_a_view() {
        assert_eq!(leads("!w sea otters", &[], false).unwrap(), "https://wikipedia.org/w/index.php?search=sea%20otters");
        let view = leads("قط & كلب !i", &[], false).unwrap();
        let search = at(view.strip_prefix('?').unwrap());
        assert_eq!((search.text.as_str(), search.kind), ("قط & كلب", SearchKind::Images));
        assert_eq!(leads("css !important", &[], false), None);
    }

    #[test]
    fn the_language_of_the_page_is_that_of_most_letters() {
        for (text, arabic) in [("الطقس", true), ("weather", false), ("شروط visa الكويت", true), ("visa شروط application", false), ("قطط site:example.com", true), ("12 + 3", false)] {
            assert_eq!(is_arabic(text), arabic, "{text}");
        }
    }

    #[test]
    fn nothing_in_the_results_can_leave_its_element() {
        let results = vanta_core::api::search::Results { spelling: Some("</script><script>alert(1)</script><!--".into()), ..Default::default() };
        let boot = SearchBoot {
            results: Some(results),
            sources: vec![],
            settings: Default::default(),
            fixed: vec![],
            space: String::new(),
            spaces: vec![],
            engines: vec![],
            lenses: vec![],
        };
        let page = fill("<script id=\"boot\">null</script><p>null</script>", &boot);
        assert_eq!((page.matches("</script>").count(), page.matches("<!--").count()), (2, 0));
        let data = page.split_once('>').and_then(|p| p.1.split_once("</script>")).map(|p| p.0).unwrap();
        assert!(serde_json::from_str::<serde_json::Value>(data).unwrap()["results"]["spelling"].as_str().unwrap().starts_with("</script>"));
    }

    #[test]
    fn the_map_is_a_source_only_when_it_is_one() {
        let dir = std::env::temp_dir().join(format!("vanta-map-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (index, you) = (dir.join("vanta-index.db"), You::default());
        assert!(map(&index, &you).is_none());
        std::fs::write(dir.join(MAP), "<html>not found</html>").unwrap();
        assert!(map(&index, &you).is_none());
        std::fs::write(dir.join(MAP), b"PMTiles\x03and the tiles").unwrap();
        assert!(map(&index, &you).unwrap().on && !map(&index, &You { off: vec!["vanta-map".into()], ..You::default() }).unwrap().on);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

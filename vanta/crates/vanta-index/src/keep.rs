//! What stays out of the index, each by a rule one can read: private, adult, unsafe and worthless pages, and what somebody
//! asked to have removed.
use std::{collections::HashSet, sync::LazyLock};
use vanta_core::{address::page_key, api::search::SearchKind};
use vanta_search::{
    index::Document,
    words::{self, Word},
};

/// Addresses somebody asked to have removed: one on a line, with everything below it. `vanta-index remove` adds to it, and
/// every run applies it.
pub const REMOVED: &str = include_str!("../removed.txt");

/// A word in the site's name, title or description that makes the whole site one for adults only. An encyclopedia's article about
/// it is only marked. `نيك` isn't here: it's also how the name Nick is written.
const ADULT: &[&str] = &[
    "porn", "porno", "porns", "pornhub", "pornography", "xxx", "xvideos", "xnxx", "xhamster", "redtube", "youporn", "hentai", "milf", "camgirl", "camgirls", "chaturbate", "onlyfans", "brazzers", "rule34", "nhentai",
    "stripchat", "escort", "escorts", "fetish", "bdsm", "nudes", "erotica", "سكس", "اباحي", "إباحي", "إباحية", "اباحية", "xnx",
];
/// A word that only says that the page isn't for everyone. Kept out when SafeSearch is on, judged by the engine.
const GROWN_UP: &[&str] = &["sex", "sexual", "sexuality", "nude", "nudity", "erotic", "orgasm", "masturbation", "penis", "vagina", "prostitution", "جنسي", "جنسية", "عري", "دعارة"];
/// Gambling, which Kuwait's law forbids, and sites that live from other people's films and programs.
const UNWANTED: &[&str] = &[
    "casino", "casinos", "betting", "bookmaker", "1xbet", "bet365", "betway", "melbet", "22bet", "parimatch", "slots", "jackpot", "قمار", "مراهنات", "كازينو", "torrent", "torrents", "piratebay", "1337x", "123movies", "fmovies",
    "yts", "moviesda", "tamilrockers", "crackstreams", "warez", "keygen", "cracked", "modapk",
];
/// Parts of a site's name that such sites are made of. Long enough not to be inside an honest word.
const UNWANTED_PARTS: &[&str] = &["porn", "xvideo", "xnxx", "hentai", "sexcam", "casino", "1xbet", "betting", "torrent", "123movie", "moviesda", "tamilrocker", "yts.", "fmovies", "putlocker", "crackstream", "modapk", "apkmod", "nsfw"];
const UNWANTED_ENDINGS: &[&str] = &["xxx", "porn", "adult", "sex", "cam", "bet", "casino", "poker"];
/// The first label of hosts that are somebody's door, not a page for everyone.
const PRIVATE: &[&str] = &[
    "login", "signin", "auth", "sso", "accounts", "account", "id", "idp", "oauth", "secure", "mail", "webmail", "owa", "outlook", "admin", "intranet", "vpn", "remote", "portal", "api", "cdn", "static", "img", "images", "assets",
    "staging", "test", "dev", "localhost",
];
/// A front page that is titled so shows that there is nothing, or nothing for a program.
const EMPTY: &[&str] = &[
    "404", "403", "401", "500", "502", "503", "not found", "forbidden", "access denied", "error", "just a moment", "attention required", "are you a robot", "robot check", "captcha", "verify you are human", "verifying your browser",
    "ddos-guard", "index of", "domain for sale", "is for sale", "parked", "coming soon", "under construction", "site not found", "welcome to nginx", "apache2", "iis windows", "default page", "suspended", "redirecting",
    "sign in", "log in", "login", "unsupported browser", "javascript is", "loading", "untitled", "service unavailable", "bad gateway", "page not found", "صفحة غير موجودة", "تسجيل الدخول",
];

/// Whether `url` is, or lies below, one of these addresses.
pub fn is_removed(removed: &str, url: &str) -> bool {
    let key = page_key(url);
    removed.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).any(|line| {
        let line = page_key(line);
        key.strip_prefix(&line).is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '?'])) || !line.contains('/') && key.split(['/', '?']).next().unwrap_or_default().strip_suffix(&line).is_some_and(|sub| sub.ends_with('.'))
    })
}

/// Why a site isn't even asked for its front page.
pub fn refuse_host(host: &str) -> Option<&'static str> {
    let host = host.trim_start_matches("www.").to_lowercase();
    let first = host.split('.').next().unwrap_or_default();
    if host.contains(':') || !host.contains('.') || host.split('.').all(|p| p.parse::<u8>().is_ok()) {
        return Some("an address of a computer, not of a site");
    }
    if PRIVATE.contains(&first) && host.matches('.').count() > 1 {
        return Some("somebody's sign-in or a part of another site");
    }
    if UNWANTED_ENDINGS.iter().any(|e| host.ends_with(&format!(".{e}"))) || UNWANTED_PARTS.iter().any(|p| host.contains(p)) {
        return Some("adult, gambling or stolen");
    }
    None
}

fn has(words: &[Word], list: &'static LazyLock<HashSet<String>>) -> bool {
    words.iter().any(|w| list.contains(&w.exact))
}

/// Brought to the form in which words are compared.
fn folded(list: &[&str]) -> HashSet<String> {
    list.iter().flat_map(|w| words::split(w)).map(|w| w.exact).collect()
}

/// Why a document stays out, or `None`. It also marks what isn't for everyone.
pub fn refuse(document: &mut Document) -> Option<&'static str> {
    static ADULT_WORDS: LazyLock<HashSet<String>> = LazyLock::new(|| folded(ADULT));
    static GROWN_UP_WORDS: LazyLock<HashSet<String>> = LazyLock::new(|| folded(GROWN_UP));
    static UNWANTED_WORDS: LazyLock<HashSet<String>> = LazyLock::new(|| folded(UNWANTED));
    if is_removed(REMOVED, &document.url) {
        return Some("somebody asked to have it removed");
    }
    let mut named = words::split(&document.title);
    for name in &document.names {
        named.extend(words::split(name));
    }
    named.extend(words::split(&document.short));
    let adult = has(&named, &ADULT_WORDS);
    if adult && (document.official || document.kind != SearchKind::Web) {
        return Some("adult");
    }
    if document.official {
        let about = words::split(&document.text);
        if has(&about, &ADULT_WORDS) {
            return Some("adult");
        }
        if has(&named, &UNWANTED_WORDS) || has(&about, &UNWANTED_WORDS) {
            return Some("gambling or stolen");
        }
        let title = document.title.to_lowercase();
        // `Login` is a sign-in page, `Login VSI` a company.
        let a_part = |e: &str| title.split(['|', '·', '–']).chain(title.split(" - ")).any(|p| p.trim() == e);
        if EMPTY.iter().any(|e| title.starts_with(e) && e.len() > 7 || title.ends_with(&format!(" {e}")) || a_part(e)) {
            return Some("there is nothing on it");
        }
    }
    if adult || has(&named, &GROWN_UP_WORDS) {
        document.adult = Some(true);
    }
    None
}

/// Kuwait's government wants nothing of its pages copied. A name is no text, so only that stays of a page fetched there.
pub fn only_its_name(document: &mut Document) {
    if page_key(&document.url).split('/').next().is_some_and(|h| h.ends_with(".gov.kw")) {
        document.text.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn front(title: &str, text: &str) -> Document {
        Document { url: "https://a.example/".into(), title: title.into(), text: text.into(), official: true, adult: Some(false), ..Default::default() }
    }

    #[test]
    fn each_rule_keeps_its_pages_out_and_leaves_honest_ones() {
        for (title, text, why) in [
            ("Free Porn Videos", "", Some("adult")),
            ("افلام سكس", "", Some("adult")),
            ("Videos", "The best XXX clips", Some("adult")),
            ("Play now", "Online casino and slots", Some("gambling or stolen")),
            ("Just a moment...", "", Some("there is nothing on it")),
            ("Error", "", Some("there is nothing on it")),
            ("Example 404", "", Some("there is nothing on it")),
            ("Login | Kuwait Airways", "", Some("there is nothing on it")),
            ("تسجيل الدخول", "", Some("there is nothing on it")),
            ("Error Fares from Kuwait", "Cheap flights", None),
            ("Essex County Council", "Services for Essex", None),
            ("بيت التمويل الكويتي", "بنك إسلامي", None),
        ] {
            assert_eq!(refuse(&mut front(title, text)), why, "{title}");
        }
        for (url, text) in [("https://www.moi.gov.kw/main/", ""), ("https://notgov.kw/", "What we do.")] {
            let mut page = Document { url: url.into(), ..front("MOI", "What we do.") };
            only_its_name(&mut page);
            assert_eq!(page.text, text, "{url}");
        }
        // An article about it is an article, but not for everyone.
        for (title, kind, why, adult) in [
            ("Human sexuality", SearchKind::Web, None, true),
            ("Pornography", SearchKind::Web, None, true),
            ("Porn star on stage", SearchKind::Images, Some("adult"), false),
            ("نيك جوناس", SearchKind::Web, None, false),
        ] {
            let mut article = Document { title: title.into(), kind, url: "https://en.wikipedia.org/wiki/X".into(), adult: Some(false), ..Default::default() };
            assert_eq!((refuse(&mut article), article.adult), (why, Some(adult)), "{title}");
        }
    }

    #[test]
    fn doors_and_computers_are_no_sites() {
        for host in ["login.example.com", "10.0.0.1", "localhost", "example.com:8080", "best.casino", "freeporn.example", "webmail.company.com.kw"] {
            assert!(refuse_host(host).is_some(), "{host}");
        }
        for host in ["example.com", "www.kfh.com", "id.me", "test.de", "sussex.ac.uk", "moi.gov.kw", "alphabet.com"] {
            assert!(refuse_host(host).is_none(), "{host}");
        }
    }

    #[test]
    fn a_removed_address_takes_what_is_below_it_and_nothing_else() {
        let removed = "# why\nhttps://www.a.example/private\nb.example\n";
        for (url, gone) in [
            ("https://a.example/private", true),
            ("http://www.a.example/private/x?y=1", true),
            ("https://a.example/privateer", false),
            ("https://a.example/", false),
            ("https://b.example/x", true),
            ("https://sub.b.example/x", true),
            ("https://ab.example/x", false),
        ] {
            assert_eq!(is_removed(removed, url), gone, "{url}");
        }
    }
}

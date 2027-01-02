//! An address the way it may be shown: short, and never looking like another one.
use crate::{
    api::{address::Shown, tabs::Security},
    text::fold,
};
use icu_properties::{
    CodePointMapData,
    props::{GeneralCategory, Script},
};
use url::{Position, Url};

/// An address of VANTA Search in the form the engine reports it, or nothing for any other address. Its results are a real
/// page, which the program answers itself.
pub fn search_page(url: &str) -> Option<String> {
    let rest = url.strip_prefix("vanta://search").filter(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#']))?;
    // To the engine the scheme is one like http, with the same rules for which letters are written as `%…`.
    let parsed = Url::parse(&format!("http://search{rest}")).ok()?;
    Some(format!("vanta://search{}", &parsed[Position::BeforePath..]))
}

/// One of VANTA's other own pages, which the interface draws without a web page.
pub fn is_drawn(url: &str) -> bool {
    url.starts_with("vanta:") && search_page(url).is_none()
}

pub fn show(url: &str) -> Shown {
    if let Some(inner) = url.strip_prefix("view-source:").filter(|inner| !inner.starts_with("view-source:")) {
        let shown = show(inner);
        return Shown { before: format!("view-source:{}", shown.before), ..shown };
    }
    let Ok(parsed) = Url::parse(url) else { return Shown { after: cut(url), ..Default::default() } };
    let rest = || {
        let rest = decode(&url_rest(&parsed));
        if rest == "/" { String::new() } else { cut(&rest) }
    };
    match (parsed.scheme(), parsed.host_str().unwrap_or_default()) {
        ("file", "") => Shown { after: cut(&decode(parsed.path().trim_start_matches('/'))), ..Default::default() },
        ("file", share) => Shown { after: format!("//{share}{}", rest()), ..Default::default() },
        (_, "") => Shown { after: cut(url), ..Default::default() },
        // A name and password in front of the host ("https://bank.com@evil.example") are only ever a trick here.
        (scheme, host) => Shown {
            before: if scheme == "https" { String::new() } else { format!("{scheme}://") },
            host: show_host(host) + &parsed.port().map(|p| format!(":{p}")).unwrap_or_default(),
            after: rest(),
        },
    }
}

/// What can be said about the connection of a page. `state` is the engine's word for it (`securityState` of DevTools), empty
/// as long as it hasn't said anything.
pub fn security(url: &str, state: &str) -> Security {
    let url = url.strip_prefix("view-source:").unwrap_or(url);
    let starts = |scheme: &str| url.starts_with(scheme);
    match state {
        // A file with the name of a server (`file://server/…`) came over the network.
        _ if starts("vanta:") || starts("file:///") => Security::Local,
        _ if !(starts("http:") || starts("https:")) => Security::Unknown,
        "" | "unknown" => Security::Unknown,
        // The last word may still be about the page before.
        "secure" if starts("https:") => Security::Secure,
        "insecure-broken" => Security::Broken,
        _ => Security::NotSecure,
    }
}

/// The whole of it as one text.
pub fn show_text(url: &str) -> String {
    let Shown { before, host, after } = show(url);
    before + &host + &after
}

fn url_rest(url: &Url) -> String {
    url[url::Position::BeforePath..].to_string()
}

/// Addresses can be megabytes long (`data:`); nobody reads past this.
fn cut(text: &str) -> String {
    text.chars().take(500).collect()
}

/// Turns `%C3%A9` back into `é`, for letters and digits only: a hidden or joining character stays visible as its code.
fn decode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let mut bytes = [0u8; 4];
        let mut decoded = None;
        for n in 1..=4 {
            let hex = rest.get(n * 3 - 2..n * 3).filter(|_| rest.as_bytes()[n * 3 - 3] == b'%');
            let Some(byte) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) else { break };
            bytes[n - 1] = byte;
            if let Ok(text) = std::str::from_utf8(&bytes[..n]) {
                decoded = text.chars().next().filter(|c| !c.is_ascii() && c.is_alphanumeric()).map(|c| (c, n * 3));
                break;
            }
        }
        match decoded {
            Some((c, used)) => {
                out.push(c);
                rest = &rest[used..];
            }
            None => {
                out.push('%');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

/// `host` as the engine gives it (`xn--…` for other alphabets), without `www.`, in its own alphabet when that is safe.
pub fn show_host(host: &str) -> String {
    let host = host.strip_prefix("www.").filter(|rest| rest.contains('.')).unwrap_or(host);
    let ending = host.trim_end_matches('.').rsplit('.').next().unwrap_or_default();
    let label = |label: &str| {
        if !label.starts_with("xn--") {
            return label.to_string();
        }
        match idna::domain_to_unicode(label) {
            (text, Ok(())) if honest(&text, ending) => text,
            _ => label.to_string(),
        }
    };
    host.split('.').map(label).collect::<Vec<_>>().join(".")
}

/// Letters of other alphabets that look like Latin ones, and the endings where their alphabet is at home.
const LOOKALIKES: &[(Script, &str, &[&str])] = &[
    (Script::Cyrillic, "асԁеһіјӏорԛѕԝхуъьҽпгѵѡԍкмнтв", &["ru", "su", "ua", "by", "bg", "kz", "rs", "mk", "mn", "kg"]),
    (Script::Greek, "αικνρυωηοτγχεβζμ", &["gr", "cy"]),
    (Script::Armenian, "ագզէլհյոսւօք", &["am"]),
    (Script::Georgian, "იოყძხჽჿ", &["ge"]),
];

/// Alphabets in everyday use. Anything else (Cherokee, Coptic, Lisu) is mostly met in look-alikes.
const EVERYDAY: &[Script] = &[
    Script::Latin,
    Script::Cyrillic,
    Script::Greek,
    Script::Armenian,
    Script::Georgian,
    Script::Arabic,
    Script::Hebrew,
    Script::Han,
    Script::Hiragana,
    Script::Katakana,
    Script::Bopomofo,
    Script::Hangul,
    Script::Devanagari,
    Script::Bengali,
    Script::Gurmukhi,
    Script::Gujarati,
    Script::Oriya,
    Script::Tamil,
    Script::Telugu,
    Script::Kannada,
    Script::Malayalam,
    Script::Sinhala,
    Script::Thai,
    Script::Lao,
    Script::Khmer,
    Script::Myanmar,
    Script::Tibetan,
    Script::Ethiopic,
    Script::Thaana,
];

/// Names worth imitating. An accented version of one of these is shown as `xn--…`.
const FAMOUS: &str = " google gmail youtube facebook instagram whatsapp amazon paypal apple icloud microsoft outlook office \
live xbox github gitlab netflix twitter reddit linkedin ebay tiktok discord steam steampowered steamcommunity twitch roblox \
epicgames minecraft yahoo bing wikipedia dropbox adobe spotify telegram signal openai chatgpt claude stripe revolut wise \
booking airbnb walmart target aliexpress alibaba binance coinbase kraken metamask blockchain chase wellsfargo bankofamerica \
citibank hsbc barclays santander lloyds natwest ing sparkasse commerzbank postbank bnpparibas dhl ups fedex usps hermes \
yandex duckduckgo cloudflare zoom slack notion canva pinterest snapchat ";

/// May this label be shown in its own letters? Follows the same lines as Chromium's rules for international names.
fn honest(label: &str, ending: &str) -> bool {
    let scripts = CodePointMapData::<Script>::new();
    let kinds = CodePointMapData::<GeneralCategory>::new();
    let mut used: Vec<Script> = vec![];
    let mut marks = false;
    for c in label.chars() {
        if c.is_ascii_digit() || c == '-' || c == 'ー' {
            continue;
        }
        match kinds.get(c) {
            GeneralCategory::NonspacingMark | GeneralCategory::SpacingMark => marks = true,
            _ if c.is_alphabetic() => {}
            _ => return false,
        }
        let script = scripts.get(c);
        if script != Script::Inherited && !used.contains(&script) {
            used.push(script);
        }
    }
    if used.is_empty() || used.iter().any(|s| !EVERYDAY.contains(s)) {
        return false;
    }
    let only = |allowed: &[Script]| used.iter().all(|s| allowed.contains(s));
    let single = used.len() == 1;
    // Japanese, Korean and Chinese names mix alphabets, plain Latin included.
    let latin_is_plain = label.chars().all(|c| c.is_ascii() || scripts.get(c) != Script::Latin);
    let mixed = latin_is_plain
        && (only(&[Script::Latin, Script::Han, Script::Hiragana, Script::Katakana])
            || only(&[Script::Latin, Script::Han, Script::Hangul])
            || only(&[Script::Latin, Script::Han, Script::Bopomofo]));
    if !single && !mixed {
        return false;
    }
    if !single {
        return true;
    }
    // A loose accent on these alphabets means a letter that has no form of its own, such as a dot under an `o`.
    if marks && matches!(used[0], Script::Latin | Script::Cyrillic | Script::Greek) {
        return false;
    }
    if used[0] == Script::Latin {
        let known = |c: char| c.is_ascii() || matches!(c, '\u{e0}'..='\u{17e}' | '\u{1a1}' | '\u{1b0}' | '\u{218}'..='\u{21b}' | '\u{1e00}'..='\u{1eff}');
        return label.chars().all(|c| known(c) && !matches!(c, 'þ' | 'ĸ' | 'ŉ' | 'ŀ'))
            && !FAMOUS.contains(&format!(" {} ", fold(label)));
    }
    let Some((_, lookalikes, home)) = LOOKALIKES.iter().find(|(script, ..)| *script == used[0]) else { return true };
    !ending.is_ascii()
        || ending.starts_with("xn--")
        || home.contains(&ending)
        || label.chars().any(|c| c.is_alphabetic() && !c.is_ascii() && !lookalikes.contains(c))
}

/// The same for two addresses of the same page: no scheme, no `www.`, no tracking, no place on the page.
pub fn page_key(url: &str) -> String {
    let Ok(mut parsed) = Url::parse(url) else { return url.to_string() };
    if !matches!(parsed.scheme(), "http" | "https") {
        return url.to_string();
    }
    // Some sites keep the page itself behind the `#`.
    if !parsed.fragment().is_some_and(|f| f.starts_with(['/', '!'])) {
        parsed.set_fragment(None);
    }
    if let Some(query) = parsed.query() {
        let tracks = |name: &str| {
            name.starts_with("utm_") || matches!(name, "fbclid" | "gclid" | "dclid" | "msclkid" | "igshid" | "mc_eid")
        };
        let kept: Vec<_> = query.split('&').filter(|p| !p.is_empty() && !tracks(p.split('=').next().unwrap_or_default())).collect();
        let kept = kept.join("&");
        parsed.set_query(Some(kept.as_str()).filter(|q| !q.is_empty()));
    }
    let host = parsed.host_str().unwrap_or_default();
    let host = host.strip_prefix("www.").unwrap_or(host);
    let port = parsed.port().map(|p| format!(":{p}")).unwrap_or_default();
    format!("{host}{port}{}", url_rest(&parsed).trim_end_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_vanta_search_is_a_page_of_the_engine() {
        for (url, page) in [
            ("vanta://search", "vanta://search/"),
            ("vanta://search?q=a", "vanta://search/?q=a"),
            ("vanta://search/?q=it's \"here\"", "vanta://search/?q=it%27s%20%22here%22"),
            ("vanta://search/?q=%D8%A7&kind=images#3", "vanta://search/?q=%D8%A7&kind=images#3"),
        ] {
            assert_eq!(search_page(url).as_deref(), Some(page));
            assert!(!is_drawn(url));
        }
        for url in ["vanta://searches/", "vanta://search.evil/", "vanta://search@evil/", "vanta://search:80/", "vanta:search/", "vanta://settings/search"] {
            assert_eq!(search_page(url), None, "{url}");
            assert!(is_drawn(url));
        }
        assert!(search_page("https://search/").is_none() && !is_drawn("https://search/"));
    }


    #[test]
    fn nothing_is_said_about_a_connection_nobody_knows() {
        for (url, state, is) in [
            ("https://a.example/", "secure", Security::Secure),
            ("https://a.example/", "insecure-broken", Security::Broken),
            ("http://a.example/", "neutral", Security::NotSecure),
            ("http://a.example/", "secure", Security::NotSecure),
            ("view-source:https://a.example/", "secure", Security::Secure),
            ("file:///C:/a.html", "neutral", Security::Local),
            ("vanta://settings/tabs", "", Security::Local),
            // It hasn't arrived.
            ("https://a.example/", "", Security::Unknown),
            // A website can make each of these and write into it what it likes.
            ("about:blank", "neutral", Security::Unknown),
            ("blob:https://evil.example/1b2c", "secure", Security::Unknown),
            ("data:text/html,hi", "neutral", Security::Unknown),
            ("file://server/a.html", "neutral", Security::Unknown),
        ] {
            assert_eq!(security(url, state), is, "{url} {state}");
        }
    }

    fn shown(url: &str) -> [String; 3] {
        let Shown { before, host, after } = show(url);
        [before, host, after]
    }

    #[test]
    fn an_address_comes_in_three_parts() {
        for (url, parts) in [
            ("https://www.example.com/", ["", "example.com", ""]),
            ("https://example.com/a/b?q=1#c", ["", "example.com", "/a/b?q=1#c"]),
            ("http://example.com:8080/", ["http://", "example.com:8080", ""]),
            ("https://bank.com@evil.example/x", ["", "evil.example", "/x"]),
            ("https://www.com/", ["", "www.com", ""]),
            ("vanta://settings/tabs", ["vanta://", "settings", "/tabs"]),
            ("file:///C:/a%20b.txt", ["", "", "C:/a%20b.txt"]),
            ("about:blank", ["", "", "about:blank"]),
            ("view-source:http://a.com/x", ["view-source:http://", "a.com", "/x"]),
            ("https://de.wikipedia.org/wiki/K%C3%A4se", ["", "de.wikipedia.org", "/wiki/Käse"]),
        ] {
            assert_eq!(shown(url), parts, "{url}");
        }
    }

    #[test]
    fn hidden_characters_stay_codes() {
        for path in ["/%E2%80%AEgpj.exe", "/a%20b", "/%00", "/%E2%80%8B", "/%", "/%E2%80", "/%zz", "/%2Fx", "/%C2%A0"] {
            assert_eq!(shown(&format!("https://a.com{path}"))[2], path);
        }
        assert_eq!(show(&format!("data:text/html,{}", "x".repeat(10_000))).after.len(), 500);
    }

    /// The host as the engine would give it, then as it is shown.
    fn host(text: &str) -> String {
        show_host(&idna::domain_to_ascii(text).unwrap())
    }

    #[test]
    fn honest_names_are_shown_in_their_own_letters() {
        for name in [
            "münchen.de", "españa.es", "łódź.pl", "türkçe.com", "việtnam.vn", "пример.рф", "яндекс.ru", "привет.com", "ελλάδα.gr",
            "例え.jp", "日本語.com", "東京ラーメン.jp", "한국.kr", "中国.cn", "abc中国.cn", "हिन्दी.भारत", "ไทย.com", "مثال.com",
            "ישראל.co.il", "café.com",
        ] {
            assert_eq!(host(name), name, "{name}");
        }
    }

    #[test]
    fn lookalikes_are_shown_as_codes() {
        for name in [
            "аррӏе.com",   // all Cyrillic
            "раураl.com",  // Cyrillic with a Latin l
            "gооgle.com",  // two Cyrillic letters
            "göogle.com",
            "pаypal.com",
            "gıthub.com",
            "ραυραι.com",  // Greek
            "օոօ.com",     // Armenian
            "ꭺррle.com",   // Cherokee
            "google.com.аррӏе.net",
        ] {
            let said = host(name);
            assert!(said.is_ascii() && said.contains("xn--"), "{name} became {said}");
        }
        assert_eq!(show_host("xn--a"), "xn--a", "a broken code");
        assert_eq!(host("сосо.ru"), "сосо.ru", "Cyrillic is at home there");
    }

    #[test]
    fn the_same_page_has_the_same_key() {
        let same = |a: &str, b: &str| page_key(a) == page_key(b);
        assert!(same("http://www.example.com", "https://example.com/#top"));
        assert!(same("https://a.com/x?utm_source=b&id=1&fbclid=z", "https://a.com/x?id=1"));
        assert!(!same("https://a.com/x?id=1", "https://a.com/x?id=2"));
        assert!(!same("https://a.com/#/inbox", "https://a.com/#/sent"));
        assert!(!same("https://a.com/X", "https://a.com/x"));
        assert!(!same("https://a.com:8080/", "https://a.com/"));
        assert!(!same("vanta://settings/tabs", "vanta://settings/search"));
    }
}

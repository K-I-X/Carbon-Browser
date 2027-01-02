//! What was typed: an address, or words to search for.
use super::{Engines, encode, search_page};
use std::{collections::HashSet, net::Ipv4Addr, sync::LazyLock};
use url::{Host, Url};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Go {
    /// `guessed` means nobody typed `https`, so when it can't be reached `http` may be tried.
    To { url: String, guessed: bool },
    /// `engine` is the engine's id and `words` what is searched for.
    Search { url: String, engine: String, words: String },
    /// Not done, and this is why.
    Refused(String),
}

/// The last parts of names on the internet (`com`, `de`, `xn--p1ai`), from the ICANN part of the Public Suffix List.
static ENDINGS: LazyLock<HashSet<&str>> = LazyLock::new(|| include_str!("tlds.txt").split_whitespace().collect());
/// Endings that only exist inside a home, a company or this computer.
const LOCAL: &[&str] = &["localhost", "local", "lan", "home", "internal", "intranet", "corp", "test", "arpa", "private"];
/// Schemes written without `//` that something on the computer opens.
const BARE: &[&str] = &["mailto", "tel", "sms", "magnet", "data", "blob", "about", "xmpp", "sip", "ms-settings"];

/// As much as the engine takes for an address.
const LONGEST: usize = 2 << 20;

/// What is refused is explained without repeating it: it may hold a password, and the sentence can end up in a log.
pub fn read(text: &str, engines: &Engines) -> Go {
    if text.len() > LONGEST {
        return Go::Refused("That is too long for an address or a search.".into());
    }
    let text: String = text.trim().chars().filter(|c| !matches!(c, '\n' | '\r' | '\t')).collect();
    let text = text.as_str();
    if text.is_empty() {
        return Go::To { url: "vanta://newtab".into(), guessed: false };
    }
    if let Some(words) = text.strip_prefix('?') {
        return search(words, engines);
    }
    if engines.pick(text).1 != text {
        return search(text, engines);
    }
    file(text).or_else(|| with_scheme(text)).or_else(|| host(text)).unwrap_or_else(|| search(text, engines))
}

fn search(text: &str, engines: &Engines) -> Go {
    let (engine, words) = engines.pick(text);
    Go::Search { url: engine.url.replace("%s", &encode(words)), engine: engine.id.clone(), words: words.into() }
}

fn to(url: impl Into<String>) -> Option<Go> {
    Some(Go::To { url: url.into(), guessed: false })
}

/// `C:\notes.txt`, `"C:\my files"` and `\\server\share`.
fn file(text: &str) -> Option<Go> {
    let text = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or(text);
    let bytes = text.as_bytes();
    let drive = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    let path = |rest: &str| {
        // `/` stays, and so do the letters of every language: Chromium encodes those itself.
        let keep = |c: char| match c {
            '\\' => "/".to_string(),
            '%' | '#' | '?' | ' ' => encode(&c.to_string()),
            _ => c.to_string(),
        };
        rest.chars().map(keep).collect::<String>()
    };
    if drive && matches!(bytes.get(2), None | Some(b'\\' | b'/')) {
        return to(format!("file:///{}:/{}", bytes[0].to_ascii_uppercase() as char, path(text.get(3..).unwrap_or(""))));
    }
    let share = text.strip_prefix("\\\\").filter(|rest| rest.starts_with(|c: char| c.is_alphanumeric()))?;
    to(format!("file://{}", path(share)))
}

fn with_scheme(text: &str) -> Option<Go> {
    let (scheme, rest) = text.split_once(':')?;
    let scheme = scheme.to_ascii_lowercase();
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.');
    if !scheme.starts_with(|c: char| c.is_ascii_alphabetic()) || !scheme.chars().all(plain) {
        return None;
    }
    match scheme.as_str() {
        // Pasting one of these into the address bar is how people are tricked into handing over the page they are on.
        "javascript" | "vbscript" => {
            Some(Go::Refused("VANTA doesn't run code from the address bar. Use the developer tools (F12) for that.".into()))
        }
        "http" | "https" => {
            // Forgives `https:example.com` and `https:/example.com`.
            let rest = rest.trim_start_matches(['/', '\\']);
            match Url::parse(&format!("{scheme}://{rest}")) {
                Ok(url) if !rest.is_empty() => to(url),
                _ => Some(Go::Refused("That isn't a complete address.".into())),
            }
        }
        // Each one would be a step deeper, and the clipboard can hold thousands.
        "view-source" if rest.get(..12).is_some_and(|start| start.eq_ignore_ascii_case("view-source:")) => {
            Some(Go::Refused("That isn't a complete address.".into()))
        }
        "view-source" => match with_scheme(rest).or_else(|| host(rest)) {
            Some(Go::To { url, .. }) if url.starts_with("http") => to(format!("view-source:{url}")),
            Some(Go::Refused(why)) => Some(Go::Refused(why)),
            _ => None,
        },
        "vanta" => Url::parse(text).ok().and_then(|url| to(search_page(url.as_str()).unwrap_or(url.into()))),
        "file" => Url::parse(text).ok().and_then(to),
        _ if BARE.contains(&scheme.as_str()) && !rest.is_empty() && !rest.starts_with(' ') => to(text),
        // `steam://run/440`, but not `see http://…`, which has no plain scheme.
        _ if rest.starts_with("//") && rest.len() > 2 && !text.contains(' ') => to(text),
        _ => None,
    }
}

/// An address without a scheme: `example.com/page`, `localhost:3000`, `192.168.1.1`, `printer/`.
fn host(text: &str) -> Option<Go> {
    let end = text.find(['/', '?', '#', '\\']).unwrap_or(text.len());
    let (authority, rest) = text.split_at(end);
    // `me@example.com` is somebody's mail address, and `what is 3.5` a question.
    if authority.is_empty() || authority.contains(['@', ' ']) {
        return None;
    }
    let (name, port) = match authority.rsplit_once(':') {
        Some((name, port)) if !port.contains(']') => {
            port.parse::<u16>().ok()?;
            (name, Some(port))
        }
        _ => (authority, None),
    };
    // A host is ASCII after this: `münchen.de` has become `xn--mnchen-3ya.de`, `3.5` has become `3.0.0.5`.
    let parsed = Url::parse(&format!("http://{authority}{rest}")).ok()?;
    let local = match parsed.host()? {
        // Only four numbers are an address. The engine would also take `3.5`, which nobody means that way.
        Host::Ipv4(_) => name.parse::<Ipv4Addr>().is_ok().then_some(true)?,
        Host::Ipv6(_) => true,
        Host::Domain(domain) => {
            let domain = domain.trim_end_matches('.');
            let last = domain.rsplit('.').next().unwrap_or_default();
            let real = domain.split('.').all(|l| !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-'));
            let odd = domain.contains(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '.' | '_'));
            match () {
                _ if !real || odd => return None,
                _ if domain == "localhost" => true,
                // One word is a machine on the network when it says so with a port or a slash; otherwise it's a word.
                _ if !domain.contains('.') => (port.is_some() || rest == "/" || rest.starts_with("/?")).then_some(true)?,
                _ if ENDINGS.contains(last) => last == "arpa",
                _ if LOCAL.contains(&last) => true,
                _ => (port.is_some() || rest.starts_with('/') && rest.len() > 1 && domain.matches('.').count() > 1).then_some(true)?,
            }
        }
    };
    // Spaces after the host are fine (`example.com/my page`), but `node.com is down` was caught above.
    let secure = !local && port != Some("80");
    let url = Url::parse(&format!("{}://{authority}{rest}", if secure { "https" } else { "http" })).ok()?;
    Some(Go::To { url: url.into(), guessed: secure })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn go(text: &str) -> Go {
        read(text, &Engines::from(&Settings::default()))
    }
    fn url(text: &str) -> String {
        match go(text) {
            Go::To { url, .. } => url,
            other => panic!("{text} became {other:?}"),
        }
    }
    fn words(text: &str) -> String {
        match go(text) {
            Go::Search { words, .. } => words,
            other => panic!("{text} became {other:?}"),
        }
    }

    #[test]
    fn addresses() {
        for (typed, opens) in [
            ("example.com", "https://example.com/"),
            ("  Example.COM/Path?q=1#x ", "https://example.com/Path?q=1#x"),
            ("example.com:8443/a", "https://example.com:8443/a"),
            ("example.com:80", "http://example.com/"),
            ("example.com/my page", "https://example.com/my%20page"),
            ("example.com.", "https://example.com./"),
            ("http://example.com", "http://example.com/"),
            ("https:example.com", "https://example.com/"),
            ("HTTPS://example.com", "https://example.com/"),
            ("https://exam\nple.com/a", "https://example.com/a"),
            ("localhost", "http://localhost/"),
            ("localhost:3000/app", "http://localhost:3000/app"),
            ("app.localhost:3000", "http://app.localhost:3000/"),
            ("127.0.0.1", "http://127.0.0.1/"),
            ("192.168.1.1:8080/admin", "http://192.168.1.1:8080/admin"),
            ("[::1]:8080", "http://[::1]:8080/"),
            ("printer/", "http://printer/"),
            ("intranet:8080", "http://intranet:8080/"),
            ("nas.local", "http://nas.local/"),
            ("wiki.corp/page", "http://wiki.corp/page"),
            ("münchen.de", "https://xn--mnchen-3ya.de/"),
            ("例え.jp/道", "https://xn--r8jz45g.jp/%E9%81%93"),
            ("пример.рф", "https://xn--e1afmkfd.xn--p1ai/"),
            ("readme.md", "https://readme.md/"),
            ("vanta://settings/tabs", "vanta://settings/tabs"),
            ("about:blank", "about:blank"),
            ("mailto:a@b.com", "mailto:a@b.com"),
            ("steam://run/440", "steam://run/440"),
            ("view-source:example.com", "view-source:https://example.com/"),
            ("", "vanta://newtab"),
        ] {
            assert_eq!(url(typed), opens, "{typed}");
        }
    }

    #[test]
    fn files() {
        for (typed, opens) in [
            (r"C:\Users\me\a b.pdf", "file:///C:/Users/me/a%20b.pdf"),
            (r#""c:\100%\#1.txt""#, "file:///C:/100%25/%231.txt"),
            ("D:", "file:///D:/"),
            ("d:/music", "file:///D:/music"),
            (r"\\nas\share\x.txt", "file://nas/share/x.txt"),
            ("file:///C:/a.txt", "file:///C:/a.txt"),
        ] {
            assert_eq!(url(typed), opens, "{typed}");
        }
    }

    #[test]
    fn searches() {
        for typed in [
            "otters", "what is 3.5", "3.5", "2024", "1.2.3", "node.js", "main.cpp", "c++", "either/or", "and/or", "24/7",
            "me@example.com", "site:example.com otters", "define:otter", "node.com is down", "hello.", "e.g.", "...", "a..b",
            "example.com vs example.org", "10:30", "Re: lunch", "-x.com", "what's new?", "C: drive full", "999.1.1.1",
            "foo:bar", "TypeError: x is undefined", "error 404 /index", "!g", "\u{202e}moc.elgoog",
        ] {
            assert_eq!(words(typed), typed, "{typed}");
        }
        assert_eq!(words("? example.com"), "example.com", "a question mark always searches");
    }

    #[test]
    fn a_search_goes_to_the_engine_with_its_words_encoded() {
        let said = go("!yt cats & dogs+100%");
        let Go::Search { url, engine, words } = said else { panic!("{said:?}") };
        assert_eq!((engine.as_str(), words.as_str()), ("youtube", "cats & dogs+100%"));
        assert_eq!(url, "https://www.youtube.com/results?search_query=cats%20%26%20dogs%2B100%25");
        assert!(matches!(go("!w example.com"), Go::Search { .. }), "a keyword beats an address");
    }

    #[test]
    fn code_is_refused() {
        for typed in ["javascript:alert(1)", " JavaScript:void(0)", "java\nscript:x", "vbscript:x", "view-source:javascript:x"] {
            assert!(matches!(go(typed), Go::Refused(_)), "{typed}");
        }
        assert!(matches!(go("https://"), Go::Refused(_)));
    }

    #[test]
    fn only_a_guess_may_fall_back_to_http() {
        assert!(matches!(go("example.com"), Go::To { guessed: true, .. }));
        for typed in ["https://example.com", "http://example.com", "localhost", "example.com:80"] {
            assert!(matches!(go(typed), Go::To { guessed: false, .. }), "{typed}");
        }
    }

    /// Pasted text goes through here on the window's thread, which has 1 MB.
    #[test]
    fn source_of_source_of_source_is_nothing() {
        let small = std::thread::Builder::new().stack_size(256 << 10);
        let pasted = || {
            for typed in ["view-source:".repeat(100_000), "View-Source:".repeat(2) + "a.com"] {
                assert!(matches!(go(&typed), Go::Refused(_)));
                assert_eq!(crate::address::show(&typed).host, "");
            }
        };
        small.spawn(pasted).unwrap().join().unwrap();
    }

    #[test]
    fn what_is_typed_is_refused_without_repeating_it() {
        let Go::Refused(why) = go("https://me:Secret123@my bank/") else { panic!() };
        assert!(!why.contains("Secret123") && !why.contains("bank"), "the sentence may end up in errors.log: {why}");
    }

    #[test]
    fn there_is_an_end_to_what_is_read() {
        assert!(matches!(go(&format!("data:text/html,{}", "x".repeat(1 << 20))), Go::To { .. }));
        assert!(matches!(go(&"x".repeat(3 << 20)), Go::Refused(_)));
    }

    #[test]
    fn nothing_typed_can_break_it() {
        // Every pair and triple of the characters that mean something in an address.
        let parts = ["a", "é", ":", "/", "\\", ".", "@", "[", "]", "%", " ", "\"", "#", "?", "1", "!", "xn--", "\u{0}", "-"];
        for a in parts {
            for b in parts {
                for c in parts {
                    go(&format!("{a}{b}{c}"));
                    go(&format!("http:{a}{b}{c}"));
                    go(&format!("C:{a}{b}{c}"));
                }
            }
        }
    }
}

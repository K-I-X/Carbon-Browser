//! Fetching. curl does the sending: it keeps to `Retry-After`, to limits of size and time, and to https on every redirect.
use std::{
    path::Path,
    process::{Command, Stdio},
};

/// Everybody gets this one, which tells nothing about who builds the index.
const AGENT: &str = "open-index-builder/1.0 (automated; follows robots.txt)";
/// The Wikimedia Foundation's rules demand a contact. The owner agreed to this link, for these sites and for nobody else.
const AGENT_FOR_WIKIMEDIA: &str = "open-index-builder/1.0 (+https://github.com/K-I-X/Carbon-Browser)";
const WIKIMEDIA: [&str; 9] = [
    "wikipedia.org",
    "wiktionary.org",
    "wikivoyage.org",
    "wikinews.org",
    "www.wikidata.org",
    "query.wikidata.org",
    "commons.wikimedia.org",
    "upload.wikimedia.org",
    "dumps.wikimedia.org",
];

/// A front page or a list needs seconds, a dump minutes.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub megabytes: u32,
    pub seconds: u32,
    pub tries: u32,
}

pub const SMALL: Limits = Limits { megabytes: 2, seconds: 15, tries: 0 };
pub const USUAL: Limits = Limits { megabytes: 64, seconds: 120, tries: 4 };
pub const LARGE: Limits = Limits { megabytes: 4000, seconds: 1500, tries: 4 };

/// The host of an https address, without the name and port somebody could have put around it.
fn host(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://")?;
    let authority = &rest[..rest.find(['/', '?', '#', '\\']).unwrap_or(rest.len())];
    (!authority.is_empty() && !authority.contains(['@', ':'])).then_some(authority)
}

pub fn is_wikimedia(url: &str) -> bool {
    host(url).is_some_and(|host| WIKIMEDIA.iter().any(|w| host == *w || host.strip_suffix(w).is_some_and(|h| h.ends_with('.'))))
}

fn command(url: &str, limits: Limits, more: &[&str]) -> Command {
    let mut curl = Command::new("curl");
    let wikimedia = is_wikimedia(url);
    curl.args(["--silent", "--show-error", "--compressed", "--proto", "=https", "--proto-redir", "=https"]);
    curl.args(["--user-agent", if wikimedia { AGENT_FOR_WIKIMEDIA } else { AGENT }]);
    // A redirect would take the contact to somebody else, and Wikimedia's addresses for programs have none.
    if !wikimedia {
        curl.args(["--location", "--max-redirs", "5"]);
    }
    curl.args(["--max-time", &limits.seconds.to_string(), "--connect-timeout", "10"]);
    curl.args(["--max-filesize", &(u64::from(limits.megabytes) << 20).to_string()]);
    if limits.tries > 0 {
        curl.args(["--retry", &limits.tries.to_string(), "--retry-max-time", &limits.seconds.to_string()]);
    }
    // Named, so that options can still follow.
    curl.args(more).args(["--url", url]).stdin(Stdio::null());
    curl
}

/// What came back: the status, the address after redirects, and the content, which is never longer than the limit.
#[derive(Debug, Clone, Default)]
pub struct Got {
    pub status: u16,
    pub url: String,
    pub body: Vec<u8>,
}

/// Any status is an answer; an error means that there was none.
pub fn get(url: &str, limits: Limits, more: &[&str]) -> Result<Got, String> {
    // The line after the content has the status and the address, so no file is needed.
    let out = command(url, limits, more).args(["--write-out", "\n%{http_code} %{url_effective}"]).output();
    let out = out.map_err(|e| format!("curl doesn't run: {e}"))?;
    if !out.status.success() {
        return Err(format!("{url}: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let mut body = out.stdout;
    let at = body.iter().rposition(|b| *b == b'\n').ok_or("curl said nothing")?;
    let last = String::from_utf8_lossy(&body[at + 1..]).into_owned();
    body.truncate(at);
    if body.len() as u64 > u64::from(limits.megabytes) << 20 {
        return Err(format!("{url}: longer than {} MB", limits.megabytes));
    }
    let (status, url) = last.split_once(' ').ok_or("curl said no status")?;
    Ok(Got { status: status.parse().unwrap_or(0), url: url.to_string(), body })
}

/// Only the content, and only when there is one.
pub fn content(url: &str, limits: Limits, more: &[&str]) -> Result<Vec<u8>, String> {
    match get(url, limits, more)? {
        Got { status: 200, body, .. } => Ok(body),
        Got { status, .. } => Err(format!("{url}: answers {status}")),
    }
}

/// Fetches a large file unless it is still the one of `since`. When the one fetched was changed, as its server says it.
pub fn renew(url: &str, into: &Path, since: &str, limits: Limits) -> Result<Option<String>, String> {
    let mut curl = command(url, limits, &["--fail", "--write-out", "%{http_code} %header{last-modified}"]);
    if !since.is_empty() {
        curl.args(["--time-cond", since]);
    }
    let out = curl.arg("--output").arg(into).output().map_err(|e| format!("curl doesn't run: {e}"))?;
    if !out.status.success() {
        return Err(format!("{url}: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let said = String::from_utf8_lossy(&out.stdout);
    let (status, changed) = said.trim().split_once(' ').unwrap_or((said.trim(), ""));
    Ok((status == "200").then(|| changed.to_string()))
}

/// A program of this computer, for what it already does well. Its output, or what it complained about.
pub fn run(program: &str, arguments: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new(program).args(arguments).stdin(Stdio::null()).output().map_err(|e| format!("{program} doesn't run: {e}"))?;
    if !out.status.success() {
        return Err(format!("{program} {}: {}", arguments.first().unwrap_or(&""), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(out.stdout)
}

/// For a name inside an address.
pub fn encoded(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(url: &str) -> Vec<String> {
        command(url, USUAL, &[]).get_args().map(|a| a.to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn only_wikimedia_gets_the_contact_and_it_never_follows_a_redirect() {
        for url in ["https://ar.wikipedia.org/w/api.php", "https://commons.wikimedia.org/w/api.php?x=1", "https://dumps.wikimedia.org/", "https://query.wikidata.org/sparql"] {
            let sent = arguments(url);
            assert!(sent.iter().any(|a| a == AGENT_FOR_WIKIMEDIA) && !sent.iter().any(|a| a == "--location"), "{url}");
        }
        for url in [
            "https://wikipedia.org.evil.example/",
            "https://notwikipedia.org/",
            "https://evil.example/wikipedia.org",
            "https://evil.example?.wikipedia.org",
            "https://a@evil.example/.wikipedia.org",
            "https://ar.wikipedia.org@evil.example/",
            "https://evil.example\\.wikipedia.org/",
            "https://meta.wikimedia.org/",
            "https://dumps.wikimedia.your.org/",
            "https://qlever.cs.uni-freiburg.de/",
            "https://download.geofabrik.de/",
            "https://raw.githubusercontent.com/K-I-X/x",
        ] {
            let sent = arguments(url);
            assert!(sent.iter().any(|a| a == AGENT), "{url}");
            assert!(!sent.iter().any(|a| a.contains("github.com/")) && !AGENT.to_lowercase().contains("vanta"), "{url}");
        }
    }

    #[test]
    fn a_name_in_an_address_is_encoded() {
        assert_eq!(encoded("a b/ك&x"), "a%20b%2F%D9%83%26x");
    }
}

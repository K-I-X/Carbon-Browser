//! `!w otters` goes straight to another site's own search. The list is from Kagi's public one, see `shortcuts.tsv`; the
//! person's own come first.
use vanta_core::address::encode;

/// One on each line: name, other names, title, site, address with `%s`.
static ALL: &str = include_str!("shortcuts.tsv");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    /// Without the `!`.
    pub name: String,
    pub also: Vec<String>,
    pub title: String,
    pub site: String,
    /// `%s` stands for the words.
    pub url: String,
}

pub(crate) fn is_name(name: &str) -> bool {
    (1..=30).contains(&name.chars().count()) && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | '+')) && name.contains(char::is_alphanumeric)
}

fn lines() -> impl Iterator<Item = Shortcut> {
    ALL.lines().filter(|l| !l.starts_with('#')).filter_map(line)
}

fn line(line: &str) -> Option<Shortcut> {
    let mut parts = line.split('\t').map(String::from);
    let (name, also) = (parts.next()?, parts.next()?);
    let also = also.split(' ').filter(|a| !a.is_empty()).map(String::from).collect();
    Some(Shortcut { name, also, title: parts.next()?, site: parts.next()?, url: parts.next()? })
}

/// The shortcut with this name. Where two share a name, the one whose first name it is wins.
pub fn find(name: &str) -> Option<Shortcut> {
    let name = name.trim_start_matches('!').to_lowercase();
    let first = ALL.lines().find(|l| l.split('\t').next() == Some(&name));
    let first = first.or_else(|| ALL.lines().find(|l| l.split('\t').nth(1).is_some_and(|also| also.split(' ').any(|a| a == name))));
    line(first.filter(|_| is_name(&name))?)
}

/// The directory: shortcuts whose name, title or site has these words, best first.
pub fn search(text: &str, most: usize) -> Vec<Shortcut> {
    let text = crate::words::fold(text.trim().trim_start_matches('!'));
    let parts: Vec<&str> = text.split_whitespace().collect();
    let mut found: Vec<(u32, Shortcut)> = lines()
        .filter_map(|s| {
            let (title, site) = (crate::words::fold(&s.title), s.site.as_str());
            let fit = |p: &str| match () {
                _ if s.name == p => Some(0),
                _ if title == p => Some(1),
                _ if title.starts_with(p) => Some(2),
                _ if s.name.starts_with(p) || s.also.iter().any(|a| a == p) => Some(3),
                _ if title.contains(p) => Some(4),
                _ if site.contains(p) => Some(5),
                _ => None,
            };
            let all: Option<Vec<u32>> = parts.iter().map(|p| fit(p)).collect();
            Some((all?.iter().sum(), s))
        })
        .collect();
    found.sort_by_key(|(fit, s)| (*fit, s.title.len()));
    found.into_iter().take(most).map(|f| f.1).collect()
}

impl Shortcut {
    /// Where it goes. Without words, the front page of the site.
    pub fn go(&self, words: &str) -> String {
        match words.trim() {
            "" => format!("https://{}/", self.site),
            words => self.url.replace("%s", &encode(words)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_usual_ones_work() {
        for (name, goes) in [
            ("w", "https://wikipedia.org/w/index.php?search=sea%20otters"),
            ("yt", "https://www.youtube.com/results?search_query=sea%20otters"),
            ("gh", "https://github.com/search?q=sea%20otters"),
        ] {
            assert_eq!(find(name).unwrap().go("sea otters"), goes);
        }
        assert!(find("r").unwrap().go("x").starts_with("https://www.reddit.com/"));
        assert_eq!(find("!YOUTUBE").unwrap().name, "yt");
        assert_eq!(find("w").unwrap().go(" "), "https://wikipedia.org/");
        assert_eq!(find("no-such-thing"), None);
    }

    #[test]
    fn all_are_https_and_have_a_place_for_the_words() {
        let mut count = 0;
        for s in lines() {
            count += 1;
            assert!(s.url.starts_with("https://") && s.url.contains("%s") && is_name(&s.name), "{s:?}");
            let url = url_host(&s.go("a b"));
            assert!(url.is_some(), "{s:?}");
        }
        assert!(count > 5000);
    }

    fn url_host(url: &str) -> Option<String> {
        let host = vanta_core::address::show(url).host;
        (!host.is_empty() && host.contains('.')).then_some(host)
    }

    #[test]
    fn the_directory_is_searched_by_name_title_and_site() {
        assert_eq!(search("youtube", 1)[0].name, "yt");
        assert!(search("wikipedia arabic", 5).iter().chain(&search("ar.wikipedia", 5)).any(|s| s.site == "ar.wikipedia.org"));
        assert!(search("zzzzqq", 5).is_empty());
        assert_eq!(search("", 7).len(), 7);
    }
}

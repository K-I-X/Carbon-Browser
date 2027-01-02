//! Which filter lists there are, where they come from, and what has to happen to their text before the engine reads it.
use miniz_oxide::inflate::decompress_to_vec_with_limit;
use std::{borrow::Cow, collections::HashMap};

pub struct List {
    pub id: &'static str,
    pub title: &'static str,
    /// uBlock Origin's own lists may use its strongest scripts, those that set cookies, click or rewrite a site's answers.
    pub trusted: bool,
    /// Only when the person wants notices and pop-overs gone too.
    pub annoyances: bool,
    pub names: What,
    pub licence: &'static str,
    pub credit: &'static str,
    /// Tried in this order.
    pub addresses: &'static [&'static str],
}

/// What was stopped, as far as the list that names it is about one thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Ad,
    Tracker,
    /// Harmful sites, notices, the person's own rules, and where the list isn't known.
    Other,
}

const GPL: &str = "GPL-3.0-only";
const EASYLIST: &str = "GPL-3.0-or-later (or CC BY-SA 3.0 or later)";
const UBLOCK_AUTHORS: &str = "Raymond Hill and the uBlock Origin contributors, github.com/uBlockOrigin/uAssets";
const EASYLIST_AUTHORS: &str = "The EasyList authors (https://easylist.to/)";

/// The places uBlock Origin itself gives for its lists, and the repository they are published from.
macro_rules! from {
    ($path:literal) => {
        &[
            concat!("https://ublockorigin.github.io/uAssetsCDN/", $path),
            concat!("https://raw.githubusercontent.com/uBlockOrigin/uAssetsCDN/main/", $path),
            concat!("https://cdn.jsdelivr.net/gh/uBlockOrigin/uAssetsCDN@main/", $path),
        ]
    };
}

const fn ublock(id: &'static str, title: &'static str, addresses: &'static [&'static str]) -> List {
    List { id, title, trusted: true, annoyances: false, names: What::Ad, licence: GPL, credit: UBLOCK_AUTHORS, addresses }
}
const fn easylist(id: &'static str, title: &'static str, addresses: &'static [&'static str]) -> List {
    List { id, title, trusted: false, annoyances: false, names: What::Ad, licence: EASYLIST, credit: EASYLIST_AUTHORS, addresses }
}

pub const LISTS: &[List] = &[
    easylist("easylist", "EasyList", from!("thirdparties/easylist.txt")),
    List { names: What::Tracker, ..easylist("easyprivacy", "EasyPrivacy", from!("thirdparties/easyprivacy.txt")) },
    ublock("ublock-filters", "uBlock filters", from!("filters/filters.min.txt")),
    List { names: What::Other, ..ublock("ublock-badware", "uBlock filters: harmful sites", from!("filters/badware.min.txt")) },
    List { names: What::Tracker, ..ublock("ublock-privacy", "uBlock filters: privacy", from!("filters/privacy.min.txt")) },
    List { names: What::Other, ..ublock("ublock-unbreak", "uBlock filters: repairs", from!("filters/unbreak.min.txt")) },
    ublock(QUICK, "uBlock filters: quick fixes", from!("filters/quick-fixes.min.txt")),
    List {
        licence: "CC BY-SA 3.0",
        credit: "The Liste AR authors, github.com/easylist/listear",
        ..easylist("liste-ar", "Liste AR", &["https://raw.githubusercontent.com/easylist/listear/master/Liste_AR.txt"])
    },
    List { names: What::Other, annoyances: true, ..ublock("ublock-annoyances", "uBlock filters: annoyances", from!("filters/annoyances.min.txt")) },
    List { names: What::Other, annoyances: true, ..ublock("ublock-cookies", "uBlock filters: cookie notices", from!("filters/annoyances-cookies.txt")) },
    List { names: What::Other, annoyances: true, ..easylist("easylist-cookies", "EasyList: cookie notices", from!("thirdparties/easylist-cookies.txt")) },
    List { names: What::Other, annoyances: true, ..easylist("easylist-annoyances", "EasyList: other annoyances", from!("thirdparties/easylist-annoyances.txt")) },
    List { names: What::Other, annoyances: true, ..easylist("easylist-newsletters", "EasyList: newsletter notices", from!("thirdparties/easylist-newsletters.txt")) },
];

/// The repairs for YouTube and other sites that change from day to day.
pub(crate) const QUICK: &str = "ublock-quick-fixes";

const HOUR: u64 = 3600;

impl List {
    /// Seconds until it should be asked for again, by what it says itself.
    pub(crate) fn lasts(&self, text: &str) -> u64 {
        let says = head(text).find_map(|line| {
            let mut words = line.strip_prefix("! Expires:")?.split_whitespace();
            let number: u64 = words.next()?.parse().ok()?;
            Some(number.saturating_mul(if words.next()?.starts_with("hour") { HOUR } else { 24 * HOUR }))
        });
        let most = if self.id == QUICK { 5 * HOUR } else { 7 * 24 * HOUR };
        says.unwrap_or(4 * 24 * HOUR).clamp(4 * HOUR, most)
    }
}

/// The first lines, where a list says what it is.
pub(crate) fn head(text: &str) -> impl Iterator<Item = &str> {
    text.lines().take(30)
}

/// Lines that only say something to people.
pub(crate) fn rules(text: &str) -> impl Iterator<Item = &str> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('!') && !l.starts_with('[') && *l != "#" && !l.starts_with("# "))
}

/// The set inside the program, so a fresh VANTA blocks before it was ever connected.
pub(crate) fn first() -> HashMap<String, String> {
    unpack(include_bytes!("../res/lists.bin"))
}

/// A file of the program itself: `res/make.mjs` made it, and a test opens it.
#[allow(clippy::expect_used)]
pub(crate) fn unpack<T: serde::de::DeserializeOwned>(packed: &[u8]) -> T {
    let text = decompress_to_vec_with_limit(packed, 64 << 20).expect("a file inside the program is whole");
    serde_json::from_slice(&text).expect("a file inside the program is whole")
}

/// Takes out what a list says is meant for other programs. The engine doesn't know these lines and would load every branch.
pub(crate) fn meant_for_us(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    // For each open `!#if`: whether its lines count, and whether the lines around it do.
    let mut open: Vec<(bool, bool)> = vec![];
    for line in text.lines() {
        let counts = open.last().is_none_or(|(on, _)| *on);
        match line.trim_end().strip_prefix("!#") {
            Some(rest) if rest.starts_with("if ") => open.push((counts && holds(&rest[3..]), counts)),
            Some("else") => {
                if let Some((on, around)) = open.last_mut() {
                    *on = *around && !*on;
                }
            }
            Some("endif") => _ = open.pop(),
            _ if counts => {
                out.push_str(&in_the_engines_words(line));
                out.push('\n');
            }
            _ => {}
        }
    }
    out
}

/// uBlock Origin says some things in a way the engine doesn't know but could do.
pub(crate) fn in_the_engines_words(line: &str) -> Cow<'_, str> {
    if line.starts_with('!') {
        return line.into();
    }
    // Why a page is blocked, for people. Always the last option.
    let mut line = Cow::from(line.split_once(",reason=").or(line.split_once("$reason=")).map_or(line, |(rule, _)| rule));
    // Everywhere but there.
    if let Some((rule, rest)) = line.split_once("denyallow=").filter(|(rule, _)| rule.contains('$')) {
        let (sites, rest) = rest.split_at(rest.find(',').unwrap_or(rest.len()));
        line = format!("{rule}to=~{}{rest}", sites.replace('|', "|~")).into();
    }
    // The engine would also stop such an address when somebody opens it, and then say so in place of a rule that really means pages.
    if let Some(rule) = line.strip_prefix("||") {
        let (address, options) = rule.split_once('$').unwrap_or((rule, ""));
        if address.ends_with('^') && !options.split(',').any(|o| matches!(o, "popup" | "all") || o.starts_with("csp")) {
            line = format!("{line}{}", if options.is_empty() { NO_PAGE } else { NO_PAGE_TOO }).into();
        }
    }
    line
}

const NO_PAGE: &str = "$~popup";
const NO_PAGE_TOO: &str = ",~popup";

/// `@@*$ghide,domain=a.*`: for this kind of rule the engine doesn't see names with an open ending, but the start of an address says the same.
pub(crate) fn open_hides(text: &str) -> String {
    let lines = text.lines().filter_map(|l| l.strip_prefix("@@*$ghide,domain=").or(l.strip_prefix("@@*$generichide,domain=")));
    lines
        .flat_map(|sites| {
            let but: Vec<&str> = sites.split('|').filter(|s| s.starts_with('~')).collect();
            let but = if but.is_empty() { String::new() } else { format!(",domain={}", but.join("|")) };
            sites.split('|').filter(|s| !s.starts_with('~')).filter_map(|s| s.strip_suffix('*')).map(move |start| format!("@@||{start}$ghide{but}\n"))
        })
        .collect()
}

/// The rule as its list has it, as far as `in_the_engines_words` only added to it.
pub(crate) fn as_written(rule: &str) -> &str {
    rule.strip_suffix(NO_PAGE).or(rule.strip_suffix(NO_PAGE_TOO)).unwrap_or(rule)
}

/// `a && !b || (c)`, with the words uBlock Origin gives to what a program can do.
fn holds(test: &str) -> bool {
    fn any(rest: &mut &str, depth: u8) -> bool {
        let mut is = all(rest, depth);
        while let Some(after) = rest.trim_start().strip_prefix("||") {
            *rest = after;
            is |= all(rest, depth);
        }
        is
    }
    fn all(rest: &mut &str, depth: u8) -> bool {
        let mut is = one(rest, depth);
        while let Some(after) = rest.trim_start().strip_prefix("&&") {
            *rest = after;
            is &= one(rest, depth);
        }
        is
    }
    fn one(rest: &mut &str, depth: u8) -> bool {
        *rest = rest.trim_start();
        if depth == 0 {
            return false;
        }
        if let Some(after) = rest.strip_prefix('!') {
            *rest = after;
            return !one(rest, depth - 1);
        }
        if let Some(after) = rest.strip_prefix('(') {
            *rest = after;
            let is = any(rest, depth - 1);
            *rest = rest.trim_start().strip_prefix(')').unwrap_or(rest);
            return is;
        }
        let end = rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(rest.len());
        let (word, after) = rest.split_at(end);
        *rest = after;
        matches!(word, "ext_ublock" | "env_chromium" | "cap_user_stylesheet" | "true")
    }
    any(&mut &*test, 20)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_lines_for_a_program_like_this_one_stay() {
        let text = "a\n!#if env_firefox\nb\n!#if env_chromium\nc\n!#endif\n!#else\nd\n!#endif\n!#if !cap_html_filtering && (env_mobile || env_chromium)\ne\n!#endif\nf";
        assert_eq!(meant_for_us(text), "a\nd\ne\nf\n");
        assert_eq!(
            meant_for_us("*$script,3p,denyallow=a.com|b.com,domain=c.com\n||x^$doc,reason=\"bad, very\"\nx.com##a[href*=\"denyallow=\"]"),
            "*$script,3p,to=~a.com|~b.com,domain=c.com\n||x^$doc,~popup\nx.com##a[href*=\"denyallow=\"]\n"
        );
        // Broken ones end somewhere too.
        assert_eq!(meant_for_us("!#endif\n!#else\na\n!#if (((\nb\n!#if\nc"), "a\n");
        assert!(!holds(&"!".repeat(100_000)) && !holds(&"(".repeat(100_000)) && !holds(""));
    }

    #[test]
    fn a_list_says_itself_how_long_it_lasts() {
        let [easylist, quick] = ["easylist", QUICK].map(|id| LISTS.iter().find(|l| l.id == id).unwrap());
        for (text, hours) in [("! Expires: 6 days (update frequency)", 144), ("! Expires: 12 hours", 12), ("", 96), ("! Expires: 0 days", 4), ("! Expires: 99999999999999999 days", 168)] {
            assert_eq!(easylist.lasts(text), hours * HOUR, "{text}");
        }
        assert_eq!(quick.lasts("! Expires: 12 hours"), 5 * HOUR);
    }
}

//! The person's own rules: sites higher, lower or never, and lenses. A lens is a text with one rule on each line, read as
//! data. It understands Brave's Goggles format, so those can be brought along, and a simpler one of VANTA's own:
//!
//! ```text
//! ! name: Less noise
//! higher docs.rs
//! lower example.com/blog 3
//! never pinterest.com
//! /forum/$downrank=2,site=example.org
//! ```
use std::collections::{HashMap, HashSet};
use vanta_core::api::search::{Checked, Weighed};

const LONGEST: usize = 2_000_000;
const MOST_RULES: usize = 100_000;
const LONGEST_RULE: usize = 500;
/// Of `*` and of `^` in one rule.
const MOST_SIGNS: usize = 2;
const MOST_FAULTS: usize = 50;
/// Letters compared for one result at the most. A lens made to be slow stops here instead of holding up the page.
const BUDGET: usize = 2_000_000;
/// Nobody needs more of an address to tell what it is.
const LONGEST_TEXT: usize = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Boost(u8),
    Down(u8),
    Discard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Address,
    Title,
    /// What is shown of its text, which is also all that is known of an external result.
    Text,
}

#[derive(Debug, Clone)]
struct Rule {
    /// As it is written, for showing which one it was.
    text: String,
    line: u32,
    site: Option<String>,
    pattern: Option<Pattern>,
    target: Target,
    action: Action,
}

#[derive(Debug, Clone, PartialEq)]
struct Pattern {
    from_start: bool,
    to_end: bool,
    /// What stands between the `*`.
    pieces: Vec<Vec<u8>>,
}

#[derive(Debug, Clone, Default)]
pub struct Lens {
    pub name: String,
    pub about: String,
    pub author: String,
    pub licence: String,
    pub homepage: String,
    rules: Vec<Rule>,
    /// `$discard`, `$boost` or `$downrank` alone: for everything no other rule is about.
    rest: Option<Rule>,
    by_site: HashMap<String, Vec<usize>>,
    /// Rules for addresses by four letters that have to be in the address, so most of them are never looked at.
    by_part: HashMap<[u8; 4], Vec<usize>>,
    others: Vec<usize>,
}

/// What the rules say about a result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ruled {
    /// -10 to 10
    pub strength: i8,
    pub discard: bool,
    /// The rule as it is written and its line.
    pub rule: String,
    pub line: u32,
}

impl Lens {
    /// Reads a lens. Any fault refuses it whole: half of someone's rules can mean the opposite of all of them.
    pub fn read(text: &str) -> Result<Lens, Vec<(u32, String)>> {
        if text.len() > LONGEST {
            return Err(vec![(1, "A lens can have 2 MB at the most.".into())]);
        }
        let mut lens = Lens::default();
        let mut faults = vec![];
        for (n, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let (number, line) = (n as u32 + 1, line.trim());
            if line.is_empty() {
                continue;
            }
            if let Some(note) = line.strip_prefix('!') {
                if let Some((name, value)) = note.split_once(':') {
                    lens.say(name.trim(), value.trim());
                }
                continue;
            }
            match rule(line, number) {
                Ok(rule) if rule.site.is_some() || rule.pattern.is_some() => lens.rules.push(rule),
                Ok(_) if lens.rest.is_some() => faults.push((number, "Only one rule can be about everything else.".into())),
                Ok(rule) => lens.rest = Some(rule),
                Err(fault) => faults.push((number, fault)),
            }
            if lens.rules.len() > MOST_RULES {
                faults.push((number, "A lens can have 100,000 rules at the most.".into()));
            }
            if faults.len() >= MOST_FAULTS || lens.rules.len() > MOST_RULES {
                break;
            }
        }
        if lens.name.is_empty() {
            faults.push((1, "The lens needs a name: a line like “! name: My lens”.".into()));
        }
        if lens.rules() == 0 && faults.is_empty() {
            faults.push((1, "There is no rule in it yet.".into()));
        }
        if !faults.is_empty() {
            return Err(faults);
        }
        for (n, rule) in lens.rules.iter().enumerate() {
            let part = rule.pattern.as_ref().filter(|_| rule.target == Target::Address).and_then(Pattern::part);
            match (&rule.site, part) {
                (Some(site), _) => lens.by_site.entry(site.clone()).or_default().push(n),
                (None, Some(part)) => lens.by_part.entry(part).or_default().push(n),
                (None, None) => lens.others.push(n),
            }
        }
        Ok(lens)
    }

    fn say(&mut self, name: &str, value: &str) {
        let value: String = value.chars().filter(|c| !c.is_control()).take(300).collect();
        let field = match name.to_lowercase().as_str() {
            "name" => &mut self.name,
            "description" | "about" => &mut self.about,
            "author" => &mut self.author,
            "license" | "licence" => &mut self.licence,
            "homepage" => &mut self.homepage,
            _ => return,
        };
        // The first one counts: a later comment with a colon changes nothing.
        if field.is_empty() {
            *field = value;
        }
    }

    /// Its rules alone, in the language of Goggles.
    fn goggle(&self) -> String {
        let rule = |rule: &Rule| {
            let pattern = rule.pattern.as_ref().map(|p| {
                let pieces: Vec<_> = p.pieces.iter().map(|b| String::from_utf8_lossy(b)).collect();
                format!("{}{}{}", if p.from_start { "|" } else { "" }, pieces.join("*"), if p.to_end { "|" } else { "" })
            });
            let action = match rule.action {
                Action::Boost(n) => format!("boost={n}"),
                Action::Down(n) => format!("downrank={n}"),
                Action::Discard => "discard".into(),
            };
            let target = match rule.target {
                Target::Address => "",
                Target::Title => ",intitle",
                Target::Text => ",indescription",
            };
            let site = rule.site.as_ref().map(|s| format!(",site={s}")).unwrap_or_default();
            format!("{}${action}{target}{site}", pattern.unwrap_or_default())
        };
        self.rules.iter().chain(&self.rest).take(500).map(rule).collect::<Vec<_>>().join("\n")
    }

    pub fn rules(&self) -> u32 {
        self.rules.len() as u32 + u32::from(self.rest.is_some())
    }

    /// The one rule that counts for a result: leaving out comes before lifting, and that before lowering. Of several that lift
    /// the strongest counts, of several that lower the weakest, as in Goggles.
    pub fn judge(&self, url: &str, title: &str, text: &str) -> Option<Ruled> {
        let low = |t: &str| crate::index::cut(t, LONGEST_TEXT).to_lowercase().into_bytes();
        let address = low(url);
        let (title, text) = (low(title), low(text));
        let host = crate::index::site_and_path(url).0;
        let mut ask: Vec<usize> = self.others.clone();
        let mut rest = host.split(':').next();
        while let Some(site) = rest {
            ask.extend(self.by_site.get(site).into_iter().flatten());
            rest = site.split_once('.').map(|(_, r)| r);
        }
        if !self.by_part.is_empty() {
            let parts: HashSet<&[u8]> = address.windows(4).collect();
            ask.extend(parts.into_iter().filter_map(|p| self.by_part.get(p)).flatten());
        }
        ask.sort_unstable();
        let mut budget = BUDGET;
        let rank = |action: Action| match action {
            Action::Discard => 100,
            Action::Boost(n) => 50 + i32::from(n),
            Action::Down(n) => 20 - i32::from(n),
        };
        let mut best: Option<&Rule> = None;
        for rule in ask.into_iter().map(|n| &self.rules[n]) {
            if budget == 0 {
                break;
            }
            if best.is_some_and(|b| rank(b.action) >= rank(rule.action)) {
                continue;
            }
            let on = match rule.target {
                Target::Address => &address,
                Target::Title => &title,
                Target::Text => &text,
            };
            if rule.pattern.as_ref().is_none_or(|p| p.matches(on, &mut budget)) {
                best = Some(rule);
            }
        }
        let rule = best.or(self.rest.as_ref())?;
        let strength = match rule.action {
            Action::Boost(n) => n as i8,
            Action::Down(n) => -(n as i8),
            Action::Discard => 0,
        };
        Some(Ruled { strength, discard: rule.action == Action::Discard, rule: rule.text.clone(), line: rule.line })
    }
}

/// For the page that edits a lens: its name, how many rules, and every fault with its line.
pub fn check(text: &str) -> Checked {
    match Lens::read(text) {
        Ok(lens) => Checked { rules: lens.rules(), name: lens.name, about: lens.about, faults: vec![] },
        Err(faults) => Checked { faults, ..Checked::default() },
    }
}

fn rule(line: &str, number: u32) -> Result<Rule, String> {
    if line.len() > LONGEST_RULE {
        return Err("A rule can have 500 letters at the most.".into());
    }
    if let Some(rule) = simple(line, number)? {
        return Ok(rule);
    }
    let (pattern, options) = match line.rfind('$') {
        Some(at) => (&line[..at], &line[at + 1..]),
        None => (line, ""),
    };
    let (mut action, mut target, mut site) = (None, Target::Address, None);
    let mut said: Vec<&str> = vec![];
    for option in options.split(',').map(str::trim).filter(|o| !o.is_empty()) {
        let (name, value) = option.split_once('=').map_or((option, None), |(n, v)| (n.trim(), Some(v.trim())));
        if said.contains(&name) {
            return Err(format!("“{name}” stands twice in this rule."));
        }
        said.push(name);
        let strength = || match value.map_or(Ok(1), str::parse::<u8>) {
            Ok(n) if (1..=10).contains(&n) => Ok(n),
            _ => Err(format!("“{option}” needs a whole number from 1 to 10.")),
        };
        let new = match name {
            "boost" => Some(Action::Boost(strength()?)),
            "downrank" => Some(Action::Down(strength()?)),
            "discard" if value.is_none() => Some(Action::Discard),
            "site" => {
                site = Some(host(value.unwrap_or_default())?);
                None
            }
            "inurl" => {
                target = Target::Address;
                None
            }
            "intitle" => {
                target = Target::Title;
                None
            }
            // Brave names it in its guide too, but says that it isn't built.
            "incontent" => return Err("A rule can look at the address, the title or the snippet of a page, not at all of its text.".into()),
            "indescription" => {
                target = Target::Text;
                None
            }
            _ => return Err(format!("“{option}” isn't something a rule can say.")),
        };
        if new.is_some() && action.replace(new).is_some() {
            return Err("A rule can lift, lower or leave out, only one of them.".into());
        }
    }
    let pattern = pattern.trim();
    if pattern.is_empty() && site.is_none() && (action.is_none() || said.len() > 1) {
        return Err("The rule doesn't say which pages it is for.".into());
    }
    let action = action.flatten().unwrap_or(Action::Boost(1));
    let pattern = if pattern.is_empty() { None } else { Some(Pattern::read(pattern)?) };
    Ok(Rule { text: line.into(), line: number, site, pattern, target, action })
}

/// `higher docs.rs 3`, `lower example.com/blog`, `never example.org`
fn simple(line: &str, number: u32) -> Result<Option<Rule>, String> {
    let mut parts = line.split_whitespace();
    let (word, place, strength, end) = (parts.next().unwrap_or_default().to_lowercase(), parts.next(), parts.next(), parts.next());
    if !matches!(word.as_str(), "higher" | "lower" | "never") || line.contains('$') || end.is_some() {
        return Ok(None);
    }
    let Some(place) = place else { return Err(format!("Say which site after “{word}”.")) };
    let strength = match strength.map_or(Ok(2), str::parse::<u8>) {
        Ok(n) if (1..=10).contains(&n) => n,
        _ => return Err("How strongly is a whole number from 1 to 10.".into()),
    };
    let place = place.split_once("://").map_or(place, |p| p.1);
    let (site, path) = place.find('/').map_or((place, ""), |at| place.split_at(at));
    let action = match word.as_str() {
        "higher" => Action::Boost(strength),
        "lower" => Action::Down(strength),
        _ => Action::Discard,
    };
    let pattern = if path.len() > 1 { Some(Pattern::read(path)?) } else { None };
    Ok(Some(Rule { text: line.into(), line: number, site: Some(host(site)?), pattern, target: Target::Address, action }))
}

fn host(text: &str) -> Result<String, String> {
    let host = text.trim().to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let good = !host.is_empty() && host.len() <= 253 && !host.contains(['/', ':', '*', '@', '?', ' ']) && host.split('.').all(|l| !l.is_empty());
    // Names in other alphabets as the addresses have them.
    let (ascii, _) = crate::index::site_and_path(&format!("https://{host}"));
    if good && !ascii.contains("://") { Ok(ascii) } else { Err(format!("“{text}” isn't the name of a site, like example.com.")) }
}

impl Pattern {
    fn read(text: &str) -> Result<Pattern, String> {
        for sign in ['*', '^'] {
            if text.matches(sign).count() > MOST_SIGNS {
                return Err(format!("A rule can have “{sign}” twice at the most."));
            }
        }
        let text = text.to_lowercase();
        let (from_start, text) = text.strip_prefix('|').map_or((false, text.as_str()), |t| (true, t));
        let (to_end, text) = text.strip_suffix('|').map_or((false, text), |t| (true, t));
        if text.is_empty() {
            return Err("The rule doesn't say which pages it is for.".into());
        }
        Ok(Pattern { from_start, to_end, pieces: text.split('*').map(|p| p.as_bytes().to_vec()).collect() })
    }

    /// Four letters that are in everything it matches.
    fn part(&self) -> Option<[u8; 4]> {
        // Later letters tell more: addresses all begin alike.
        self.pieces.iter().flat_map(|p| p.windows(4)).rfind(|w| !w.contains(&b'^')).and_then(|w| w.try_into().ok())
    }

    fn matches(&self, text: &[u8], budget: &mut usize) -> bool {
        let mut at = 0;
        let last = self.pieces.len() - 1;
        for (n, piece) in self.pieces.iter().enumerate() {
            let (fixed, ends) = (n == 0 && self.from_start, n == last && self.to_end);
            // The earliest place leaves the most room for the pieces after it, so nothing has to be tried twice.
            let end = (at..=if fixed { at } else { text.len() }).find_map(|from| {
                let end = piece_at(piece, text, from, budget)?;
                (!ends || end == text.len()).then_some(end)
            });
            match end {
                Some(end) => at = end,
                None => return false,
            }
        }
        true
    }
}

/// Where a piece that begins at `from` ends. `^` is a sign that divides an address, or its end.
fn piece_at(piece: &[u8], text: &[u8], from: usize, budget: &mut usize) -> Option<usize> {
    let mut at = from;
    for &p in piece {
        *budget = budget.checked_sub(1)?;
        match text.get(at) {
            Some(&c) if p == b'^' && !(c.is_ascii_alphanumeric() || c >= 0x80 || matches!(c, b'_' | b'.' | b'%' | b'-')) => at += 1,
            Some(&c) if p != b'^' && p == c => at += 1,
            None if p == b'^' => {}
            _ => return None,
        }
    }
    Some(at)
}

/// Everything that is the person's own about the order.
#[derive(Debug, Clone, Default)]
pub struct Rules {
    weights: HashMap<String, i8>,
    hidden: HashSet<String>,
    pub lens: Option<Lens>,
}

impl Rules {
    pub fn new(weighed: &[Weighed], hidden: &[String], lens: Option<Lens>) -> Rules {
        let plain = |site: &str| site.trim().to_lowercase().trim_start_matches("www.").to_string();
        Rules {
            weights: weighed.iter().map(|w| (plain(&w.domain), w.weight.clamp(-2, 2))).collect(),
            hidden: hidden.iter().map(|h| plain(h)).collect(),
            lens,
        }
    }

    /// The sites and the lens as rules another engine reads (Goggles), for one that keeps its own order. They go into an address,
    /// so there is an end to them; a lens that is longer stays out, because half of one can mean the opposite.
    pub fn goggles(&self) -> Vec<String> {
        const MOST: usize = 2000;
        let mut sites: Vec<String> = self.hidden.iter().map(|site| format!("$discard,site={site}")).collect();
        sites.sort();
        let mut weighed: Vec<(&String, i8)> = self.weights.iter().map(|(site, weight)| (site, *weight)).filter(|w| w.1 != 0).collect();
        weighed.sort_by_key(|w| (-w.1.abs(), w.0));
        sites.extend(weighed.iter().map(|(site, weight)| format!("${}={},site={site}", if *weight > 0 { "boost" } else { "downrank" }, weight.unsigned_abs() * 2)));
        let mut length = 0;
        sites.retain(|rule| {
            length += rule.len() + 1;
            length <= MOST
        });
        let lens = self.lens.as_ref().map(Lens::goggle).filter(|l| l.len() <= MOST);
        [Some(sites.join("\n")), lens].into_iter().flatten().filter(|g| !g.is_empty()).collect()
    }

    /// The nearest one that is set: `docs.example.com` before `example.com`.
    pub fn weight(&self, host: &str) -> i8 {
        above(host).find_map(|h| self.weights.get(h)).copied().unwrap_or(0)
    }

    pub fn hides(&self, host: &str) -> bool {
        !self.hidden.is_empty() && above(host).any(|h| self.hidden.contains(h))
    }

    pub fn judge(&self, url: &str, title: &str, text: &str) -> Option<Ruled> {
        self.lens.as_ref()?.judge(url, title, text)
    }
}

fn above(host: &str) -> impl Iterator<Item = &str> {
    let host = host.split(':').next().unwrap_or_default();
    std::iter::successors(Some(host).filter(|h| !h.is_empty()), |h| h.split_once('.').map(|(_, rest)| rest))
}

/// The person's weights and hidden sites as a lens, to keep or to give to someone.
pub fn export(name: &str, weighed: &[Weighed], hidden: &[String]) -> String {
    let mut out = format!("! name: {}\n! description: Sites shown higher, lower or never\n\n", name.replace(['\n', '\r'], " "));
    for w in weighed.iter().filter(|w| w.weight != 0) {
        let word = if w.weight > 0 { "higher" } else { "lower" };
        out += &format!("{word} {} {}\n", w.domain, w.weight.unsigned_abs() * 2);
    }
    hidden.iter().for_each(|h| out += &format!("never {h}\n"));
    out
}

/// Lenses that come with VANTA: id and text. Nobody follows them until they choose to.
pub const OFFERED: &[(&str, &str)] = &[
    ("vanta-kuwait", include_str!("lenses/kuwait.txt")),
    ("vanta-code", include_str!("lenses/code.txt")),
    ("vanta-people", include_str!("lenses/people.txt")),
    ("vanta-quiet", include_str!("lenses/quiet.txt")),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn lens(rules: &str) -> Lens {
        Lens::read(&format!("! name: Test\n{rules}")).unwrap_or_else(|e| panic!("{rules}: {e:?}"))
    }

    fn on(rules: &str, url: &str) -> Option<i32> {
        lens(rules).judge(url, "", "").map(|r| if r.discard { -99 } else { i32::from(r.strength) })
    }

    #[test]
    fn patterns_as_the_goggles_guide_explains_them() {
        for (pattern, url, fits) in [
            ("/this/is/a/pattern", "https://a.org/x/this/is/a/pattern/y", true),
            ("/this/is/*/pattern", "https://a.org/this/is/b/c/pattern", true),
            ("/this/is/*/pattern", "https://a.org/this/is/pattern", false),
            ("|https://example.org^", "https://example.org", true),
            ("|https://example.org^", "https://example.org/", true),
            ("|https://example.org^", "https://example.org/path", true),
            ("|https://example.org^", "https://example.org.ac", false),
            ("/foo.js^", "https://example.org/foo.js", true),
            ("/foo.js^", "https://example.org/foo.js?param=42", true),
            ("/foo.js^", "https://example.org/foo.js/", true),
            ("/foo.js^", "https://example.org/foo.jsx", false),
            ("|https://en.", "https://en.wikipedia.org/", true),
            ("|https://en.", "https://x.org/https://en.", false),
            ("/some/path.html|", "https://a.org/some/path.html", true),
            ("/some/path.html|", "https://a.org/some/path.html?x", false),
            ("/a|", "https://x.org/a/a", true),
            ("|https://brave.com|", "https://brave.com", true),
            ("|https://brave.com|", "https://brave.com/x", false),
            ("a*b*c", "https://x.org/a-b-c", true),
            ("*", "https://x.org/", true),
            ("/R/Brave/", "https://x.org/r/brave/1", true),
        ] {
            assert_eq!(on(pattern, url).is_some(), fits, "{pattern} on {url}");
        }
    }

    #[test]
    fn actions_sites_and_conflicts() {
        for (rules, url, is) in [
            ("/r/$boost=3", "https://a.org/r/", Some(3)),
            ("/r/$downrank", "https://a.org/r/", Some(-1)),
            ("$discard,site=spam.com", "https://www.sub.spam.com/", Some(-99)),
            ("$discard,site=spam.com", "https://notspam.com/", None),
            ("$site=rs", "https://docs.rs/", Some(1)),
            ("/blog/$site=brave.com", "https://brave.com/blog/x", Some(1)),
            ("/blog/$site=brave.com", "https://other.com/blog/x", None),
            ("/a$boost=2\n/a$boost=5\n/a$downrank=9", "https://x.org/a", Some(5)),
            ("/a$downrank=2\n/a$downrank=7", "https://x.org/a", Some(-2)),
            ("/a$boost=10\n/a$discard", "https://x.org/a", Some(-99)),
            ("$discard\n$boost=2,site=good.org", "https://good.org/", Some(2)),
            ("$discard\n$boost=2,site=good.org", "https://bad.org/", Some(-99)),
            ("$downrank=3\n/x/$boost", "https://a.org/y", Some(-3)),
            ("$downrank=3\n/x/$boost", "https://a.org/x/", Some(1)),
            ("$boost=4", "https://a.org/y", Some(4)),
            ("price$10$boost=2", "https://x.org/price$10", Some(2)),
            ("higher docs.rs", "https://docs.rs/serde", Some(2)),
            ("lower example.com/blog 3", "https://example.com/blog/1", Some(-3)),
            ("lower example.com/blog 3", "https://example.com/about", None),
            ("Never https://www.pinterest.com/", "https://pinterest.com/pin/1", Some(-99)),
        ] {
            assert_eq!(on(rules, url), is, "{rules} on {url}");
        }
        let both = lens("web3$intitle,downrank=4\nhigher education$intitle,boost=3\nsecret$indescription,discard");
        assert_eq!(both.judge("https://x.org", "All about Web3", "").unwrap().strength, -4);
        assert_eq!(both.judge("https://x.org", "Higher education", "").unwrap().rule, "higher education$intitle,boost=3");
        assert!(both.judge("https://x.org", "", "a SECRET thing").unwrap().discard);
        assert_eq!(both.judge("https://x.org", "", ""), None);
    }

    #[test]
    fn faults_are_named_with_their_line() {
        let faults = |text: &str| Lens::read(text).unwrap_err();
        for (rule, says) in [
            ("/a$boost=11", "1 to 10"),
            ("/a$boost=x", "1 to 10"),
            ("/a$fly", "fly"),
            ("/a$boost,discard", "only one"),
            ("*a*b*", "twice"),
            ("^a^b^", "twice"),
            ("$intitle", "which pages"),
            ("$intitle,boost", "which pages"),
            ("/a$site=a.org,site=b.org", "twice"),
            ("/a$incontent", "not at all of its text"),
            ("$boost\n$discard", "everything else"),
            ("||", "which pages"),
            ("$site=a/b", "name of a site"),
            ("$site=", "name of a site"),
            ("higher", "which site"),
            ("higher a.org 11", "1 to 10"),
            (&"x".repeat(501), "500"),
        ] {
            let found = faults(&format!("! name: T\n\n{rule}"));
            assert!(found.len() == 1 && found[0].0 == 2 + rule.lines().count() as u32 && found[0].1.contains(says), "{rule}: {found:?}");
        }
        assert!(faults("/a").iter().any(|f| f.1.contains("name")));
        assert!(faults("! name: T").iter().any(|f| f.1.contains("no rule")));
        assert_eq!(faults(&"?$x\n".repeat(200)).len(), MOST_FAULTS + 1);
        assert!(faults(&format!("! name: T\n{}", "/a\n".repeat(MOST_RULES + 1)))[0].1.contains("100,000"));
        let headed = lens("! author: me\n! homepage: https://a.org\n! whatever: this is a comment\n/a");
        assert_eq!((headed.author.as_str(), headed.homepage.as_str(), headed.rules()), ("me", "https://a.org", 1));
        assert!(faults(&"x".repeat(LONGEST + 1))[0].1.contains("2 MB"));
        assert_eq!(check("! name: My lens\n! description: d\n/a\n$discard"), Checked { name: "My lens".into(), about: "d".into(), rules: 2, faults: vec![] });
    }

    #[test]
    fn a_lens_made_to_be_slow_stays_fast() {
        let slow: String = (0..75_000).map(|n| format!("aaaa*aaaaaaa{}b$intitle\n", "a".repeat(n % 9))).collect();
        let lens = lens(&slow);
        let title = "a".repeat(5000);
        let start = std::time::Instant::now();
        for _ in 0..20 {
            lens.judge("https://x.org", &title, "");
        }
        assert!(start.elapsed().as_secs() < 6, "{:?}", start.elapsed());
    }

    #[test]
    fn nothing_in_a_lens_or_an_address_can_break_it() {
        let parts = ["|", "*", "^", "$", ",", "=", "site=", "boost", "discard", "a", "é", "ال", " ", "!", "higher ", ".", "\u{0}", "99"];
        for a in parts {
            for b in parts {
                for c in parts {
                    for d in parts {
                        if let Ok(lens) = Lens::read(&format!("! name: x\n{a}{b}{c}{d}\n{d}{c}")) {
                            lens.judge(&format!("https://{a}{b}/{c}{d}"), d, c);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_persons_sites() {
        let weighed = [Weighed { domain: "example.com".into(), weight: -2 }, Weighed { domain: "docs.example.com".into(), weight: 2 }];
        let rules = Rules::new(&weighed, &["WWW.Spam.org".into()], None);
        assert_eq!((rules.weight("docs.example.com"), rules.weight("a.example.com"), rules.weight("other.com")), (2, -2, 0));
        assert!(rules.hides("x.spam.org") && !rules.hides("notspam.org") && !rules.hides(""));
        let again = Lens::read(&export("Mine\n$discard", &weighed, &["spam.org".into()])).unwrap();
        assert_eq!(again.judge("https://docs.example.com/", "", "").unwrap().strength, 4);
        assert!(again.judge("https://spam.org/", "", "").unwrap().discard);
        assert_eq!(again.judge("https://other.com/", "", ""), None);
    }

    #[test]
    fn the_lenses_that_come_with_vanta_have_no_faults() {
        for (id, text) in OFFERED {
            let lens = Lens::read(text).unwrap_or_else(|e| panic!("{id} {e:?}"));
            assert!(!lens.about.is_empty() && lens.rules() > 3, "{id}");
        }
    }
}

//! One for everything a window kind shares: the ordinary windows have one together, each Ghost window has its own, and with it go the
//! counts and the sites it was switched off for.
use crate::{
    lists::What,
    page::{self, Look},
    rules::{Answer, Ask, Kind, Level, Rules, Why, web},
};
use adblock::url_parser::parse_url;
use serde::Serialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    sync::Arc,
};
use url::Url;

pub struct Guard {
    rules: Arc<Rules>,
    pub level: Level,
    off: Vec<String>,
    counts: HashMap<String, Count>,
    /// Since this began, or since the numbers `resume` was given began.
    total: Total,
    /// The general rules that don't count on the pages shown last, by address: a rule can be for one part of a site.
    except: VecDeque<(String, bool, HashSet<String>)>,
}

/// What was stopped. Never what was only asked about. `other` has harmful sites, the person's own rules, and what no list calls an ad or a tracker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Total {
    pub ads: u64,
    pub trackers: u64,
    pub other: u64,
}

/// The same for the page in one tab, with the computers it was stopped from reaching.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Count {
    #[serde(flatten)]
    pub total: Total,
    pub hosts: BTreeMap<String, u32>,
}

/// A page can make up as many names as it likes.
const MOST_HOSTS: usize = 300;

impl Guard {
    /// `off` are the sites blocking is switched off for.
    pub fn new(rules: Arc<Rules>, level: Level, off: &[String]) -> Guard {
        let mut guard = Guard { rules, level, off: vec![], counts: HashMap::new(), total: Total::default(), except: VecDeque::new() };
        guard.switch_off(off);
        guard
    }

    pub fn rules(&self) -> &Arc<Rules> {
        &self.rules
    }

    /// Lists were renewed or the person's own rules changed.
    pub fn renew(&mut self, rules: Arc<Rules>) {
        self.rules = rules;
        self.except.clear();
    }

    /// The sites without blocking, as the settings have them. `example.com` is its subdomains too.
    pub fn switch_off(&mut self, sites: &[String]) {
        self.off = sites.iter().filter_map(|s| site(s)).collect();
    }

    /// Whether nothing is blocked on this page.
    pub fn is_off(&self, page: &str) -> bool {
        let Some(page) = web(page).filter(|_| self.level != Level::Off).and_then(|p| Url::parse(p).ok()) else { return self.level == Level::Off };
        let host = page.host_str().unwrap_or_default().trim_end_matches('.');
        self.off.iter().any(|off| host.strip_suffix(off.as_str()).is_some_and(|sub| sub.is_empty() || sub.ends_with('.')))
    }

    pub fn ask(&self, ask: &Ask) -> Answer {
        let page = if ask.kind == Kind::Page { ask.url } else { ask.page };
        if self.is_off(page) { Answer::Allow } else { self.rules.ask(self.level, ask) }
    }

    /// Say this when the engine has taken the answer, and only then.
    pub fn stopped(&mut self, tab: &str, url: &str, why: &Why) {
        let count = self.counts.entry(tab.into()).or_default();
        for total in [&mut self.total, &mut count.total] {
            *match why.what {
                What::Ad => &mut total.ads,
                What::Tracker => &mut total.trackers,
                What::Other => &mut total.other,
            } += 1;
        }
        if let Some(host) = Url::parse(url).ok().as_ref().and_then(Url::host_str)
            && (count.hosts.len() < MOST_HOSTS || count.hosts.contains_key(host))
        {
            *count.hosts.entry(host.into()).or_default() += 1;
        }
    }

    /// A new page began in this tab, or the tab is gone.
    pub fn forget(&mut self, tab: &str) {
        self.counts.remove(tab);
    }

    pub fn count(&self, tab: &str) -> Count {
        self.counts.get(tab).cloned().unwrap_or_default()
    }

    pub fn total(&self) -> Total {
        self.total
    }

    /// Goes on counting from what an earlier run had. Not for Ghost windows.
    pub fn resume(&mut self, total: Total) {
        self.total = total;
    }

    /// Answers a message of `watch.js`, to be posted back to the frame it came from. `page` is the tab's address, `frame` that of the
    /// document that wrote, both as the engine gives them.
    pub fn answer(&mut self, page: &str, frame: &str, look: Look) -> Option<Value> {
        if self.is_off(page) {
            return None;
        }
        // A frame without an address of its own belongs to the page around it.
        let url = web(frame).or(web(page))?;
        let (start, classes, ids, looks) = look.take();
        let known = self.except.iter().position(|(u, ..)| u == url);
        if start || known.is_none() {
            let mut rules = self.rules.page(url);
            if let Some(at) = known {
                self.except.remove(at);
            }
            self.except.push_back((url.into(), rules.generichide, std::mem::take(&mut rules.exceptions)));
            if self.except.len() > 50 {
                self.except.pop_front();
            }
            if start {
                return Some(page::begin(rules));
            }
        }
        let (_, hide_nothing_general, except) = self.except.get(known.unwrap_or(self.except.len() - 1))?;
        let more = if *hide_nothing_general { vec![] } else { self.rules.later(&classes, &ids, except) };
        let blocked = |kind: &str, url: &str| {
            let kind = if kind == "frame" { Kind::Frame } else { Kind::Image };
            self.ask(&Ask { url, page, frame: Some(frame), kind, method: "GET" }) != Answer::Allow
        };
        let gone = looks.iter().filter(|l| blocked(&l.kind, &l.url)).map(|l| l.number).collect();
        page::more(more, gone)
    }
}

/// The host in what a person wrote, without the `www.` in front of a site's name.
fn site(text: &str) -> Option<String> {
    let url = Url::parse(text.trim()).ok().filter(Url::has_host).or_else(|| Url::parse(&format!("https://{}", text.trim())).ok())?;
    let host = url.host_str()?.trim_end_matches('.');
    // `www.com` is the name itself.
    let whole = parse_url(url.as_str()).is_none_or(|u| u.domain() == host);
    Some(host.strip_prefix("www.").filter(|_| !whole).unwrap_or(host).to_string())
}

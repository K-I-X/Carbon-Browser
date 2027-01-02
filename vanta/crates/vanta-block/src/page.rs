//! What goes into a page: the scripts that have to run before its own, and the answers to `watch.js`, which runs in every page.
use crate::{Guard, rules::web};
use adblock::cosmetic_filter_cache::{ProceduralOrActionFilter, UrlSpecificResources};
use serde::Deserialize;
use serde_json::{Value, json};
use url::Url;

/// Put into every view when it is made, after the program's own `page.js`. Never changes.
pub const WATCH: &str = include_str!("watch.js");

/// These are in every view from the start, because for a link the engine doesn't promise to wait for a script. YouTube has its
/// ads in the first answer, so a script that comes late is no use.
const ALWAYS: &[&str] = &["www.youtube.com", "m.youtube.com", "music.youtube.com", "www.youtube-nocookie.com"];
/// How many other sites' scripts stay in a view; every frame on the page is handed all of them.
const MOST: usize = 24;

/// Which scripts a view has. One for each view.
#[derive(Default)]
pub struct Scripts {
    /// The sites, the newest last.
    have: Vec<String>,
    mark: String,
}

/// To do in this order, and for a page that VANTA opens itself to wait for before it is opened.
#[derive(Debug, PartialEq)]
pub enum Step {
    /// `RemoveScriptToExecuteOnDocumentCreated`, with the id it got for this site.
    Take { site: String },
    /// `AddScriptToExecuteOnDocumentCreated`; keep the id for this site.
    Put { site: String, script: String },
}

impl Scripts {
    /// What has to change before `page` opens, or `frame` in it. `""` for a view that shows nothing yet.
    pub fn before(&mut self, guard: &Guard, page: &str, frame: Option<&str>) -> Vec<Step> {
        let off = guard.is_off(page);
        let mark = if off { "off" } else { &guard.rules().mark };
        let mut steps = vec![];
        if self.mark != mark {
            steps.extend(self.have.drain(..).map(|site| Step::Take { site }));
            self.mark = mark.into();
        }
        if off {
            return steps;
        }
        let site = frame.and_then(web).or(web(page)).and_then(host);
        for site in ALWAYS.iter().map(|s| s.to_string()).chain(site) {
            if let Some(at) = self.have.iter().position(|h| *h == site) {
                let site = self.have.remove(at);
                self.have.push(site);
            } else if let Some(script) = early(guard, &site) {
                self.have.push(site.clone());
                steps.push(Step::Put { site, script });
            }
        }
        while self.have.len() > MOST + ALWAYS.len() {
            let Some(at) = self.have.iter().position(|h| !ALWAYS.contains(&h.as_str())) else { break };
            steps.insert(0, Step::Take { site: self.have.remove(at) });
        }
        steps
    }
}

fn host(url: &str) -> Option<String> {
    Url::parse(url).ok()?.host_str().map(str::to_string)
}

/// The scripts of this site's rules, in a shell that runs them nowhere else. A frame without an address of its own, which YouTube
/// uses to get at an untouched `fetch`, has the origin of the page around it.
fn early(guard: &Guard, site: &str) -> Option<String> {
    let scripts = guard.rules().page(&format!("https://{site}/")).injected_script;
    if scripts.is_empty() {
        return None;
    }
    // Not in brackets: Chromium would then compile all of it on every other site too.
    Some(format!(
        "{{const site = {site}; const run = function () {{const scriptletGlobals = {{}};\n{scripts}}};\n\
         if (location.hostname === site || (!location.hostname && self.origin.replace(/^https?:\\/\\/|:\\d+$/g, \"\") === site)) run();}}",
        site = json!(site)
    ))
}

/// A message of `watch.js`: `{"vanta": "block", …}`. Untrusted, like everything a page says.
#[derive(Deserialize, Default, Debug)]
#[serde(default)]
pub struct Look {
    /// A page has begun.
    start: bool,
    classes: Vec<String>,
    ids: Vec<String>,
    /// Pictures that failed and frames that loaded.
    looks: Vec<Place>,
}

#[derive(Deserialize, Debug)]
pub(crate) struct Place {
    pub number: u64,
    pub kind: String,
    pub url: String,
}

impl Look {
    pub(crate) fn take(self) -> (bool, Vec<String>, Vec<String>, Vec<Place>) {
        let few = |mut list: Vec<String>| {
            list.truncate(2000);
            list.retain(|t| t.len() <= 800);
            list
        };
        let mut looks = self.looks;
        looks.truncate(200);
        looks.retain(|l| l.url.len() <= 8000);
        (self.start, few(self.classes), few(self.ids), looks)
    }
}

fn beyond_css(selector: &str) -> bool {
    [":has-text(", ":matches-", ":min-text-length(", ":upward(", ":xpath("].iter().any(|step| selector.contains(step))
}

fn hidden(selectors: impl IntoIterator<Item = String>) -> String {
    // One rule for each: Chromium drops a whole rule when it can't read one of its selectors.
    selectors.into_iter().flat_map(|s| [s, "{display:none!important}".into()]).collect()
}

/// Whether a style closes what it opens. Otherwise it would take the rest of the sheet with it, or say more than its rule may.
fn whole(style: &str) -> bool {
    let (mut open, mut quote) = (vec![], None);
    for c in style.chars() {
        match c {
            _ if quote.is_some() => _ = quote.take_if(|q| *q == c),
            '"' | '\'' => quote = Some(c),
            '(' => open.push(')'),
            '[' => open.push(']'),
            '{' | '}' => return false,
            ')' | ']' if open.pop() != Some(c) => return false,
            _ => {}
        }
    }
    open.is_empty() && quote.is_none()
}

/// The first answer: the style of this page, and what CSS can't say.
pub(crate) fn begin(page: UrlSpecificResources) -> Value {
    // The engine takes `:has(span:has-text(Ad))` for CSS. `watch.js` knows better.
    let (beyond, plain): (Vec<_>, Vec<_>) = page.hide_selectors.into_iter().partition(|s| beyond_css(s));
    let mut css = hidden(plain);
    let mut steps: Vec<Value> = beyond.iter().map(|s| json!({ "selector": [{ "type": "css-selector", "arg": s }] })).collect();
    for text in page.procedural_actions {
        let Ok(rule) = serde_json::from_str::<ProceduralOrActionFilter>(&text) else { continue };
        match rule.as_css() {
            Some((_, style)) if !whole(&style) => {}
            Some((selector, style)) if !beyond_css(&selector) => css += &format!("{selector}{{{style}}}"),
            _ => steps.extend(serde_json::to_value(rule)),
        }
    }
    json!({ "vanta": "hide", "start": true, "css": css, "steps": steps, "general": !page.generichide })
}

pub(crate) fn more(selectors: Vec<String>, gone: Vec<u64>) -> Option<Value> {
    (!selectors.is_empty() || !gone.is_empty()).then(|| json!({ "vanta": "hide", "css": hidden(selectors), "gone": gone }))
}

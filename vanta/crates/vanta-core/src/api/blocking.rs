//! Area `blocking`: ads, trackers and harmful sites. The event `blocking.counted` (a `Counted`) follows when something was
//! stopped on a tab's page, at most four times a second for each tab. The settings `blocking.…` hold the person's choices.
use super::{Id, Millis};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum BlockingCmd {
    /// Replies with the `BlockingState` of this tab.
    State { tab: Id },
    /// Switches blocking on or off for a website and its subdomains, and loads its pages in front again. `lasting` keeps that
    /// beyond this session; in a Ghost window it counts for nothing.
    Site { site: String, on: bool, lasting: bool },
    /// "Open it anyway" on the page of a blocked website (`Tab.blocked`): for that website and until VANTA closes.
    Open { tab: Id },
    /// Replies with every `BlockList` that is in use.
    Lists {},
    /// Replies with a `WrongRule` for each line that can't be used. All others work.
    Check { rules: Vec<String> },
    /// Asks now whether there are newer lists. Replies with `Renewed`, which can take minutes without a good connection.
    Renew {},
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BlockingLevel {
    Off,
    #[default]
    Standard,
    Strict,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BlockingState {
    /// Nothing for pages that aren't websites.
    pub site: Option<String>,
    /// False when it is switched off for this website. What `level` says is another matter.
    pub on: bool,
    pub level: BlockingLevel,
    /// On the page that is open.
    pub count: Stopped,
    /// Of all ordinary windows, or of all Ghost windows, since VANTA began counting them: ordinary ones from its first
    /// start, Ghost windows since the first of those that are open.
    pub total: Stopped,
    /// Nothing is blocked before the rules are loaded.
    pub ready: bool,
    /// Why they can't be, in a sentence.
    pub failed: Option<String>,
}

/// Requests that VANTA answered in place of the network. Nothing that was only hidden, and no guesses.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Stopped {
    #[ts(type = "number")]
    pub ads: u64,
    #[ts(type = "number")]
    pub trackers: u64,
    /// Harmful sites, notices, the person's own rules, and what no list calls an ad or a tracker.
    #[ts(type = "number")]
    pub other: u64,
}

/// Event `blocking.counted`.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Counted {
    pub tab: Id,
    pub count: Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BlockWhat {
    Ads,
    Trackers,
    /// Harmful sites, cookie questions, repairs of pages.
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BlockList {
    pub name: String,
    pub what: BlockWhat,
    /// How many of its rules are in use. 0 before the rules are loaded.
    pub rules: u32,
    /// When it was last asked for and answered. Nothing for one that came with VANTA.
    pub fetched: Option<Millis>,
    pub licence: String,
    pub credit: String,
    /// Why it couldn't be renewed the last time.
    pub failed: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WrongRule {
    /// Counted from 1.
    pub line: u32,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Renewed {
    /// The names of the lists that have something new, which counts from the next page on.
    pub new: Vec<String>,
    /// The lists nobody gave, or that came damaged. The old ones stay.
    pub failed: Vec<NotRenewed>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct NotRenewed {
    pub name: String,
    pub why: String,
}

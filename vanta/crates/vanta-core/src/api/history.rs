//! Area `history`: where the person has been. Ghost windows leave nothing in it.
use super::Millis;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum HistoryCmd {
    /// Replies with the newest `Visit`s, at most `limit` (500 at the most). `after` is the last one of the page before.
    List { after: Option<Visit>, limit: u32 },
    /// The same, of visits whose title or address has every word.
    Search { text: String, after: Option<Visit>, limit: u32 },
    /// Forgets these visits, by `Visit.id`. There is no way back.
    Delete {
        #[ts(type = "number[]")]
        visits: Vec<i64>,
    },
    /// Forgets every visit from one moment up to another. `to: null` is up to now.
    Clear { from: Millis, to: Option<Millis> },
}

/// A page that was visited, with everything known about the visits together.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Page {
    pub url: String,
    pub title: String,
    pub icon: Option<String>,
    pub visits: u32,
    /// How often the address was typed or picked in the address bar, not reached through a link.
    pub typed: u32,
    pub last: Millis,
}

/// One visit, as the history page lists it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Visit {
    #[ts(type = "number")]
    pub id: i64,
    pub url: String,
    pub title: String,
    pub icon: Option<String>,
    pub at: Millis,
}

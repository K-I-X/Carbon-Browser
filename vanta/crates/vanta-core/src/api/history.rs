//! What history is made of.
use super::Millis;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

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

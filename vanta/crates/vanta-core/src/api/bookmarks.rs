//! What bookmarks are made of.
use super::{Id, Millis};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A bookmark, or a folder of them when it has no `url`. Two folders always exist: `bar` and `other`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Bookmark {
    pub id: Id,
    /// The folder it is in. Only `bar` and `other` are in none.
    pub parent: Option<Id>,
    pub title: String,
    pub url: Option<String>,
    pub icon: Option<String>,
    pub tags: Vec<String>,
    /// Shown only in this Space; in every Space when missing.
    pub space: Option<Id>,
    pub added: Millis,
}

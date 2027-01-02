//! Area `bookmarks`. The event `bookmarks.changed` (without data) goes to every window after any change.
use super::{Id, Millis};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum BookmarksCmd {
    /// Replies with every `Bookmark` and folder. What is in the same folder comes in its order.
    All,
    /// Adds one when its `id` is empty, last in its `parent` (`other` without one). Otherwise changes the one with that
    /// id, but not where it is. Replies with the `Bookmark` as it is kept.
    Save { bookmark: Bookmark },
    /// Into a folder, in front of `before` or to its end.
    Move { ids: Vec<Id>, parent: Id, before: Option<Id> },
    /// Folders go with everything in them. Replies with an id for `putBack`, good until VANTA closes.
    Remove { ids: Vec<Id> },
    /// Undoes a `remove`.
    PutBack { removed: Id },
}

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

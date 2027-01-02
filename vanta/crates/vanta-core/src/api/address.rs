//! Area `address`: what the address bar suggests, and how an address is shown.
use super::Id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AddressCmd {
    /// Replies with `Suggestions` from this computer. When the person allows the search engine's own suggestions, the
    /// event `address.suggestions` follows with the full list, unless something newer was typed by then. `complete` is
    /// false while deleting, so the completion doesn't put back what was just removed.
    Suggest { text: String, complete: bool },
    /// Replies with a `Shown`.
    Show { url: String },
    /// Replies with every `Engine`, VANTA's own first.
    Engines,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Suggestions {
    /// What was typed when these were made.
    pub text: String,
    /// The rest of the address, to put after the cursor as selected text. Enter then opens the first item.
    pub inline: Option<String>,
    /// The first one is what Enter does.
    pub items: Vec<Suggestion>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Suggestion {
    pub kind: SuggestionKind,
    pub title: String,
    /// Where it goes. For an answer, the text to copy.
    pub url: String,
    /// The address as it may be shown. Empty for a search or an answer.
    pub shown: String,
    pub icon: Option<String>,
    /// The open tab to switch to.
    pub tab: Option<Id>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SuggestionKind {
    Go,
    Search,
    Tab,
    Bookmark,
    History,
    Answer,
}

/// An address in three parts. Only the host is drawn at full strength: it is the part that can't lie.
#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Shown {
    /// `http://`, or another scheme worth seeing. Empty for https.
    pub before: String,
    pub host: String,
    pub after: String,
}

/// A search engine.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Engine {
    pub id: Id,
    pub name: String,
    /// Typed first, it searches here: `!w otters`.
    pub keyword: String,
    /// `%s` stands for the words.
    pub url: String,
    /// Where it suggests searches, in the OpenSearch format. Empty when it doesn't.
    pub suggest: String,
    /// Came with VANTA, so it can't be removed.
    pub built_in: bool,
}

//! Area `find`: words on a page. The event `find.state` (a `InPage`) follows whenever the number of places or the one in
//! view changes.
use super::Id;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum FindCmd {
    /// Marks the text everywhere on the tab's page and goes to the first place below what is in view. Another text or other
    /// wishes start anew. Empty is the same as `stop`.
    Start { tab: Id, text: String, match_case: bool, whole_word: bool },
    Next { tab: Id },
    Previous { tab: Id },
    /// Takes the marks away.
    Stop { tab: Id },
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct InPage {
    pub tab: Id,
    pub count: u32,
    /// Which of them is in view, from 1. 0 when there is none.
    pub at: u32,
}

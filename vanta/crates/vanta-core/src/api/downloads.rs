//! Area `downloads`. The event `downloads.changed` (a `Download`) follows every change, at most four times a second for each,
//! and `downloads.removed` (ids) when some leave the list. What a Ghost window downloads is known to Ghost windows only, until the
//! last of them closes.
use super::{Id, Millis};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum DownloadsCmd {
    /// Replies with every `Download`, the newest first.
    List,
    Pause { id: Id },
    /// Goes on with one that was paused or broke off, when it `canResume`.
    Resume { id: Id },
    /// Stops it and deletes what has arrived.
    Cancel { id: Id },
    /// Opens the file as Windows would.
    Open { id: Id },
    /// Shows it in its folder.
    Show { id: Id },
    /// Takes them off the list. The files stay. Those still going are left alone.
    Remove { ids: Vec<Id> },
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Download {
    pub id: Id,
    pub url: String,
    /// The address of the page it came from.
    pub page: String,
    /// The file's own name.
    pub name: String,
    /// The whole path of it.
    pub path: String,
    pub state: DownloadState,
    /// Bytes.
    pub received: f64,
    /// Missing when the website doesn't say.
    pub total: Option<f64>,
    /// Bytes a second, just now.
    pub speed: f64,
    pub started: Millis,
    pub ended: Option<Millis>,
    pub can_resume: bool,
    /// Why it failed, as a sentence for the person.
    pub problem: Option<String>,
    /// It was done, but the file has been moved or deleted since.
    pub missing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum DownloadState {
    Going,
    Paused,
    Done,
    #[default]
    Failed,
    Cancelled,
}

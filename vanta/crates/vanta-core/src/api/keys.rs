//! Area `keys`: what the keyboard can do. Changes are stored in the setting `keyboard.shortcuts`.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum KeysCmd {
    /// Replies with every `Command`.
    List,
    /// Gives a command these shortcuts (none at all when `keys` is empty). Fails with a sentence when another command has
    /// one of them, unless `take`, which takes it from that command.
    Set { command: String, keys: Vec<String>, take: bool },
    /// Back to the default shortcuts, for one command or for all of them.
    Reset { command: Option<String> },
}

/// Something a shortcut can do.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Command {
    /// For example `tabs.close`.
    pub id: &'static str,
    pub title: &'static str,
    pub group: &'static str,
    /// Like `Ctrl+Shift+T`.
    pub keys: Vec<String>,
    /// The person changed them.
    pub changed: bool,
}

//! Area `settings`. A setting is one entry in a list (`crate::settings`), with its title, description, kind, default and
//! section. The settings page, its search, its reset buttons and the command palette are all drawn from that list, so a
//! setting can't exist in one place and be missing in another.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

/// Values by key, for example `"tabs.layout": "vertical"`. Only what differs from the default is stored.
pub type Values = BTreeMap<String, serde_json::Value>;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum SettingsCmd {
    /// Replies with every `Def`.
    List,
    Set { key: String, value: serde_json::Value },
    /// Back to the default.
    Reset { keys: Vec<String> },
    /// Lets the person choose a folder in Windows' own window, for a setting of the kind `folder`. Replies with its path, or
    /// with null when they change their mind.
    PickFolder { key: String },
    /// The same for a picture (or a video) of their own behind the new tab page. VANTA keeps a copy and puts it up:
    /// `appearance.wallpaperFile` is its address in the interface then, and `appearance.wallpaper` is `picture` or `video`.
    /// Replies with that address, or with null.
    PickWallpaper { video: bool },
    /// Keeps the person's own key for an outside service in Windows' protected storage; an empty one removes it. No command
    /// gives a key back. The setting of the kind `secrets` says afterwards who has one.
    SetKey { service: String, key: String },
}

/// Event `settings.changed` carries the `Values` that changed, to every window.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Def {
    pub key: &'static str,
    /// The page it is on, as in `vanta://settings/<section>`.
    pub section: &'static str,
    /// The heading it stands under on that page.
    pub group: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    /// More words that should find it.
    pub words: &'static str,
    pub kind: Kind,
    pub default: serde_json::Value,
    /// Takes effect after VANTA starts again.
    pub restart: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum Kind {
    Toggle,
    Choice { options: &'static [Choice] },
    Number { min: f64, max: f64, step: f64, unit: &'static str },
    Text { placeholder: &'static str },
    Color,
    /// A folder on this computer.
    Folder,
    /// A list of sites or words.
    List { placeholder: &'static str },
    /// The id of a search engine (area `address`, command `engines`).
    Engine,
    /// The search engines the person added: a list of `Engine`.
    Engines,
    /// Shortcuts the person changed: command id to a list of shortcuts. Changed through the area `keys`.
    Keys,
    /// The outside services there is a key for, by the `value` of these choices. The keys themselves aren't settings: see
    /// `SettingsCmd::SetKey`.
    Secrets { services: &'static [Choice] },
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Choice {
    pub value: &'static str,
    pub label: &'static str,
}

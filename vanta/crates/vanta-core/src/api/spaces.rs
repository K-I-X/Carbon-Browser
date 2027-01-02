//! Area `spaces`. A Space is a set of tabs and folders with its own look and habits. Every window can show any Space;
//! a Ghost window has none.
use super::{Id, settings::Values};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Space {
    pub id: Id,
    pub name: String,
    /// The name of one of VANTA's icons.
    pub icon: Option<String>,
    /// `#rrggbb`.
    pub color: Option<String>,
    /// Settings that are different while this Space is showing: its theme, search engine, shortcuts and so on.
    pub values: Values,
    /// Signed in separately: its pages have cookies and site data of their own. Can't change once the Space exists.
    pub isolated: bool,
}

/// Event `spaces.changed` carries every `Space` in order, to every window.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum SpacesCmd {
    List,
    /// Adds the Space when its id is empty. Replies with the id.
    Save { space: Space },
    /// Closes its tabs too. `Reopen` in the area `tabs` brings all of it back.
    Remove { space: Id },
    /// The new order, every id once.
    Order { spaces: Vec<Id> },
    /// Shows it in this window.
    Switch { space: Id },
}

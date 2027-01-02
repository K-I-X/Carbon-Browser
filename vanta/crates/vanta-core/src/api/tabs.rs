//! Area `tabs`: tabs, folders (which nest, so they are also the nested, coloured groups) and split view.
use super::{Id, Millis};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How much of a tab is alive. Each step down frees more memory and takes longer to come back from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Life {
    /// Running.
    #[default]
    Awake,
    /// Frozen by the engine: scripts stopped, the page kept exactly as it was.
    Asleep,
    /// No page in memory: it loads again when opened. Tabs restored at start begin here.
    Unloaded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Security {
    /// One of VANTA's own pages, or a file on this computer.
    #[default]
    Local,
    /// Nothing can be said: the page hasn't arrived yet, or it came from no server, as what a website puts into an empty
    /// page (`about:blank`) or makes itself (`blob:`, `data:`).
    Unknown,
    Secure,
    NotSecure,
    /// The certificate has a problem.
    Broken,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Tab {
    pub id: Id,
    pub window: Id,
    pub space: Id,
    pub folder: Option<Id>,
    /// VANTA's own pages are `vanta://newtab`, `vanta://settings/appearance` and so on. The interface draws them
    /// itself, so they have no web page behind them and cost no extra process.
    pub url: String,
    pub title: String,
    /// A name the person gave it, shown instead of the title.
    pub name: Option<String>,
    /// The site's icon as a path the interface can load (`/favicon/<hash>`).
    pub icon: Option<String>,
    /// An icon the person picked, by name.
    pub custom_icon: Option<String>,
    pub pinned: bool,
    pub life: Life,
    pub loading: bool,
    pub can_back: bool,
    pub can_forward: bool,
    pub audible: bool,
    pub muted: bool,
    pub zoom: f64,
    pub security: Security,
    /// The page is using the camera or the microphone.
    pub camera: bool,
    pub microphone: bool,
    /// The page's own theme colour (`#rrggbb`), for adaptive colours.
    pub color: Option<String>,
    pub last_active: Millis,
    /// Hidden until then. A snoozed tab is still in the list, so the interface can show what is coming back.
    pub snoozed_until: Option<Millis>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub trouble: Option<Trouble>,
    /// The website is on a list of harmful ones, by this name, and wasn't opened. `blocking.open` opens it anyway.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub blocked: Option<String>,
    /// How far its page is. Missing until it loads for the first time.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub stage: Option<Stage>,
}

/// The four moments of loading a page, as the engine reports them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Stage {
    /// The website was asked.
    Asked,
    /// Its answer arrives.
    Answered,
    /// The page can be read; pictures may still be missing.
    Readable,
    Complete,
}

/// Why there is no page to see. Loading it again clears this.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Trouble {
    Crashed,
    /// It is still there, and may answer again.
    Frozen,
    /// This computer has no connection.
    Offline,
    /// No website has this name.
    NoSuchSite,
    /// The website is there but takes no connection, or broke it off.
    Refused,
    TimedOut,
    /// Anything else between VANTA and the website.
    Unreachable,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Folder {
    pub id: Id,
    /// The window it is in. Only the program needs this; missing means the window that asked.
    #[ts(skip)]
    pub window: Id,
    pub space: Id,
    /// The folder this one is in.
    pub parent: Option<Id>,
    pub name: String,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub collapsed: bool,
}

/// Two to four pages side by side. `tabs` reads left to right, then top to bottom.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Split {
    pub id: Id,
    pub tabs: Vec<Id>,
    pub shape: SplitShape,
    /// Divider positions, 0 to 1: one for two pages, two for three or four (four pages are always a `Grid`).
    pub at: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SplitShape {
    #[default]
    Columns,
    Rows,
    /// One large page on the left, the others stacked on the right.
    MainLeft,
    /// Four pages in two rows of two.
    Grid,
}

/// Event `tabs.state` (the whole picture, after anything structural) and part of `Boot`. A change inside one tab is sent
/// as `tabs.tab` with just that `Tab`, so a page's ticking title doesn't resend hundreds of tabs.
#[derive(Debug, Clone, PartialEq, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TabsState {
    /// This window's tabs in the order they are shown, every Space's.
    pub tabs: Vec<Tab>,
    pub folders: Vec<Folder>,
    pub splits: Vec<Split>,
    pub space: Id,
    /// The tab being used. In a split it is the page with the keyboard.
    pub active: Option<Id>,
}

/// Where a tab goes: before `before` (at the end when it is missing), inside `folder`.
#[derive(Debug, Clone, PartialEq, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Place {
    pub window: Option<Id>,
    pub space: Option<Id>,
    pub folder: Option<Id>,
    pub before: Option<Id>,
    pub pinned: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum TabsCmd {
    /// Replies with the new tab's id. `url` may be anything typed in the address bar; no url opens the new tab page.
    Open { url: Option<String>, background: bool, place: Option<Place> },
    /// Goes to an address, or searches for it, in a tab that exists.
    Navigate { tab: Id, url: String },
    Activate { tab: Id },
    Close { tabs: Vec<Id> },
    /// Brings back the last closed tab, or a given one from the closed list.
    Reopen { closed: Option<Id> },
    Duplicate { tab: Id },
    Move { tabs: Vec<Id>, place: Place },
    /// Moves tabs to a window of their own. `x` and `y` are where the pointer let go, in screen pixels.
    Detach { tabs: Vec<Id>, x: Option<f64>, y: Option<f64> },
    Back { tab: Id },
    Forward { tab: Id },
    /// `hard` ignores what is cached.
    Reload { tab: Id, hard: bool },
    Stop { tab: Id },
    Mute { tab: Id, on: bool },
    Pin { tab: Id, on: bool },
    Rename { tab: Id, name: Option<String> },
    SetIcon { tab: Id, icon: Option<String> },
    Zoom { tab: Id, zoom: f64 },
    Sleep { tabs: Vec<Id> },
    /// Hides the tabs until then. `until: null` brings them back now.
    Snooze { tabs: Vec<Id>, until: Option<Millis> },
    /// Adds the folder when its id is empty. Replies with the id.
    SaveFolder { folder: Folder },
    /// Removes the folder. Its tabs stay unless `close_tabs`.
    RemoveFolder { folder: Id, close_tabs: bool },
    /// Moves a folder with everything in it: `place.folder` is its new parent, and it goes before the tab `place.before`.
    MoveFolder { folder: Id, place: Place },
    /// Shows these tabs together, or changes the split they are in.
    Split { split: Split },
    Unsplit { split: Id },
    /// Replies with what was closed, newest first, as `ClosedItem`s.
    Closed,
    /// Replies with the groups of tabs in this window that show the same page: a list of lists of ids, most recently
    /// used first in each.
    Duplicates,
}

/// One thing that was closed in one go, which `Reopen` brings back whole.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ClosedItem {
    pub id: Id,
    pub at: Millis,
    pub kind: ClosedKind,
    /// The tab's title, or the name of the folder or Space.
    pub title: String,
    pub url: String,
    pub icon: Option<String>,
    /// How many tabs come back.
    pub tabs: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ClosedKind {
    #[default]
    Tabs,
    Folder,
    Window,
    Space,
}

//! Area `tools`: what the Browser Tools need from the engine and have no area of their own for. The list of the tools
//! themselves, with their names and shortcuts, is `keys::COMMANDS`, as for everything else VANTA does by name.
//!
//! Every tool here is drawn only when `can` names it, so a program that answers a part of these messages shows that part.
//! What websites say (titles, names, words) is passed on as plain text and never as HTML.
use super::{Id, Millis, Rect};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ToolsCmd {
    /// Replies with the `Tool`s this VANTA can do.
    Can,

    /// A picture of a tab's page. Replies with the `Download` it was saved as, or with null when it was copied.
    Picture { tab: Id, of: PictureOf, copy: bool },
    /// Saves the page as a PDF file. Replies with the `Download`.
    Pdf { tab: Id },

    /// Replies with every `Permission` the tab's site has or could have asked for.
    Permissions { tab: Id },
    SetPermission { tab: Id, kind: PermissionKind, state: PermissionState },
    /// Forgets what the engine has kept since `from` (0 is everything), in this window's profile. Visits are forgotten with
    /// `history.clear`.
    Clear { what: Vec<Kept>, from: Millis },

    /// Replies with the page's `Article`, or null when it has none.
    Article { tab: Id },

    /// Replies with the `Media` of the tab, or null. The event `tools.media` (a `Media`) follows its changes until another
    /// tab is asked for, or none.
    Media { tab: Option<Id> },
    MediaDo { tab: Id, what: MediaAct },

    /// Replies with every `Process` of this VANTA, measured now. Ask again for newer figures.
    Processes,
    /// Ends one that `canEnd`. Its tabs can be loaded again.
    EndProcess { pid: u32 },

    /// Replies with the `Extension`s of this window's profile, without the engine's own.
    Extensions,
    /// Asks for a folder with an unpacked extension and adds it. Replies with the `Extension`, or null when none was picked.
    AddExtension,
    SetExtension { id: String, on: bool },
    RemoveExtension { id: String },

    /// The answer to a `PageMenu`: the entry that was picked, or null when the menu was closed.
    Menu { id: Id, pick: Option<i32> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Tool {
    Picture,
    Pdf,
    Permissions,
    Clear,
    Article,
    Media,
    Processes,
    Extensions,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PictureOf {
    /// What is in view.
    View,
    /// From its top to its end, as far as the engine can.
    Whole,
    /// This part of the window.
    Part(Rect),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PermissionKind {
    Camera,
    Microphone,
    Location,
    Notifications,
    Clipboard,
    Autoplay,
    Downloads,
    Files,
    Fonts,
    Sensors,
    Midi,
    Windows,
    LocalNetwork,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PermissionState {
    /// The engine's own way: most ask first.
    Usual,
    Allow,
    Block,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Permission {
    pub kind: PermissionKind,
    pub state: PermissionState,
}

/// What the engine keeps and can forget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Kept {
    /// And everything else a site can store.
    Cookies,
    Cache,
    /// What was typed into forms.
    Forms,
    Passwords,
    Permissions,
}

/// The words of a page without what stands around them. Pictures stay in the page: loading them again for VANTA's own view
/// would ask their websites a second time, from outside the person's sign-in and a Ghost window's forgetting.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Article {
    pub url: String,
    pub title: String,
    /// Who wrote it, as far as the page says.
    pub by: Option<String>,
    /// Like `en` or `ar-KW`, when the page says.
    pub language: Option<String>,
    pub right_to_left: bool,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Block {
    pub kind: BlockKind,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BlockKind {
    #[default]
    Text,
    Heading,
    Item,
    Quote,
    Code,
}

/// The film or music of a page that matters most: the one that plays, or the largest.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Media {
    pub tab: Id,
    pub title: String,
    pub by: Option<String>,
    pub playing: bool,
    /// Seconds.
    pub at: f64,
    /// Missing for something live.
    pub length: Option<f64>,
    pub picture_in_picture: bool,
    pub can_picture_in_picture: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum MediaAct {
    Play,
    Pause,
    /// To this second.
    Go(f64),
    PictureInPicture(bool),
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Process {
    pub pid: u32,
    pub kind: ProcessKind,
    /// The tabs it draws. More than one share its figures, and no share is guessed.
    pub tabs: Vec<Id>,
    /// Bytes that only this process uses, as Windows' Task Manager shows them.
    pub memory: f64,
    /// Percent of the whole computer since it was last asked. Missing the first time.
    pub cpu: Option<f64>,
    pub can_end: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ProcessKind {
    /// VANTA's own program.
    Vanta,
    /// VANTA's interface.
    Interface,
    Engine,
    Page,
    Graphics,
    /// Network, sound and other services.
    Service,
    Extension,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Extension {
    pub id: String,
    pub name: String,
    pub on: bool,
}

/// The event `tools.menu`: somebody asked for the menu of a page. The window it goes to answers with `menu`.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PageMenu {
    pub id: Id,
    pub tab: Id,
    /// In the window.
    pub x: f64,
    pub y: f64,
    /// The address of the link it was asked for on.
    pub link: Option<String>,
    /// The address of the picture.
    pub image: Option<String>,
    /// The words that are selected.
    pub selection: Option<String>,
    /// It is a field one can type in.
    pub editable: bool,
    /// What the engine offers here, already in VANTA's words.
    pub entries: Vec<PageMenuEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PageMenuEntry {
    /// The engine's number for it. A line between groups has none.
    pub pick: Option<i32>,
    pub label: String,
    /// The engine's own name, such as `copy` or `saveImageAs`.
    pub name: String,
    pub enabled: bool,
    pub on: Option<bool>,
    pub entries: Vec<PageMenuEntry>,
}

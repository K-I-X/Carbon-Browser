//! Area `window`: the window itself, and where the interface puts web pages in it.
use super::{Id, Rect};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "cmd", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum WindowCmd {
    /// The interface has loaded. The reply is a `Boot`; events before it are not sent.
    Ready,
    /// Sent whenever the interface's layout changed. No reply is needed.
    Layout { report: LayoutReport },
    /// A new window, private when `ghost`.
    New { ghost: bool, url: Option<String> },
    Minimize,
    ToggleMaximize,
    Close,
    ToggleFullscreen,
    /// Puts the keyboard in the page that is showing (after Escape in the address bar, say).
    FocusPage,
    /// The interface wears another theme. Windows' material and frame turn light or dark with it, and the next start
    /// paints the window in `page` (`#rrggbb`, the theme's page colour) until the interface is there.
    Dress { dark: bool, page: String },
}

/// Where everything is. The program places pages, routes the mouse and answers Windows' questions about the title bar
/// from this, so it must always describe what is on the screen.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct LayoutReport {
    /// The window's inner size when this was measured. While a window is being resized the program stretches the last
    /// report from this size to the new one, so pages keep up with the edge.
    pub width: f64,
    pub height: f64,
    /// Web pages, back to front. A tab that isn't listed is hidden.
    pub panes: Vec<Pane>,
    /// Live previews, over the panes and under the interface: a tab's page keeps its own size and is drawn scaled down to
    /// the width of `rect`, cut at the bottom. The mouse there is always the interface's. Listing a tab here makes its page
    /// run, but never loads one that is unloaded: that shows its last picture, `https://vanta.ui/thumb/<tab>`.
    #[ts(as = "Option<Vec<Pane>>", optional)]
    pub previews: Vec<Pane>,
    /// Parts of the interface lying over a page right now (a toast, a find bar, a hover card). The mouse goes to the
    /// interface there and to the page everywhere else in a pane.
    pub over: Vec<Rect>,
    /// A menu, dialog or the command palette is open: the mouse goes to the interface everywhere.
    pub modal: bool,
    /// Empty toolbar space: dragging it moves the window and double-clicking it maximizes, as Windows does it.
    pub drag: Vec<Rect>,
    /// Controls inside those drag areas.
    pub no_drag: Vec<Rect>,
    /// The maximize button, so Windows 11 shows its snap layouts on hover.
    pub maximize: Option<Rect>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Pane {
    pub tab: Id,
    pub rect: Rect,
    /// Corner radius in CSS pixels.
    pub radius: f64,
    /// 0 to 1, for transitions.
    pub opacity: f64,
}

/// Event `window.state`, and part of `Boot`.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WindowState {
    pub id: Id,
    pub ghost: bool,
    pub focused: bool,
    pub maximized: bool,
    pub fullscreen: bool,
    /// The page asked for full screen (a video), so the interface hides itself completely.
    pub page_fullscreen: bool,
    /// Windows draws Mica or Acrylic behind the window, so the interface may be see-through.
    pub backdrop: bool,
    /// Windows' "Animation effects" setting is off.
    pub reduced_motion: bool,
    pub high_contrast: bool,
}

/// Everything a window needs to draw its first frame.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Boot {
    pub version: String,
    pub engine: String,
    pub first_run: bool,
    pub window: WindowState,
    pub tabs: super::tabs::TabsState,
    /// Always sent; optional here only so a stand-in may leave it out.
    #[ts(as = "Option<Vec<super::spaces::Space>>", optional)]
    pub spaces: Vec<super::spaces::Space>,
    pub settings: super::settings::Values,
}

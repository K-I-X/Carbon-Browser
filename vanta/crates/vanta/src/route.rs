// Until vanta-core has it.
use vanta_core::api::{Id, window::LayoutReport};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Interface,
    Page(Id),
}

/// Ignores who a press belongs to: whoever got it keeps the mouse until the button is released.
pub fn target(report: &LayoutReport, x: f64, y: f64) -> Target {
    if report.modal || report.over.iter().any(|r| r.contains(x, y)) {
        return Target::Interface;
    }
    // A pane fading in from nothing isn't there yet for the person looking at it.
    match report.panes.iter().rev().find(|p| p.opacity > 0.0 && p.rect.contains(x, y)) {
        Some(pane) => Target::Page(pane.tab.clone()),
        None => Target::Interface,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Title {
    None,
    Drag,
    Maximize,
}

pub fn title(report: &LayoutReport, x: f64, y: f64) -> Title {
    let inside = |rects: &[vanta_core::api::Rect]| rects.iter().any(|r| r.contains(x, y));
    // Clicking the title bar has to close an open menu first, so the interface must get that click.
    if report.modal || inside(&report.over) {
        Title::None
    } else if report.maximize.is_some_and(|r| r.contains(x, y)) {
        Title::Maximize
    } else if inside(&report.drag) && !inside(&report.no_drag) {
        Title::Drag
    } else {
        Title::None
    }
}

/// The values are the ones `WM_NCHITTEST` answers with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Hit {
    Client = 1,
    Caption = 2,
    Maximize = 9,
    Left = 10,
    Right = 11,
    Top = 12,
    TopLeft = 13,
    TopRight = 14,
    Bottom = 15,
    BottomLeft = 16,
    BottomRight = 17,
}

/// `w` and `h` are the window's size and `border` how wide its resize edge is, all in CSS pixels. `border` is 0 when the
/// window can't be resized (maximized, full screen).
pub fn hit(report: &LayoutReport, x: f64, y: f64, w: f64, h: f64, border: f64) -> Hit {
    // Corners reach twice as far along an edge as the edge is wide, or they are very hard to grab.
    let corner = border * 2.0;
    let (left, right, top, bottom) = (x < border, x >= w - border, y < border, y >= h - border);
    if left || right || top || bottom {
        let (near_left, near_right) = (x < corner, x >= w - corner);
        let (near_top, near_bottom) = (y < corner, y >= h - corner);
        return match () {
            _ if near_top && near_left => Hit::TopLeft,
            _ if near_top && near_right => Hit::TopRight,
            _ if near_bottom && near_left => Hit::BottomLeft,
            _ if near_bottom && near_right => Hit::BottomRight,
            _ if left => Hit::Left,
            _ if right => Hit::Right,
            _ if top => Hit::Top,
            _ => Hit::Bottom,
        };
    }
    match title(report, x, y) {
        Title::Drag => Hit::Caption,
        Title::Maximize => Hit::Maximize,
        Title::None => Hit::Client,
    }
}


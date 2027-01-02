//! Who gets the mouse, and what part of the window a point is, decided from the interface's last `LayoutReport`.
use crate::api::{Id, Rect, window::LayoutReport};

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
    let holds = |over: &Rect, part: &Rect| {
        let (right, low) = (over.x + over.w + 0.5, over.y + over.h + 0.5);
        part.x > over.x - 0.5 && part.y > over.y - 0.5 && part.x + part.w < right && part.y + part.h < low
    };
    // A card over the title bar covers it. The bar itself counts as lying over the page too, and brings its parts with it.
    let free = |part: &Rect| part.contains(x, y) && !report.over.iter().any(|over| over.contains(x, y) && !holds(over, part));
    // Clicking the title bar has to close an open menu first, so the interface must get that click.
    if report.modal {
        Title::None
    } else if report.maximize.as_ref().is_some_and(free) {
        Title::Maximize
    } else if report.drag.iter().any(free) && !report.no_drag.iter().any(|r| r.contains(x, y)) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{Rect, window::Pane};

    fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }
    fn pane(tab: &str, rect: Rect, opacity: f64) -> Pane {
        Pane { tab: tab.into(), rect, radius: 8.0, opacity }
    }
    /// A 1000 by 700 window: a 40 pixel title bar, two pages side by side, Peek over the middle.
    fn report() -> LayoutReport {
        LayoutReport {
            panes: vec![
                pane("a", rect(8.0, 40.0, 490.0, 652.0), 1.0),
                pane("b", rect(502.0, 40.0, 490.0, 652.0), 1.0),
                pane("peek", rect(300.0, 100.0, 400.0, 400.0), 1.0),
            ],
            over: vec![rect(700.0, 600.0, 250.0, 60.0)],
            drag: vec![rect(0.0, 0.0, 1000.0, 40.0)],
            no_drag: vec![rect(50.0, 6.0, 300.0, 30.0)],
            maximize: Some(rect(910.0, 0.0, 44.0, 32.0)),
            ..Default::default()
        }
    }
    fn page(id: &str) -> Target {
        Target::Page(id.into())
    }

    #[test]
    fn the_mouse_goes_to_what_is_on_top() {
        let r = report();
        assert_eq!(target(&r, 20.0, 60.0), page("a"));
        assert_eq!(target(&r, 900.0, 60.0), page("b"));
        assert_eq!(target(&r, 350.0, 200.0), page("peek"), "the last pane lies on top");
        assert_eq!(target(&r, 750.0, 620.0), Target::Interface, "a toast over page b");
        assert_eq!(target(&r, 500.0, 60.0), Target::Interface, "the gap between two pages");
        assert_eq!(target(&r, 500.0, 20.0), Target::Interface);
    }

    #[test]
    fn an_open_menu_takes_the_mouse_everywhere_and_a_page_not_yet_visible_takes_none() {
        let mut r = report();
        r.panes[2].opacity = 0.0;
        assert_eq!(target(&r, 350.0, 200.0), page("a"));
        r.modal = true;
        assert_eq!(target(&r, 350.0, 200.0), Target::Interface);
        assert_eq!(title(&r, 500.0, 20.0), Title::None);
        assert_eq!(title(&r, 920.0, 20.0), Title::None);
    }

    #[test]
    fn the_title_bar_drags_except_on_its_controls() {
        let r = report();
        assert_eq!(title(&r, 500.0, 20.0), Title::Drag);
        assert_eq!(title(&r, 60.0, 20.0), Title::None, "a tab");
        assert_eq!(title(&r, 920.0, 20.0), Title::Maximize);
        assert_eq!(title(&r, 500.0, 300.0), Title::None);
        // The whole bar lies over the page in full screen, and can still be taken.
        let bar = LayoutReport { over: vec![rect(0.0, 0.0, 1000.0, 76.0)], ..report() };
        assert_eq!([500.0, 60.0, 920.0].map(|x| title(&bar, x, 20.0)), [Title::Drag, Title::None, Title::Maximize]);
        let card = LayoutReport { over: vec![rect(400.0, 30.0, 560.0, 90.0)], ..report() };
        assert_eq!([(500.0, 35.0), (500.0, 20.0), (920.0, 31.0)].map(|(x, y)| title(&card, x, y)), [Title::None, Title::Drag, Title::None], "a card that hangs into it");
    }

    #[test]
    fn edges_resize_before_anything_else() {
        let r = report();
        let at = |x, y| hit(&r, x, y, 1000.0, 700.0, 6.0);
        assert_eq!(at(500.0, 2.0), Hit::Top, "the top edge lies over the title bar");
        assert_eq!(at(2.0, 300.0), Hit::Left);
        assert_eq!(at(998.0, 300.0), Hit::Right);
        assert_eq!(at(500.0, 699.0), Hit::Bottom);
        assert_eq!(at(1.0, 9.0), Hit::TopLeft, "a corner reaches along the edge");
        assert_eq!(at(995.0, 0.0), Hit::TopRight);
        assert_eq!(at(9.0, 699.0), Hit::BottomLeft);
        assert_eq!(at(999.0, 699.0), Hit::BottomRight);
        assert_eq!(at(8.0, 8.0), Hit::Caption, "but not into the window");
        assert_eq!(at(920.0, 20.0), Hit::Maximize);
        assert_eq!(at(500.0, 300.0), Hit::Client);
        assert_eq!(at(500.0, 300.0) as i32, 1);
    }

    #[test]
    fn a_maximized_window_has_no_edges() {
        assert_eq!(hit(&report(), 0.0, 0.0, 1000.0, 700.0, 0.0), Hit::Caption);
        assert_eq!(hit(&report(), 999.0, 699.0, 1000.0, 700.0, 0.0), Hit::Client);
    }
}

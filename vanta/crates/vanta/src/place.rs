//! Where pages go while a window is being resized, before the interface has reported its new layout.
use vanta_core::api::{Rect, window::Pane};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Size {
    pub w: f64,
    pub h: f64,
}

/// Everything around the pages keeps its size; the pages share what is left in the same proportions.
pub fn stretch(panes: &[Pane], from: Size, to: Size) -> Vec<Pane> {
    if from == to || from.w <= 0.0 || panes.is_empty() {
        return panes.to_vec();
    }
    let edge = |get: fn(&Rect) -> f64, pick: fn(f64, f64) -> f64| panes.iter().map(|p| get(&p.rect)).reduce(pick).unwrap_or(0.0);
    let axis = |start: f64, end: f64, from: f64, to: f64| {
        let (old, new) = (end - start, (end + to - from - start).max(0.0));
        move |at: f64| start + if old > 0.0 { (at - start) * new / old } else { 0.0 }
    };
    let x = axis(edge(|r| r.x, f64::min), edge(|r| r.x + r.w, f64::max), from.w, to.w);
    let y = axis(edge(|r| r.y, f64::min), edge(|r| r.y + r.h, f64::max), from.h, to.h);
    panes
        .iter()
        .map(|p| {
            let (left, top) = (x(p.rect.x), y(p.rect.y));
            let rect = Rect { x: left, y: top, w: x(p.rect.x + p.rect.w) - left, h: y(p.rect.y + p.rect.h) - top };
            Pane { rect, ..p.clone() }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_space_around_pages_stays_and_a_split_keeps_its_shares() {
        let pane = |x, w| Pane { rect: Rect { x, y: 80.0, w, h: 700.0 }, ..Default::default() };
        let (from, to) = (Size { w: 1000.0, h: 800.0 }, Size { w: 1400.0, h: 600.0 });
        let moved = stretch(&[pane(200.0, 390.0), pane(600.0, 390.0)], from, to);
        // 200 on the left, 10 on the right, 80 above and 20 below.
        assert_eq!(moved[0].rect.x, 200.0);
        assert!((moved[1].rect.x + moved[1].rect.w - 1390.0).abs() < 1e-9);
        assert!((moved[0].rect.w - moved[1].rect.w).abs() < 1e-9);
        assert_eq!((moved[0].rect.y, moved[0].rect.h), (80.0, 500.0));
        // Too small to fit anything isn't a negative size.
        assert_eq!(stretch(&[pane(200.0, 790.0)], from, Size { w: 100.0, h: 50.0 })[0].rect.w, 0.0);
        assert_eq!(stretch(&[pane(0.0, 9.0)], from, from), [pane(0.0, 9.0)]);
    }
}

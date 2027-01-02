//! The messages between the interface (`ui/`) and the program. These types are the single source of truth: `cargo test`
//! writes their TypeScript twins to `ui/src/api/gen/`, so the two sides can't drift apart.
//!
//! Interface to program: `{"id": 7, "area": "tabs", "args": {"cmd": "open", "url": "…"}}`. Each area has one command enum
//! in its own file. The program answers `{"re": 7, "ok": …}` or `{"re": 7, "err": "A sentence for the person"}`, and
//! sends `{"ev": "tabs.changed", "data": …}` on its own.
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub mod address;
pub mod blocking;
pub mod bookmarks;
pub mod downloads;
pub mod find;
pub mod history;
pub mod keys;
pub mod search;
pub mod settings;
pub mod spaces;
pub mod tabs;
pub mod tools;
pub mod window;

/// Ids are short random strings, unique across restarts and devices, so Sync never has to renumber anything.
pub type Id = String;

/// Milliseconds since 1970, which is what JavaScript's `Date` takes.
pub type Millis = f64;

#[derive(Debug, Deserialize)]
pub struct Request {
    pub id: u32,
    pub area: String,
    #[serde(default)]
    pub args: serde_json::Value,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Outgoing<'a> {
    Ok { re: u32, ok: serde_json::Value },
    Err { re: u32, err: String },
    Event { ev: &'a str, data: serde_json::Value },
}

/// A rectangle in the interface's own CSS pixels, measured from the window's top left corner.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn contains(&self, x: f64, y: f64) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_an_error_and_an_event_look_as_documented() {
        let text = |o: Outgoing| serde_json::to_string(&o).unwrap();
        assert_eq!(text(Outgoing::Ok { re: 7, ok: 1.into() }), r#"{"re":7,"ok":1}"#);
        assert_eq!(text(Outgoing::Err { re: 7, err: "No".into() }), r#"{"re":7,"err":"No"}"#);
        assert_eq!(text(Outgoing::Event { ev: "a.b", data: 1.into() }), r#"{"ev":"a.b","data":1}"#);
    }

    #[test]
    fn a_rect_owns_its_top_left_edge_only() {
        let r = Rect { x: 10.0, y: 10.0, w: 5.0, h: 5.0 };
        assert!(r.contains(10.0, 10.0) && !r.contains(15.0, 10.0) && !r.contains(9.9, 12.0));
    }
}

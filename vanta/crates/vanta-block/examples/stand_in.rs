//! Stands in for the Windows program in `tests/chromium.mjs`: a question in JSON on each line, an answer on each line.
//! `{"do":"new","own":"rules"}`, `{"do":"before","page","frame"}`, `{"do":"ask","url","page","frame","kind"}`, `{"do":"answer","page","frame","look"}`
use serde_json::{Value, json};
use std::{io::BufRead, sync::Arc};
use vanta_block::*;

fn main() {
    let folder = std::env::temp_dir().join(format!("vanta-block-stand-in-{}", std::process::id()));
    let mut shelf = Shelf::new(&folder);
    let mut guard = Guard::new(Arc::new(shelf.rules()), Level::Standard, &[]);
    let mut scripts = Scripts::default();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let Ok(asked) = serde_json::from_str::<Value>(&line) else { continue };
        let text = |key: &str| asked[key].as_str().unwrap_or_default().to_string();
        let (url, page, frame) = (text("url"), text("page"), text("frame"));
        let frame = (!frame.is_empty()).then_some(frame);
        let said = match asked["do"].as_str() {
            Some("new") => {
                shelf.own = text("own");
                let off: Vec<String> = serde_json::from_value(asked["off"].clone()).unwrap_or_default();
                guard = Guard::new(Arc::new(shelf.rules()), Level::Standard, &off);
                scripts = Scripts::default();
                json!({ "watch": WATCH })
            }
            Some("before") => scripts
                .before(&guard, &page, frame.as_deref())
                .into_iter()
                .map(|step| match step {
                    Step::Take { site } => json!({ "take": site }),
                    Step::Put { site, script } => json!({ "put": site, "script": script }),
                })
                .collect(),
            Some("ask") => {
                let kind = match asked["kind"].as_str() {
                    Some("document") if frame.is_some() => Kind::Frame,
                    Some("document") => Kind::Page,
                    Some("script") => Kind::Script,
                    Some("image") => Kind::Image,
                    Some("fetch" | "xhr") => Kind::Fetch,
                    _ => Kind::Other,
                };
                let ask = Ask { url: &url, page: &page, frame: if kind == Kind::Frame { None } else { frame.as_deref() }, kind, method: "GET" };
                match guard.ask(&ask) {
                    Answer::Allow => json!({}),
                    Answer::Block(why) => {
                        guard.stopped("1", &url, &why);
                        json!({ "block": why.rule })
                    }
                    Answer::StandIn(why, with) => {
                        guard.stopped("1", &url, &why);
                        json!({ "block": why.rule, "mime": with.mime, "body": with.body })
                    }
                }
            }
            Some("answer") => serde_json::from_value(asked["look"].clone()).ok().and_then(|look| guard.answer(&page, frame.as_deref().unwrap_or(&page), look)).into(),
            Some("count") => json!(guard.count("1")),
            _ => Value::Null,
        };
        println!("{said}");
    }
    _ = std::fs::remove_dir_all(folder);
}

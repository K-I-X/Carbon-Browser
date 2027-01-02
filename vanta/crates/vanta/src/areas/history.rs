use crate::{app::app, window::Window};
use anyhow::Result;
use serde_json::Value;
use std::rc::Rc;
use vanta_core::{api::history::HistoryCmd, store::history};

/// What a list can ask for at once.
const MOST: u32 = 500;

pub async fn run(_: &Rc<Window>, cmd: HistoryCmd) -> Result<Value> {
    let (text, after, limit) = match cmd {
        HistoryCmd::List { after, limit } => (String::new(), after, limit),
        HistoryCmd::Search { text, after, limit } => (text, after, limit),
        HistoryCmd::Delete { visits } => {
            app().stored(move |db| history::delete(db, &visits)).await?;
            return Ok(Value::Null);
        }
        HistoryCmd::Clear { from, to } => {
            app().stored(move |db| history::clear(db, from, to.unwrap_or(f64::MAX))).await?;
            return Ok(Value::Null);
        }
    };
    let found = app().stored(move |db| history::search(db, &text, after.as_ref(), limit.min(MOST))).await?;
    Ok(serde_json::to_value(found)?)
}

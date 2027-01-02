//! The settings that aren't as they came.
use super::{Db, Error, Text, readable};
use crate::api::settings::Values;
use serde_json::Value;

pub fn load(db: &mut Db) -> Result<Values, Error> {
    let mut query = db.prepare("SELECT key, value FROM settings")?;
    let rows = query.query_map([], |r| {
        let Text(text) = r.get(1)?;
        // What isn't JSON goes on as the text it is, and `Settings::load` names it when it can't be used.
        Ok((r.get(0)?, serde_json::from_str(&text).unwrap_or(Value::String(text))))
    })?;
    Ok(readable(rows)?.into_iter().collect())
}

/// The rows of a `settings::Change`. `None` is back to what the setting came with.
pub fn save(db: &mut Db, rows: &[(String, Option<Value>)]) -> Result<(), Error> {
    let change = db.transaction()?;
    for (key, value) in rows {
        match value {
            Some(value) => change.execute("INSERT OR REPLACE INTO settings VALUES (?, ?)", (key, value.to_string()))?,
            None => change.execute("DELETE FROM settings WHERE key = ?", [key])?,
        };
    }
    change.commit()?;
    Ok(())
}

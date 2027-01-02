//! The open windows, tabs, folders, splits and Spaces, and what was closed.
use super::{Db, Error};
use crate::tabs::{Saved, Table, Unsaved};
use serde::de::DeserializeOwned;

fn name(table: Table) -> &'static str {
    match table {
        Table::Windows => "windows",
        Table::Tabs => "tabs",
        Table::Folders => "folders",
        Table::Splits => "splits",
        Table::Spaces => "spaces",
        Table::Closed => "closed",
    }
}

/// What a row holds that can't be read is left where it is and named in `problems`; the rest still opens.
pub fn load(db: &mut Db) -> Result<Saved, Error> {
    fn list<T: DeserializeOwned>(db: &Db, table: Table, problems: &mut Vec<String>) -> Result<Vec<T>, Error> {
        let table = name(table);
        let mut query = db.prepare(&format!("SELECT id, data FROM {table} ORDER BY position, rowid"))?;
        let rows = query.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        let mut list = vec![];
        for row in rows {
            let (id, data) = row?;
            match serde_json::from_str(&data) {
                Ok(one) => list.push(one),
                Err(error) => problems.push(format!("{table} {id}: {error}")),
            }
        }
        Ok(list)
    }
    let mut problems = vec![];
    Ok(Saved {
        windows: list(db, Table::Windows, &mut problems)?,
        tabs: list(db, Table::Tabs, &mut problems)?,
        folders: list(db, Table::Folders, &mut problems)?,
        splits: list(db, Table::Splits, &mut problems)?,
        spaces: list(db, Table::Spaces, &mut problems)?,
        closed: list(db, Table::Closed, &mut problems)?,
        problems,
    })
}

/// Writes all of it or none of it.
pub fn save(db: &mut Db, unsaved: &Unsaved) -> Result<(), Error> {
    let change = db.transaction()?;
    for row in &unsaved.rows {
        let table = name(row.table);
        match &row.data {
            Some(data) => change
                .prepare_cached(&format!("INSERT OR REPLACE INTO {table} (id, position, data) VALUES (?, ?, ?)"))?
                .execute((&row.id, row.position, data))?,
            None => change.prepare_cached(&format!("DELETE FROM {table} WHERE id = ?"))?.execute([&row.id])?,
        };
    }
    change.commit()?;
    Ok(())
}

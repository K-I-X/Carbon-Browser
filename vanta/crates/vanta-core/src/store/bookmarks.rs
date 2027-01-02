//! Bookmarks, in folders that nest. Two folders are always there: `bar` and `other`.
use super::{Db, Error, Text, readable};
use crate::{
    api::{Id, bookmarks::Bookmark},
    new_id,
};
use rusqlite::{OptionalExtension, Row};
use std::collections::HashSet;

const GONE: &str = "That bookmark is already gone.";
const NO_FOLDER: &str = "That folder is already gone.";
const FIXED: &str = "This folder is always there.";
const COLUMNS: &str = "id, parent, title, url, icon, tags, space, added";

/// Bookmarks that were removed, with their places, to put them back.
#[derive(Debug, Clone, Default)]
pub struct Removed(Vec<(i64, Bookmark)>);

/// Only its id and its folder have to be right. What is in a folder must stay within reach when its name is damaged.
fn bookmark(r: &Row) -> rusqlite::Result<Bookmark> {
    let text = |at| r.get::<_, Option<Text>>(at).ok().flatten().map(|Text(text)| text);
    Ok(Bookmark {
        id: r.get(0)?,
        parent: r.get(1)?,
        title: text(2).unwrap_or_default(),
        url: text(3),
        icon: text(4),
        tags: text(5).and_then(|tags| serde_json::from_str(&tags).ok()).unwrap_or_default(),
        space: text(6),
        added: r.get(7).unwrap_or_default(),
    })
}

fn is_root(id: &str) -> bool {
    id == "bar" || id == "other"
}

/// Every bookmark and folder. What is in the same folder comes in its order.
pub fn all(db: &mut Db) -> Result<Vec<Bookmark>, Error> {
    let mut query = db.prepare_cached(&format!("SELECT {COLUMNS} FROM bookmarks ORDER BY parent, position"))?;
    readable(query.query_map([], bookmark)?)
}

/// What is in a folder, in order.
fn inside(db: &Db, folder: &str) -> Result<Vec<Id>, Error> {
    let mut query = db.prepare_cached("SELECT id FROM bookmarks WHERE parent = ? ORDER BY position")?;
    readable(query.query_map([folder], |r| r.get(0))?)
}

/// The bookmark and the folders it is in, outermost last. Empty when it isn't there. There is an end to the depth, here and
/// in `remove`, because in a damaged file folders can be inside each other.
fn path(db: &Db, id: &str) -> Result<Vec<Id>, Error> {
    let mut query = db.prepare_cached(
        "WITH RECURSIVE up (id, parent, depth) AS (
            SELECT id, parent, 0 FROM bookmarks WHERE id = ? UNION
            SELECT b.id, b.parent, depth + 1 FROM bookmarks b JOIN up ON b.id = up.parent WHERE depth < 1000
         ) SELECT id FROM up ORDER BY depth",
    )?;
    readable(query.query_map([id], |r| r.get(0))?)
}

fn put_in_order(db: &Db, ids: &[Id]) -> Result<(), Error> {
    for (n, id) in ids.iter().enumerate() {
        db.prepare_cached("UPDATE bookmarks SET position = ?1 WHERE id = ?2 AND position <> ?1")?.execute((n as i64, id))?;
    }
    Ok(())
}

/// Whether it is there, and whether it is a folder.
fn look(db: &Db, id: &str) -> Result<Option<bool>, Error> {
    Ok(db.query_row("SELECT url IS NULL FROM bookmarks WHERE id = ?", [id], |r| r.get(0)).optional()?)
}

fn check_folder(db: &Db, id: &str) -> Result<(), Error> {
    if look(db, id)? == Some(true) { Ok(()) } else { Err(Error::refused(NO_FOLDER)) }
}

fn insert(db: &Db, b: &Bookmark, position: i64) -> Result<(), Error> {
    let tags = serde_json::to_string(&b.tags).unwrap_or_else(|_| "[]".into());
    db.prepare_cached(&format!("INSERT INTO bookmarks ({COLUMNS}, position) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"))?
        .execute((&b.id, &b.parent, &b.title, &b.url, &b.icon, tags, &b.space, b.added, position))?;
    Ok(())
}

/// Adds one when its `id` is empty, last in its `parent` (`other` without one). Otherwise changes the one with that id;
/// to change where it is, use `move_to`. Returns it as it is kept.
pub fn save(db: &mut Db, new: &Bookmark) -> Result<Bookmark, Error> {
    let mut b = new.clone();
    b.title = b.title.trim().into();
    b.url = b.url.map(|u| u.trim().to_string());
    if b.url.as_deref() == Some("") {
        return Err(Error::refused("A bookmark needs an address."));
    }
    let mut tags: Vec<String> = vec![];
    for tag in b.tags.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
        if !tags.iter().any(|t| t.to_lowercase() == tag.to_lowercase()) {
            tags.push(tag.into());
        }
    }
    b.tags = tags;
    let change = db.transaction()?;
    if b.id.is_empty() {
        let parent = b.parent.take().unwrap_or_else(|| "other".into());
        check_folder(&change, &parent)?;
        let last = inside(&change, &parent)?.len() as i64;
        (b.id, b.parent) = (new_id(), Some(parent));
        insert(&change, &b, last)?;
    } else {
        if is_root(&b.id) {
            return Err(Error::refused(FIXED));
        }
        let folder = look(&change, &b.id)?.ok_or_else(|| Error::refused(GONE))?;
        if folder != b.url.is_none() {
            return Err(Error::refused("A bookmark can't become a folder, or a folder a bookmark."));
        }
        let tags = serde_json::to_string(&b.tags).unwrap_or_else(|_| "[]".into());
        change.execute(
            "UPDATE bookmarks SET title = ?, url = ?, icon = ?, tags = ?, space = ? WHERE id = ?",
            (&b.title, &b.url, &b.icon, tags, &b.space, &b.id),
        )?;
        b = change.query_row(&format!("SELECT {COLUMNS} FROM bookmarks WHERE id = ?"), [&b.id], bookmark)?;
    }
    change.commit()?;
    Ok(b)
}

/// Moves bookmarks and folders into a folder, in front of `before` or to the end.
pub fn move_to(db: &mut Db, ids: &[Id], parent: &str, before: Option<&str>) -> Result<(), Error> {
    let change = db.transaction()?;
    check_folder(&change, parent)?;
    if path(&change, parent)?.iter().any(|folder| ids.contains(folder)) {
        return Err(Error::refused("A folder can't go inside itself."));
    }
    for id in ids {
        if is_root(id) {
            return Err(Error::refused(FIXED));
        }
        if look(&change, id)?.is_none() {
            return Err(Error::refused(GONE));
        }
    }
    let old = inside(&change, parent)?;
    // In front of one that moves along means in front of the next one that doesn't.
    let at = before.and_then(|b| old.iter().skip_while(|id| *id != b).find(|id| !ids.contains(id)));
    let mut list: Vec<Id> = old.iter().filter(|id| !ids.contains(id)).cloned().collect();
    let at = at.and_then(|at| list.iter().position(|id| id == at)).unwrap_or(list.len());
    list.splice(at..at, ids.iter().cloned());
    for id in ids {
        change.execute("UPDATE bookmarks SET parent = ? WHERE id = ?", (parent, id))?;
    }
    put_in_order(&change, &list)?;
    change.commit()?;
    Ok(())
}

/// Removes bookmarks, and folders with everything in them. What was removed can be put back.
pub fn remove(db: &mut Db, ids: &[Id]) -> Result<Removed, Error> {
    if ids.iter().any(|id| is_root(id)) {
        return Err(Error::refused(FIXED));
    }
    let change = db.transaction()?;
    let (mut removed, mut parents) = (vec![], HashSet::new());
    for id in ids {
        // What goes along with its folder isn't removed a second time.
        let above = path(&change, id)?;
        if above.iter().skip(1).any(|folder| folder != id && ids.contains(folder)) {
            continue;
        }
        parents.extend(above.get(1).cloned());
        let mut query = change.prepare_cached(&format!(
            "WITH RECURSIVE under (id, depth) AS (
                SELECT id, 0 FROM bookmarks WHERE id = ? UNION ALL
                SELECT b.id, depth + 1 FROM bookmarks b JOIN under ON b.parent = under.id WHERE depth < 1000
             ) SELECT {COLUMNS}, position, depth FROM bookmarks JOIN under USING (id)"
        ))?;
        let rows = query.query_map([id], |r| Ok((r.get::<_, i64>(9)?, r.get(8)?, bookmark(r)?)))?;
        removed.extend(rows.collect::<Result<Vec<_>, _>>()?);
    }
    for (_, _, b) in removed.iter().filter(|(depth, ..)| *depth == 0) {
        // Takes what is inside along, by the table's own rule.
        change.execute("DELETE FROM bookmarks WHERE id = ?", [&b.id])?;
    }
    for parent in &parents {
        put_in_order(&change, &inside(&change, parent)?)?;
    }
    change.commit()?;
    // Folders before what is in them, and from the first place to the last, so each place is right again when its turn
    // comes.
    removed.sort_by_key(|(depth, position, _)| (*depth, *position));
    Ok(Removed(removed.into_iter().map(|(_, position, b)| (position, b)).collect()))
}

/// Undoes `remove`. What was in a folder that is gone by now goes to `other`.
pub fn put_back(db: &mut Db, removed: &Removed) -> Result<(), Error> {
    let change = db.transaction()?;
    for (position, b) in &removed.0 {
        if look(&change, &b.id)?.is_some() {
            continue;
        }
        let mut b = b.clone();
        let parent = b.parent.take().filter(|p| matches!(look(&change, p), Ok(Some(true)))).unwrap_or_else(|| "other".into());
        let mut list = inside(&change, &parent)?;
        list.insert((*position as usize).min(list.len()), b.id.clone());
        b.parent = Some(parent);
        insert(&change, &b, *position)?;
        put_in_order(&change, &list)?;
    }
    change.commit()?;
    Ok(())
}

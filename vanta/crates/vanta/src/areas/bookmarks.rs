use crate::{app::app, window::Window};
use anyhow::{Context, Result};
use serde_json::Value;
use std::{cell::RefCell, rc::Rc};
use vanta_core::{
    api::{Id, bookmarks::BookmarksCmd},
    new_id,
    store::bookmarks::{self, Removed},
};

/// How many removals can be undone.
const UNDO: usize = 20;

thread_local! {
    static REMOVED: RefCell<Vec<(Id, Removed)>> = const { RefCell::new(vec![]) };
}

pub async fn run(_: &Rc<Window>, cmd: BookmarksCmd) -> Result<Value> {
    let reply = match cmd {
        BookmarksCmd::All => return Ok(serde_json::to_value(app().stored(bookmarks::all).await?)?),
        BookmarksCmd::Save { mut bookmark } => {
            if bookmark.id.is_empty() {
                bookmark.added = crate::app::now();
            }
            serde_json::to_value(app().stored(move |db| bookmarks::save(db, &bookmark)).await?)?
        }
        BookmarksCmd::Move { ids, parent, before } => {
            app().stored(move |db| bookmarks::move_to(db, &ids, &parent, before.as_deref())).await?;
            Value::Null
        }
        BookmarksCmd::Remove { ids } => {
            let removed = app().stored(move |db| bookmarks::remove(db, &ids)).await?;
            let id = new_id();
            REMOVED.with_borrow_mut(|all| {
                all.push((id.clone(), removed));
                let over = all.len().saturating_sub(UNDO);
                all.drain(..over);
            });
            id.into()
        }
        BookmarksCmd::PutBack { removed: id } => {
            let found = REMOVED.with_borrow(|all| all.iter().find(|(other, _)| *other == id).map(|(_, removed)| removed.clone()));
            let removed = found.context("That can't be undone any more.")?;
            app().stored(move |db| bookmarks::put_back(db, &removed)).await?;
            REMOVED.with_borrow_mut(|all| all.retain(|(other, _)| *other != id));
            Value::Null
        }
    };
    app().tell_all("bookmarks.changed", &());
    Ok(reply)
}

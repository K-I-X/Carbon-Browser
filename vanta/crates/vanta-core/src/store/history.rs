//! Where the person has been. A page is kept once, with every visit to it.
use super::{Db, Error, Text, favicons, readable};
use crate::{
    address::{frecency, show_text},
    api::{
        Millis,
        history::{Page, Visit},
    },
    text::fold,
};
use rusqlite::{OptionalExtension, Row, ToSql, params_from_iter};
use std::collections::HashSet;
use url::Url;

const MOST_WORDS: usize = 8;
/// Longer addresses aren't kept. A page can go to one of megabytes again and again, and each would be a visit.
const LONGEST: usize = 8 << 10;

/// The address as it is kept, or `None` for one that isn't: VANTA's own pages, `data:` and the like.
fn kept(url: &str) -> Option<String> {
    let mut url = Url::parse(url).ok().filter(|u| url.len() <= LONGEST && matches!(u.scheme(), "http" | "https" | "file"))?;
    // A password in an address must not end up in a file, or in the suggestions.
    if !url.username().is_empty() || url.password().is_some() {
        url.set_username("").ok()?;
        url.set_password(None).ok()?;
    }
    Some(url.into())
}

fn find(title: &str, url: &str) -> String {
    fold(&format!("{title} {}", show_text(url)))
}

/// Notes a visit. `typed`: the address was typed or picked in the address bar. False when this address isn't kept.
/// Never call it for a Ghost window.
pub fn record(db: &mut Db, url: &str, title: &str, typed: bool, at: Millis) -> Result<bool, Error> {
    let Some(url) = kept(url) else { return Ok(false) };
    let change = db.transaction()?;
    let page: i64 = change
        .prepare_cached(
            "INSERT INTO pages (url, title, find, visits, typed, last) VALUES (?1, ?2, ?3, 1, ?4, ?5)
             ON CONFLICT (url) DO UPDATE SET visits = visits + 1, typed = typed + ?4, last = max(last, ?5),
                title = iif(?2 = '', title, ?2), find = iif(?2 = '', find, ?3)
             RETURNING id",
        )?
        .query_row((&url, title, find(title, &url), typed, at), |r| r.get(0))?;
    change.prepare_cached("INSERT INTO visits (page, at, typed) VALUES (?, ?, ?)")?.execute((page, at, typed))?;
    change.commit()?;
    Ok(true)
}

/// The title usually comes after the visit, and may change.
pub fn title(db: &mut Db, url: &str, title: &str) -> Result<(), Error> {
    if let Some(url) = kept(url).filter(|_| !title.is_empty()) {
        db.execute("UPDATE pages SET title = ?, find = ? WHERE url = ?", (title, find(title, &url), url))?;
    }
    Ok(())
}

pub fn icon(db: &mut Db, url: &str, icon: &str) -> Result<(), Error> {
    if let Some(url) = kept(url) {
        db.execute("UPDATE pages SET icon = ? WHERE url = ?", (icon, url))?;
    }
    Ok(())
}

/// What was typed as the words to look for, the way `find` has them.
fn words(text: &str) -> Vec<String> {
    let text = fold(text);
    let word = |w: &str| w.trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.").to_string();
    text.split_whitespace().map(word).filter(|w| !w.is_empty()).take(MOST_WORDS).collect()
}

/// A condition that every word is in `find`, to go with the words as parameters.
fn has_all(words: &[String]) -> String {
    words.iter().map(|_| "instr(find, ?) > 0").chain(["1"]).collect::<Vec<_>>().join(" AND ")
}

/// Visits that have all the words, newest first. Empty text finds every visit. `after` is the last one of the page
/// before, to go on from there.
pub fn search(db: &mut Db, text: &str, after: Option<&Visit>, limit: u32) -> Result<Vec<Visit>, Error> {
    let words = words(text);
    let mut values: Vec<&dyn ToSql> = words.iter().map(|w| w as &dyn ToSql).collect();
    let from = if let Some(visit) = &after {
        values.extend([&visit.at as &dyn ToSql, &visit.id]);
        "AND (at, visits.id) < (?, ?)"
    } else {
        ""
    };
    values.push(&limit);
    let mut query = db.prepare_cached(&format!(
        "SELECT visits.id, url, title, icon, at FROM visits JOIN pages ON pages.id = page
         WHERE {} {from} ORDER BY at DESC, visits.id DESC LIMIT ?",
        has_all(&words)
    ))?;
    let visit = |r: &Row| Ok(Visit { id: r.get(0)?, url: r.get::<_, Text>(1)?.0, title: r.get::<_, Text>(2)?.0, icon: r.get(3).unwrap_or_default(), at: r.get(4)? });
    readable(query.query_map(params_from_iter(values), visit)?)
}

/// The pages that have all the words, the ones that matter most first. For suggestions; with empty text, the pages that
/// matter most of all.
// shortcut: reads every page, 20 ms for 100,000; a trigram index when somebody's history is ten times that
pub fn matching(db: &mut Db, text: &str, now: Millis, limit: usize) -> Result<Vec<Page>, Error> {
    let words = words(text);
    let mut query = db.prepare_cached(&format!("SELECT id, visits, typed, last FROM pages WHERE {}", has_all(&words)))?;
    let worth = |r: &Row| Ok((frecency(r.get(1)?, r.get(2)?, r.get(3)?, now), r.get::<_, i64>(0)?));
    let mut found: Vec<(f64, i64)> = readable(query.query_map(params_from_iter(&words), worth)?)?;
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.truncate(limit);
    let mut query = db.prepare_cached("SELECT url, title, icon, visits, typed, last FROM pages WHERE id = ?")?;
    let page = |r: &Row| {
        Ok(Page { url: r.get::<_, Text>(0)?.0, title: r.get::<_, Text>(1)?.0, icon: r.get(2).unwrap_or_default(), visits: r.get(3)?, typed: r.get(4)?, last: r.get(5)? })
    };
    readable(found.into_iter().map(|(_, id)| query.query_row([id], page)))
}

/// Forgets these visits, by `Visit.id`.
pub fn delete(db: &mut Db, visits: &[i64]) -> Result<(), Error> {
    let change = db.transaction()?;
    let mut pages = HashSet::new();
    for id in visits {
        let page: Option<i64> = change.prepare_cached("DELETE FROM visits WHERE id = ? RETURNING page")?.query_row([id], |r| r.get(0)).optional()?;
        pages.extend(page);
    }
    recount(&change, &pages)?;
    change.commit()?;
    wipe(db)
}

/// Forgets every visit from one moment up to another.
pub fn clear(db: &mut Db, from: Millis, to: Millis) -> Result<(), Error> {
    let change = db.transaction()?;
    let pages: HashSet<i64> = change
        .prepare("DELETE FROM visits WHERE at >= ? AND at < ? RETURNING page")?
        .query_map([from, to], |r| r.get(0))?
        .collect::<Result<_, _>>()?;
    recount(&change, &pages)?;
    favicons::sweep(&change)?;
    change.commit()?;
    wipe(db)
}

/// Makes the sums of these pages true again. A page without visits is gone.
fn recount(db: &Db, pages: &HashSet<i64>) -> Result<(), Error> {
    for page in pages {
        db.prepare_cached(
            "UPDATE pages SET (visits, typed, last) = (SELECT count(*), total(typed), ifnull(max(at), 0) FROM visits WHERE page = ?1) WHERE id = ?1",
        )?
        .execute([page])?;
        db.prepare_cached("DELETE FROM pages WHERE id = ? AND visits = 0")?.execute([page])?;
    }
    Ok(())
}

/// Takes what was deleted out of the write-ahead log too.
fn wipe(db: &Db) -> Result<(), Error> {
    db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
    Ok(())
}

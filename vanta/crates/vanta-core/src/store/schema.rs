//! What the file looks like, and how an old one becomes a new one.
use super::{Db, Error, Kind, Opened};
use std::{path::Path, time::Duration};

/// Each step brings the file from one number to the next. They only ever grow: a step that was released is never
/// changed, because there are files that have been through it.
pub(super) const STEPS: &[&str] = &["
    CREATE TABLE about (key TEXT PRIMARY KEY, value) WITHOUT ROWID;

    CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;

    -- The session. Each row is one thing as JSON, so it gains a field without a step here.
    CREATE TABLE windows (id TEXT PRIMARY KEY, position INTEGER NOT NULL, data TEXT NOT NULL);
    CREATE TABLE tabs (id TEXT PRIMARY KEY, position INTEGER NOT NULL, data TEXT NOT NULL);
    CREATE TABLE folders (id TEXT PRIMARY KEY, position INTEGER NOT NULL, data TEXT NOT NULL);
    CREATE TABLE splits (id TEXT PRIMARY KEY, position INTEGER NOT NULL, data TEXT NOT NULL);
    CREATE TABLE spaces (id TEXT PRIMARY KEY, position INTEGER NOT NULL, data TEXT NOT NULL);
    CREATE TABLE closed (id TEXT PRIMARY KEY, position INTEGER NOT NULL, data TEXT NOT NULL);

    -- `find` is the title and the address in small letters without accents.
    CREATE TABLE pages (
        id INTEGER PRIMARY KEY,
        url TEXT NOT NULL UNIQUE,
        title TEXT NOT NULL,
        find TEXT NOT NULL,
        icon TEXT,
        visits INTEGER NOT NULL DEFAULT 0,
        typed INTEGER NOT NULL DEFAULT 0,
        last REAL NOT NULL DEFAULT 0
    );
    CREATE TABLE visits (
        id INTEGER PRIMARY KEY,
        page INTEGER NOT NULL REFERENCES pages (id) ON DELETE CASCADE,
        at REAL NOT NULL,
        typed INTEGER NOT NULL
    );
    CREATE INDEX visits_at ON visits (at);
    CREATE INDEX visits_page ON visits (page);

    CREATE TABLE bookmarks (
        id TEXT PRIMARY KEY,
        parent TEXT REFERENCES bookmarks (id) ON DELETE CASCADE,
        position INTEGER NOT NULL,
        title TEXT NOT NULL,
        url TEXT,
        icon TEXT,
        tags TEXT NOT NULL,
        space TEXT,
        added REAL NOT NULL
    );
    CREATE INDEX bookmarks_parent ON bookmarks (parent, position);
    INSERT INTO bookmarks (id, position, title, tags, added) VALUES ('bar', 0, 'Bookmarks bar', '[]', 0), ('other', 1, 'Other bookmarks', '[]', 0);

    CREATE TABLE favicons (hash TEXT PRIMARY KEY, data BLOB NOT NULL);
", "
    CREATE TABLE downloads (id TEXT PRIMARY KEY, started REAL NOT NULL, data TEXT NOT NULL);
", "
    -- What the person decided about searching, each part as JSON. Keys for outside services are in here too, sealed by Windows.
    CREATE TABLE search (name TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
    -- VANTA Search is what a new profile searches with. Whoever was here before had Google unless they chose, and keeps it.
    INSERT INTO settings SELECT 'search.engine', '\"google\"' WHERE EXISTS (SELECT 1 FROM spaces) ON CONFLICT DO NOTHING;
"];

/// Opens the file and brings it up to date. The caller deals with a damaged or a newer one.
pub(super) fn ready(path: &Path) -> Result<(Db, Opened), Error> {
    let mut db = Db::open(path)?;
    // A virus scanner or a backup may hold the file for a moment.
    db.busy_timeout(Duration::from_secs(3))?;
    // Looked at before anything is written: a newer VANTA's file must stay as it is.
    let version: usize = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version > STEPS.len() {
        return Err(Kind::Newer.into());
    }
    prepare(&db)?;
    for (n, step) in STEPS.iter().enumerate().skip(version) {
        let change = db.transaction()?;
        change.execute_batch(step)?;
        change.pragma_update(None, "user_version", n + 1)?;
        change.commit()?;
    }
    // How many runs in a row didn't end properly, the last one included.
    let crashes: u32 = db.query_row("SELECT value FROM about WHERE key = 'running'", [], |r| r.get(0)).unwrap_or(0);
    if crashes > 0 {
        // Only then, because it reads the whole file.
        let found: String = db.query_row("PRAGMA quick_check(1)", [], |r| r.get(0))?;
        if found != "ok" {
            return Err(Error::new(Kind::Damaged, found));
        }
    }
    mark(&db, crashes.saturating_add(1))?;
    Ok((db, Opened { trouble: None, crashed: crashes > 0, crashes, first: version == 0 }))
}

pub(super) fn prepare(db: &Db) -> Result<(), Error> {
    // With the log, a crash of VANTA loses nothing and a power cut at most the last moment; the file stays whole.
    // `secure_delete`: what the person deletes from their history is overwritten, not just unlinked.
    db.execute_batch("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON; PRAGMA secure_delete = ON;")?;
    Ok(())
}

/// Notes that VANTA runs, for the which time in a row without a proper end, or 0 when it has ended.
pub(super) fn mark(db: &Db, running: u32) -> Result<(), Error> {
    db.execute("INSERT OR REPLACE INTO about VALUES ('running', ?)", [running])?;
    Ok(())
}

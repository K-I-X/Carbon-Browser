//! Icons of websites, each kept once however many pages use it. Tabs, history and bookmarks name one as
//! `/favicon/<hash>`.
use super::{Db, Error, Kind};
use rusqlite::OptionalExtension;
use sha2::{Digest, Sha256};

/// More than any real icon. A page decides what it sends here, so there has to be an end.
pub const LARGEST: usize = 256 * 1024;

/// The name of an icon.
pub fn hash(bytes: &[u8]) -> String {
    // Half of it is still far beyond what could ever be the same by chance or on purpose.
    Sha256::digest(bytes)[..16].iter().map(|b| format!("{b:02x}")).collect()
}

pub fn save(db: &mut Db, hash: &str, bytes: &[u8]) -> Result<(), Error> {
    if bytes.len() > LARGEST {
        return Err(Error::new(Kind::Other, format!("an icon of {} bytes is too large to keep", bytes.len())));
    }
    let new = db.execute("INSERT OR IGNORE INTO favicons VALUES (?, ?)", (hash, bytes))? > 0;
    // A site can draw another one every second. The newest stay: what uses them may not be written yet.
    let count = db.last_insert_rowid();
    if new && count % 100 == 0 {
        sweep_up_to(db, count - 100)?;
    }
    Ok(())
}

pub fn get(db: &mut Db, hash: &str) -> Result<Option<Vec<u8>>, Error> {
    Ok(db.query_row("SELECT data FROM favicons WHERE hash = ?", [hash], |r| r.get(0)).optional()?)
}

/// Deletes the icons nothing uses any more.
pub(super) fn sweep(db: &Db) -> Result<usize, Error> {
    sweep_up_to(db, i64::MAX)
}

fn sweep_up_to(db: &Db, last: i64) -> Result<usize, Error> {
    Ok(db.execute(
        "DELETE FROM favicons WHERE rowid <= ? AND '/favicon/' || hash NOT IN (
            SELECT icon FROM pages WHERE icon IS NOT NULL
            UNION SELECT icon FROM bookmarks WHERE icon IS NOT NULL
            UNION SELECT data ->> '$.icon' FROM tabs WHERE json_valid(data) AND data ->> '$.icon' IS NOT NULL
         ) AND NOT EXISTS (SELECT 1 FROM closed WHERE instr(data, hash))",
        [last],
    )?)
}

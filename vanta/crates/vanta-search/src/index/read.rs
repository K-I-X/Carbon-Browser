//! Reads the index. Opening takes a millisecond or two and keeps nothing in memory but what SQLite caches.
use super::{
    Collection, FORMAT, Holds, KINDS, MARK, Trouble, unpack,
    write::{Extra, key},
};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, params};
use std::path::Path;
use vanta_core::api::{
    Millis,
    search::{Picture, SearchKind, Spot},
};

pub struct Reader {
    db: Connection,
}

/// A document without its text, which is read by itself: most documents that are looked at are never shown.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Entry {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub names: Vec<String>,
    pub kind: SearchKind,
    pub language: Option<String>,
    pub region: Option<String>,
    /// What the site calls itself, and its host without `www.`.
    pub site: String,
    pub host: String,
    pub collection: String,
    /// Empty when it is the collection's.
    pub licence: String,
    pub date: Option<Millis>,
    pub standing: f64,
    pub official: bool,
    pub adult: Option<bool>,
    /// How many words the text has.
    pub size: u32,
    /// See `near`. Only for texts of 24 words and more.
    pub print: u64,
    pub short: String,
    pub facts: Vec<(String, String)>,
    pub website: String,
    pub place: Option<Spot>,
    pub picture: Option<Picture>,
    pub length: Option<u32>,
}

/// A word of the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Known {
    pub word: String,
    pub docs: u32,
    /// It is part of a title or a name.
    pub named: bool,
    /// As people write it, when that isn't `word`.
    pub shown: Option<String>,
}

const ENTRY: &str = "SELECT d.id, d.url, d.title, d.names, d.kind, d.language, d.region, s.name, s.host, d.collection, d.licence, d.date, \
    d.standing, d.official, d.adult, d.size, d.extra, d.print FROM docs d JOIN sites s ON s.id = d.site";

impl Reader {
    pub fn open(path: &Path) -> Result<Reader, Trouble> {
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
        // The file may have been downloaded: nothing in it may run anything.
        db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON; PRAGMA cache_size=-8192; PRAGMA mmap_size=268435456; PRAGMA temp_store=MEMORY;")?;
        let number = |name: &str| db.query_row(&format!("PRAGMA {name}"), [], |r| r.get::<_, i32>(0));
        if number("application_id")? != MARK {
            return Err(Trouble("This file is not an index of VANTA Search.".into()));
        }
        if number("user_version")? != FORMAT {
            return Err(Trouble("This index was made for another version of VANTA.".into()));
        }
        if db.query_row("SELECT 1 FROM meta WHERE name = 'built'", [], |_| Ok(())).optional()?.is_none() {
            return Err(Trouble("This index was never finished.".into()));
        }
        Ok(Reader { db })
    }

    /// The numbers of documents that fit an FTS5 question, the ones with the best standing first. Stops as soon as it has
    /// enough, so the most common words cost nothing.
    pub fn first(&self, question: &str, most: usize) -> Result<Vec<i64>, Trouble> {
        let mut ask = self.db.prepare_cached("SELECT rowid FROM found WHERE found MATCH ? ORDER BY rowid LIMIT ?")?;
        Ok(ask.query_map(params![question, most as i64], |r| r.get(0))?.collect::<Result<_, _>>()?)
    }

    /// The same among the documents with the best standing only, for words that are everywhere but seldom together.
    pub fn best(&self, question: &str, most: usize) -> Result<Vec<i64>, Trouble> {
        let end: Option<String> = self.db.prepare_cached("SELECT value FROM meta WHERE name = 'best'")?.query_row([], |r| r.get(0)).optional()?;
        let Some(end) = end.and_then(|e| e.parse::<i64>().ok()) else { return self.first(question, most) };
        let mut ask = self.db.prepare_cached("SELECT rowid FROM found WHERE found MATCH ? AND rowid <= ? ORDER BY rowid LIMIT ?")?;
        Ok(ask.query_map(params![question, end, most as i64], |r| r.get(0))?.collect::<Result<_, _>>()?)
    }

    /// The ones where the words stand most often and are rarest first. Looks at all that fit, so only for words that aren't
    /// everywhere.
    pub fn fitting(&self, question: &str, most: usize) -> Result<Vec<i64>, Trouble> {
        let mut ask = self.db.prepare_cached(
            "SELECT rowid FROM found WHERE found MATCH ? ORDER BY bm25(found, 12.0, 5.0, 1.0, 4.0, 2.0, 0.0) LIMIT ?",
        )?;
        Ok(ask.query_map(params![question, most as i64], |r| r.get(0))?.collect::<Result<_, _>>()?)
    }

    pub fn entry(&self, id: i64) -> Result<Option<Entry>, Trouble> {
        let mut ask = self.db.prepare_cached(&format!("{ENTRY} WHERE d.id = ?"))?;
        Ok(ask.query_row([id], entry).optional()?)
    }

    pub fn by_url(&self, url: &str) -> Result<Option<Entry>, Trouble> {
        let mut ask = self.db.prepare_cached(&format!("{ENTRY} WHERE d.key = ?"))?;
        Ok(ask.query_row([key(url)], entry).optional()?)
    }

    pub fn text(&self, id: i64) -> Result<String, Trouble> {
        let mut ask = self.db.prepare_cached("SELECT text FROM docs WHERE id = ?")?;
        Ok(ask.query_row([id], |r| Ok(unpack(r.get_ref(0)?))).optional()?.unwrap_or_default())
    }

    /// The best standing any document of a site has. `None` for a site that isn't in the index.
    pub fn site_standing(&self, host: &str) -> Result<Option<f64>, Trouble> {
        let mut ask = self.db.prepare_cached("SELECT standing FROM sites WHERE host = ?")?;
        Ok(ask.query_row([host], |r| r.get(0)).optional()?)
    }

    /// Places in a square of this many degrees around a point, in no order, with their latitude and longitude.
    pub fn around(&self, latitude: f64, longitude: f64, degrees: f64, most: usize) -> Result<Vec<(i64, f64, f64)>, Trouble> {
        let mut ask = self.db.prepare_cached(
            "SELECT id, latitude, longitude FROM docs WHERE latitude BETWEEN ?1 - ?3 AND ?1 + ?3 AND longitude BETWEEN ?2 - ?3 AND ?2 + ?3 LIMIT ?4",
        )?;
        Ok(ask.query_map(params![latitude, longitude, degrees, most as i64], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<Result<_, _>>()?)
    }

    /// In how many documents a stem is. A stem in only one counts as none: that is often a typing mistake.
    pub fn docs_with(&self, stem: &str) -> Result<u32, Trouble> {
        let mut ask = self.db.prepare_cached("SELECT docs FROM stems WHERE stem = ?")?;
        Ok(ask.query_row([stem], |r| r.get(0)).optional()?.unwrap_or(0))
    }

    pub fn word(&self, exact: &str) -> Result<Option<Known>, Trouble> {
        let mut ask = self.db.prepare_cached("SELECT word, docs, named, shown FROM words WHERE word = ?")?;
        Ok(ask.query_row([exact], known).optional()?)
    }

    /// Calls `each` with every word that begins like this. They are in the order of the alphabet.
    pub fn words_from(&self, start: &str, mut each: impl FnMut(Known)) -> Result<(), Trouble> {
        let mut ask = self.db.prepare_cached("SELECT word, docs, named, shown FROM words WHERE word >= ?1 AND word < ?1 || char(0x10ffff)")?;
        let mut rows = ask.query([start])?;
        while let Some(row) = rows.next()? {
            each(known(row)?);
        }
        Ok(())
    }

    /// Titles, names and questions that begin with this text in its plain form, best first, with their weight.
    pub fn hints(&self, start: &str, most: usize) -> Result<Vec<(String, f64)>, Trouble> {
        let short = start.chars().count() <= 3;
        let mut ask = self.db.prepare_cached(if short {
            "SELECT h.shown, h.weight FROM starts s JOIN hints h ON h.folded = s.folded WHERE s.start = ?1 ORDER BY s.place LIMIT ?2"
        } else {
            "SELECT shown, weight FROM hints WHERE folded >= ?1 AND folded < ?1 || char(0x10ffff) ORDER BY weight DESC LIMIT ?2"
        })?;
        Ok(ask.query_map(params![start, most as i64], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?)
    }

    /// How many documents there are, as counted when it was finished.
    pub fn documents(&self) -> Result<u32, Trouble> {
        Ok(self.db.prepare_cached("SELECT value FROM meta WHERE name = 'documents'")?.query_row([], |r| r.get::<_, String>(0))?.parse().unwrap_or(0))
    }

    pub fn collection(&self, id: &str) -> Result<Option<Collection>, Trouble> {
        let mut ask = self.db.prepare_cached("SELECT about FROM collections WHERE id = ?")?;
        let about: Option<String> = ask.query_row([id], |r| r.get(0)).optional()?;
        Ok(about.and_then(|a| serde_json::from_str(&a).ok()))
    }

    /// Counts everything, so it takes a moment: ask once and keep it.
    pub fn holds(&self) -> Result<Holds, Trouble> {
        let db = &self.db;
        let list = |question: &str| -> Result<Vec<(String, u64)>, Trouble> {
            let mut ask = db.prepare(question)?;
            Ok(ask.query_map([], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as u64)))?.collect::<Result<_, _>>()?)
        };
        let (documents, oldest, newest): (i64, Option<f64>, Option<f64>) =
            db.query_row("SELECT count(*), min(seen), max(seen) FROM docs", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        let built: String = db.query_row("SELECT value FROM meta WHERE name = 'built'", [], |r| r.get(0))?;
        let mut collections = vec![];
        for (id, documents) in list("SELECT collection, count(*) FROM docs GROUP BY 1 ORDER BY 2 DESC")? {
            collections.push(Collection { documents, id: id.clone(), ..self.collection(&id)?.unwrap_or_default() });
        }
        Ok(Holds {
            documents: documents as u64,
            sites: db.query_row("SELECT count(*) FROM sites", [], |r| r.get::<_, i64>(0))? as u64,
            languages: list("SELECT language, count(*) FROM docs WHERE language IS NOT NULL GROUP BY 1 ORDER BY 2 DESC LIMIT 50")?,
            oldest: oldest.unwrap_or(0.0),
            newest: newest.unwrap_or(0.0),
            built: built.parse().unwrap_or(0.0),
            collections,
        })
    }
}

fn known(row: &Row) -> rusqlite::Result<Known> {
    Ok(Known { word: row.get(0)?, docs: row.get(1)?, named: row.get(2)?, shown: row.get(3)? })
}

fn entry(row: &Row) -> rusqlite::Result<Entry> {
    let names: String = row.get(3)?;
    let extra: Extra = serde_json::from_str(row.get_ref(16)?.as_str().unwrap_or_default()).unwrap_or_default();
    Ok(Entry {
        id: row.get(0)?,
        url: row.get(1)?,
        title: row.get(2)?,
        names: names.lines().map(String::from).collect(),
        kind: KINDS.get(row.get::<_, usize>(4)?).copied().unwrap_or_default(),
        language: row.get(5)?,
        region: row.get(6)?,
        site: row.get(7)?,
        host: row.get(8)?,
        collection: row.get(9)?,
        licence: row.get(10)?,
        date: row.get(11)?,
        standing: row.get(12)?,
        official: row.get(13)?,
        adult: row.get(14)?,
        size: row.get(15)?,
        print: row.get::<_, i64>(17)? as u64,
        short: extra.short,
        facts: extra.facts,
        website: extra.website,
        place: extra.place,
        picture: extra.picture,
        length: extra.length,
    })
}

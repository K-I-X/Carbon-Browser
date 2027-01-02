//! Makes the index, and renews it in steps: what is there stays until a document with the same address replaces it.
use super::{
    Collection, Document, FORMAT, KINDS, LONGEST_TEXT, MARK, Trouble, hash, kind_tag,
    near::{self, Prints},
    pack, site_and_path, unpack,
};
use crate::words::{self, Word};
use rusqlite::{Connection, OptionalExtension, params};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};
use vanta_core::{
    address::show_text,
    api::{Millis, search::SearchKind},
};

const SCHEMA: &str = "
    CREATE TABLE meta(name TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
    CREATE TABLE sites(id INTEGER PRIMARY KEY, host TEXT NOT NULL UNIQUE, name TEXT NOT NULL DEFAULT '', standing REAL NOT NULL DEFAULT 0);
    CREATE TABLE collections(id TEXT PRIMARY KEY, about TEXT NOT NULL) WITHOUT ROWID;
    CREATE TABLE docs(
        id INTEGER PRIMARY KEY, key INTEGER NOT NULL UNIQUE, sum INTEGER NOT NULL, print INTEGER NOT NULL, size INTEGER NOT NULL,
        url TEXT NOT NULL, title TEXT NOT NULL, names TEXT NOT NULL, kind INTEGER NOT NULL, language TEXT, region TEXT,
        site INTEGER NOT NULL, collection TEXT NOT NULL, licence TEXT NOT NULL, date REAL, seen REAL NOT NULL, standing REAL NOT NULL,
        official INTEGER NOT NULL, adult INTEGER, latitude REAL, longitude REAL, extra TEXT NOT NULL,
        -- Last, so reading the others never walks through it. See `pack`.
        text TEXT NOT NULL);
    CREATE INDEX docs_near ON docs(latitude, longitude) WHERE latitude IS NOT NULL;
    CREATE VIRTUAL TABLE found USING fts5(title, heads, body, addr, more, tags, content='', contentless_delete=1, tokenize=\"ascii tokenchars '._+#=-'\");
    CREATE TABLE stems(stem TEXT PRIMARY KEY, docs INTEGER NOT NULL) WITHOUT ROWID;
    CREATE TABLE words(word TEXT PRIMARY KEY, docs INTEGER NOT NULL, named INTEGER NOT NULL, shown TEXT) WITHOUT ROWID;
    CREATE TABLE hints(folded TEXT PRIMARY KEY, shown TEXT NOT NULL, weight REAL NOT NULL) WITHOUT ROWID;
    CREATE TABLE starts(start TEXT NOT NULL, place INTEGER NOT NULL, folded TEXT NOT NULL, PRIMARY KEY(start, place)) WITHOUT ROWID;
";

const LONGEST_TITLE: usize = 300;
const MOST_HINTS: usize = 200_000;
/// Documents written between two commits.
const STEP: u32 = 4000;
/// Enough documents to answer a question of very common words from.
const BEST: u32 = 12_000;

/// What became of a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Added {
    New,
    /// It replaced its older self.
    Changed,
    /// It was there already, word for word. Only the time it was seen changed.
    Same,
    /// Another page says the same and stands higher, so this one was left out. Its address.
    CopyOf(String),
    /// Another page said the same and stood lower, so it is gone now. Its address.
    InsteadOf(String),
    /// It can't go in, and why.
    Refused(&'static str),
}

pub struct Writer {
    db: Connection,
    prints: Prints,
    /// Texts too short for a print, by the hash of their words.
    short: HashMap<i64, i64>,
    next: i64,
    pending: u32,
}

impl Writer {
    /// Goes on with the index at `path`, or begins one. Work on a copy: until `finish` the file isn't ready to be read.
    pub fn open(path: &Path) -> Result<Writer, Trouble> {
        let db = Connection::open(path)?;
        db.execute_batch("PRAGMA page_size=8192; PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF; PRAGMA cache_size=-65536; PRAGMA temp_store=MEMORY;")?;
        let format: i32 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        let mark: i32 = db.query_row("PRAGMA application_id", [], |r| r.get(0))?;
        if format == 0 && mark == 0 {
            db.execute_batch(SCHEMA)?;
            db.execute_batch(&format!("PRAGMA user_version={FORMAT}; PRAGMA application_id={MARK};"))?;
        } else if mark != MARK || format != FORMAT {
            return Err(Trouble(format!("This is not an index of format {FORMAT}. Begin a new one.")));
        }
        let (mut prints, mut short, mut next) = (Prints::default(), HashMap::new(), 1);
        {
            let mut all = db.prepare("SELECT id, print, size, kind FROM docs")?;
            let mut rows = all.query([])?;
            while let Some(row) = rows.next()? {
                let (id, print, size, kind): (i64, i64, i64, usize) = (row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?);
                next = next.max((id & 0xffff_ffff) + 1);
                if has_copies(KINDS[kind.min(KINDS.len() - 1)]) {
                    keep_print(&mut prints, &mut short, id, print, size);
                }
            }
        }
        // Until `finish` a reader has to refuse it.
        db.execute_batch("DELETE FROM meta WHERE name = 'built'; BEGIN")?;
        Ok(Writer { db, prints, short, next, pending: 0 })
    }

    /// Where documents come from. Before the first document of it; again to change its words.
    pub fn collection(&mut self, collection: &Collection) -> Result<(), Trouble> {
        let about = serde_json::to_string(collection).map_err(|e| Trouble(e.to_string()))?;
        self.db.execute("INSERT OR REPLACE INTO collections VALUES(?, ?)", params![collection.id, about])?;
        Ok(())
    }

    /// When the page at this address was last fetched.
    pub fn seen(&self, url: &str) -> Result<Option<Millis>, Trouble> {
        let mut ask = self.db.prepare_cached("SELECT seen FROM docs WHERE key = ?")?;
        Ok(ask.query_row([key(url)], |r| r.get(0)).optional()?)
    }

    pub fn remove(&mut self, url: &str) -> Result<bool, Trouble> {
        let Some(id) = self.id(url)? else { return Ok(false) };
        self.remove_id(id)?;
        Ok(true)
    }

    /// Every address of a collection that was last seen before `time`: gone from it, when the whole collection was just read.
    pub fn not_seen_since(&self, collection: &str, time: Millis) -> Result<Vec<String>, Trouble> {
        let mut ask = self.db.prepare("SELECT url FROM docs WHERE collection = ? AND seen < ?")?;
        let urls = ask.query_map(params![collection, time], |r| r.get(0))?.collect::<Result<_, _>>()?;
        Ok(urls)
    }

    fn id(&self, url: &str) -> Result<Option<i64>, Trouble> {
        let mut ask = self.db.prepare_cached("SELECT id FROM docs WHERE key = ?")?;
        Ok(ask.query_row([key(url)], |r| r.get(0)).optional()?)
    }

    fn remove_id(&mut self, id: i64) -> Result<(), Trouble> {
        let print: i64 = self.db.prepare_cached("SELECT print FROM docs WHERE id = ?")?.query_row([id], |r| r.get(0))?;
        self.prints.remove(print as u64, id);
        if self.short.get(&print) == Some(&id) {
            self.short.remove(&print);
        }
        self.db.prepare_cached("DELETE FROM found WHERE rowid = ?")?.execute([id])?;
        self.db.prepare_cached("DELETE FROM docs WHERE id = ?")?.execute([id])?;
        Ok(())
    }

    pub fn add(&mut self, document: &Document) -> Result<Added, Trouble> {
        if !document.url.starts_with("https://") && !document.url.starts_with("http://") || document.url.len() > 2000 {
            return Ok(Added::Refused("it has no web address"));
        }
        let title = cut(document.title.trim(), LONGEST_TITLE);
        let title_words = words::split(title);
        if title_words.is_empty() {
            return Ok(Added::Refused("it has no title"));
        }
        let text = cut(&document.text, LONGEST_TEXT);
        let whole = serde_json::to_string(&Document { seen: 0.0, ..document.clone() }).map_err(|e| Trouble(e.to_string()))?;
        let sum = hash(&whole);
        let old: Option<(i64, i64)> = {
            let mut ask = self.db.prepare_cached("SELECT id, sum FROM docs WHERE key = ?")?;
            ask.query_row([key(&document.url)], |r| Ok((r.get(0)?, r.get(1)?))).optional()?
        };
        if let Some((id, _)) = old.filter(|(_, s)| *s == sum) {
            self.db.prepare_cached("UPDATE docs SET seen = ? WHERE id = ?")?.execute(params![document.seen, id])?;
            return Ok(Added::Same);
        }

        let (mut heads, mut body) = (vec![], vec![]);
        for line in text.lines() {
            match line.strip_prefix("# ") {
                Some(head) => heads.extend(words::split(head)),
                None => body.extend(words::split(line)),
            }
        }
        // Another page with the same words.
        let size = body.len() as i64;
        let print = near::print(&body).map_or_else(|| hash(&joined(body.iter().map(|w| &w.exact))), |p| p as i64);
        // Two banks are both an `Islamic bank in Kuwait`. A front page is a copy only of one with the same name.
        let print = if document.official { print ^ hash(&joined(title_words.iter().map(|w| &w.exact))) } else { print };
        let mut instead = None;
        if has_copies(document.kind) && size >= 8 {
            let twin = if size >= 24 { self.prints.near(print as u64) } else { self.short.get(&print).copied() };
            if let Some(twin) = twin.filter(|t| old.is_none_or(|(id, _)| id != *t)) {
                let mut ask = self.db.prepare_cached("SELECT url, standing FROM docs WHERE id = ?")?;
                let (url, standing): (String, f64) = ask.query_row([twin], |r| Ok((r.get(0)?, r.get(1)?)))?;
                drop(ask);
                if standing >= document.standing {
                    if let Some((id, _)) = old {
                        self.remove_id(id)?;
                    }
                    return Ok(Added::CopyOf(url));
                }
                self.remove_id(twin)?;
                instead = Some(url);
            }
        }
        if let Some((id, _)) = old {
            self.remove_id(id)?;
        }

        // Best standing first: see `index`.
        let standing = document.standing.clamp(0.0, 1.0);
        let id = (((1.0 - standing) * 1000.0) as i64) << 32 | self.next;
        self.next += 1;
        let site = self.site(document, standing)?;
        let (host, path) = site_and_path(&document.url);
        let named: Vec<Word> = document.names.iter().take(40).flat_map(|n| words::split(cut(n, LONGEST_TITLE))).collect();
        let address = words::split(&show_text(&document.url));
        let mut more: HashSet<&String> = HashSet::new();
        for word in title_words.iter().chain(&heads).chain(&body).chain(&named).chain(&address) {
            more.extend(&word.more);
        }
        let more = joined(more.into_iter().map(|m| words::stem(m)));
        let stems = |words: &[Word]| joined(words.iter().map(|w| &w.stem));
        let mut insert = self.db.prepare_cached("INSERT INTO found(rowid, title, heads, body, addr, more, tags) VALUES(?,?,?,?,?,?,?)")?;
        insert.execute(params![
            id,
            stems(&title_words) + " " + &stems(&named),
            stems(&heads),
            stems(&body),
            stems(&address),
            more,
            tags(document, &host, &path)
        ])?;
        drop(insert);
        let extra = Extra {
            short: document.short.clone(),
            facts: document.facts.iter().take(40).cloned().collect(),
            website: document.website.clone(),
            place: document.place.clone(),
            picture: document.picture.clone(),
            length: document.length,
        };
        let extra = if extra == Extra::default() { String::new() } else { serde_json::to_string(&extra).map_err(|e| Trouble(e.to_string()))? };
        let place = document.place.as_ref();
        let mut insert = self.db.prepare_cached("INSERT INTO docs VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")?;
        insert.execute(params![
            id,
            key(&document.url),
            sum,
            print,
            size,
            document.url,
            title,
            document.names.iter().take(40).map(|n| cut(n, LONGEST_TITLE).replace('\n', " ")).collect::<Vec<_>>().join("\n"),
            KINDS.iter().position(|k| *k == document.kind).unwrap_or(0) as i64,
            document.language.as_deref().map(language),
            document.region.as_deref().map(str::to_uppercase),
            site,
            document.collection,
            document.licence,
            document.date,
            document.seen,
            standing,
            document.official,
            document.adult,
            place.map(|p| p.latitude),
            place.map(|p| p.longitude),
            extra,
            pack(text),
        ])?;
        drop(insert);
        if has_copies(document.kind) {
            keep_print(&mut self.prints, &mut self.short, id, print, size);
        }
        self.pending += 1;
        if self.pending >= STEP {
            self.pending = 0;
            self.db.execute_batch("COMMIT; BEGIN")?;
        }
        Ok(match (instead, old) {
            (Some(url), _) => Added::InsteadOf(url),
            (None, Some(_)) => Added::Changed,
            (None, None) => Added::New,
        })
    }

    fn site(&self, document: &Document, standing: f64) -> Result<i64, Trouble> {
        let (host, _) = site_and_path(&document.url);
        let mut insert = self.db.prepare_cached(
            "INSERT INTO sites(host, name, standing) VALUES(?1, ?2, ?3)
             ON CONFLICT(host) DO UPDATE SET name = iif(?2 = '', name, ?2), standing = max(standing, ?3) RETURNING id",
        )?;
        Ok(insert.query_row(params![host, cut(&document.site, 200), standing], |r| r.get(0))?)
    }

    /// Makes the lists that are worked out from all documents, packs the file, and leaves it ready to be read.
    pub fn finish(self, built: Millis) -> Result<(), Trouble> {
        let db = &self.db;
        db.execute_batch("COMMIT; BEGIN; DELETE FROM stems; DELETE FROM words; DELETE FROM hints; DELETE FROM starts;")?;
        db.execute("DELETE FROM sites WHERE id NOT IN (SELECT site FROM docs)", [])?;
        db.execute("INSERT INTO found(found) VALUES('optimize')", [])?;
        db.execute_batch(
            "CREATE VIRTUAL TABLE temp.terms USING fts5vocab(main, found, row);
             INSERT INTO stems SELECT term, doc FROM temp.terms WHERE doc > 1 AND term NOT GLOB '=*';
             DROP TABLE temp.terms;",
        )?;
        self.lists()?;
        db.execute("INSERT OR REPLACE INTO meta VALUES('built', ?)", [built.to_string()])?;
        db.execute("INSERT OR REPLACE INTO meta SELECT 'documents', count(*) FROM docs", [])?;
        db.execute("DELETE FROM meta WHERE name = 'best'", [])?;
        db.execute("INSERT INTO meta SELECT 'best', id FROM docs ORDER BY id LIMIT 1 OFFSET ?", [BEST])?;
        db.execute_batch("COMMIT; PRAGMA optimize; VACUUM; PRAGMA journal_mode=DELETE;")?;
        Ok(())
    }

    /// The words for spelling and the texts for suggesting.
    fn lists(&self) -> Result<(), Trouble> {
        struct Seen {
            docs: u32,
            named: bool,
            shown: Option<String>,
        }
        let mut all: HashMap<String, Seen> = HashMap::new();
        let mut hints: HashMap<String, (String, f64)> = HashMap::new();
        let mut ask = self.db.prepare(
            "SELECT d.title, d.text, d.names, d.standing, d.kind, d.adult, s.name, s.host FROM docs d JOIN sites s ON s.id = d.site ORDER BY d.id",
        )?;
        let mut rows = ask.query([])?;
        while let Some(row) = rows.next()? {
            let (title, text, names): (String, String, String) = (row.get(0)?, unpack(row.get_ref(1)?), row.get(2)?);
            let (standing, kind, adult): (f64, usize, Option<bool>) = (row.get(3)?, row.get(4)?, row.get(5)?);
            let (site, host): (String, String) = (row.get(6)?, row.get(7)?);
            let mut once = HashSet::new();
            for (part, named) in [(&title, true), (&names, true), (&text, false)] {
                for word in words::split(part) {
                    if word.exact.chars().count() < 2 || word.exact.starts_with(|c: char| c.is_ascii_digit()) || once.contains(&word.exact) {
                        continue;
                    }
                    let seen = all.entry(word.exact.clone()).or_insert_with(|| {
                        let shown = part[word.at.clone()].to_lowercase();
                        Seen { docs: 0, named, shown: Some(shown).filter(|s| *s != word.exact) }
                    });
                    seen.docs += 1;
                    seen.named |= named;
                    once.insert(word.exact);
                }
            }
            if adult == Some(true) || KINDS.get(kind) == Some(&SearchKind::Images) {
                continue;
            }
            let mut hint = |text: &str, weight: f64| {
                let text = text.trim();
                let folded = words::key(text);
                if (2..=80).contains(&folded.chars().count()) && !text.contains(['\n', '\t']) {
                    let old = hints.entry(folded).or_insert_with(|| (text.to_string(), weight));
                    old.1 = old.1.max(weight);
                }
            };
            hint(bare_title(&title, &site, &host), standing);
            for name in names.lines().take(6) {
                hint(name, standing * 0.95);
            }
            for head in text.lines().filter_map(|l| l.strip_prefix("# ")).filter(|h| crate::answer::is_question(h)).take(8) {
                hint(head, standing * 0.6);
            }
        }
        drop(rows);
        let mut insert = self.db.prepare("INSERT INTO words VALUES(?, ?, ?, ?)")?;
        for (word, seen) in all.iter().filter(|(_, s)| s.docs > 1 || s.named) {
            insert.execute(params![word, seen.docs, seen.named, seen.shown])?;
        }
        drop(all);
        let mut hints: Vec<(String, (String, f64))> = hints.into_iter().collect();
        hints.sort_by(|a, b| b.1.1.total_cmp(&a.1.1).then(a.0.len().cmp(&b.0.len())).then_with(|| a.0.cmp(&b.0)));
        hints.truncate(MOST_HINTS);
        let mut insert = self.db.prepare("INSERT INTO hints VALUES(?, ?, ?)")?;
        let mut start = self.db.prepare("INSERT INTO starts VALUES(?, ?, ?)")?;
        let mut places: HashMap<String, u32> = HashMap::new();
        for (folded, (shown, weight)) in &hints {
            insert.execute(params![folded, shown, weight])?;
            // The best for one, two and three letters are looked up instead of chosen from thousands.
            for (n, (at, c)) in folded.char_indices().take(3).enumerate() {
                if n + 1 == folded.chars().count() && n < 2 {
                    break;
                }
                let begin = &folded[..at + c.len_utf8()];
                let place = places.entry(begin.to_string()).or_insert(0);
                if *place < 12 {
                    start.execute(params![begin, *place, folded])?;
                    *place += 1;
                }
            }
        }
        Ok(())
    }
}

/// What a card needs and no search looks at.
#[derive(Debug, Clone, PartialEq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(super) struct Extra {
    pub short: String,
    pub facts: Vec<(String, String)>,
    pub website: String,
    pub place: Option<vanta_core::api::search::Spot>,
    pub picture: Option<vanta_core::api::search::Picture>,
    pub length: Option<u32>,
}

pub(super) fn key(url: &str) -> i64 {
    hash(&vanta_core::address::page_key(url))
}

/// Two places or two pictures with the same words are still two.
fn has_copies(kind: SearchKind) -> bool {
    matches!(kind, SearchKind::Web | SearchKind::News | SearchKind::Discussions)
}

fn keep_print(prints: &mut Prints, short: &mut HashMap<i64, i64>, id: i64, print: i64, size: i64) {
    match size {
        24.. => prints.add(print as u64, id),
        8.. => _ = short.insert(print, id),
        _ => {}
    }
}

/// `en-GB` is `en`: a page for one is a page for the other.
pub(crate) fn language(code: &str) -> String {
    code.split(['-', '_']).next().unwrap_or_default().to_lowercase()
}

fn joined(words: impl Iterator<Item = impl AsRef<str>>) -> String {
    let mut out = String::new();
    for word in words {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word.as_ref());
    }
    out
}

pub(crate) fn cut(text: &str, most: usize) -> &str {
    if text.len() <= most { text } else { &text[..(0..=most).rev().find(|n| text.is_char_boundary(*n)).unwrap_or(0)] }
}

fn tags(document: &Document, host: &str, path: &str) -> String {
    let mut tags = vec![kind_tag(document.kind).to_string()];
    // Everything but pictures can be found on the web page.
    if document.kind != SearchKind::Images {
        tags.push("=kany".into());
    }
    if let Some(code) = &document.language {
        tags.push(format!("=l{}", language(code)));
    }
    if let Some(region) = &document.region {
        tags.push(format!("=r{}", region.to_lowercase()));
    }
    // `site:example.com` finds `docs.example.com` too, and `site:kw` every site of Kuwait.
    let host = host.split(':').next().unwrap_or_default();
    let mut rest = Some(host);
    while let Some(site) = rest {
        tags.push(format!("=h{site}"));
        rest = site.split_once('.').map(|(_, r)| r);
    }
    if let Some(ending) = file_type(path) {
        tags.push(format!("=f{ending}"));
    }
    if document.adult == Some(true) {
        tags.push("=adult".into());
    } else if document.adult == Some(false) {
        tags.push("=fine".into());
    }
    if document.official {
        tags.push("=official".into());
    }
    tags.push(document.date.map_or("=undated".into(), |date| format!("=y{}", crate::time::year(date))));
    tags.join(" ")
}

/// `pdf` of `/a/report.pdf?x=1`.
pub(crate) fn file_type(path: &str) -> Option<String> {
    let name = path.split(['?', '#']).next()?.rsplit('/').next()?;
    let ending = name.rsplit_once('.')?.1;
    ((1..=5).contains(&ending.len()) && ending.bytes().all(|b| b.is_ascii_alphanumeric())).then(|| ending.to_lowercase())
}

/// `How to fly - Birds` on a site called Birds is `How to fly`.
pub(crate) fn bare_title<'a>(title: &'a str, site: &str, host: &str) -> &'a str {
    for dash in [" | ", " - ", " – ", " — ", " · "] {
        if let Some((rest, end)) = title.rsplit_once(dash)
            && rest.len() > 3
        {
            let (end, site) = (words::key(end).replace(' ', ""), words::key(site).replace(' ', ""));
            if !end.is_empty() && (end == site || host.replace('-', "").contains(&end)) {
                return rest.trim();
            }
        }
    }
    title
}

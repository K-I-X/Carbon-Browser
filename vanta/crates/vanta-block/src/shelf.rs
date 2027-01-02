//! The lists on this computer: read at the start, fetched anew when they are due, and kept ready so that a start parses nothing.
//! Everything here reads files or takes its time: for a worker thread, one at a time.
use crate::{
    lists::{LISTS, List, first, head, rules},
    rules::{Rules, usable},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    fs, io,
    path::{Path, PathBuf},
};

pub struct Shelf {
    folder: PathBuf,
    /// Also hide cookie notices, newsletters and the like.
    pub annoyances: bool,
    /// The person's own rules, one in a line.
    pub own: String,
}

/// What is known about a list that was fetched.
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct Entry {
    hash: String,
    etag: Option<String>,
    modified: Option<String>,
    /// Seconds since 1970. When somebody last said that this is the newest.
    checked: u64,
    lasts: u64,
    /// When it last went wrong, how long to leave it alone then, and how it went wrong.
    failed: u64,
    wait: u64,
    why: Option<String>,
}
type Index = BTreeMap<String, Entry>;

/// One request. Without cookies, referrer, or anything that says who asks.
pub struct Get<'a> {
    pub url: &'a str,
    pub etag: Option<&'a str>,
    pub modified: Option<&'a str>,
    /// Bytes, unpacked. More is an error.
    pub most: usize,
}

pub enum Got {
    /// 304.
    Same,
    New { body: Vec<u8>, etag: Option<String>, modified: Option<String> },
}

/// How a list stands, for the settings page.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Standing {
    pub id: &'static str,
    pub title: &'static str,
    pub licence: &'static str,
    pub credit: &'static str,
    /// Seconds since 1970, or nothing while it is the one from inside the program.
    pub checked: Option<u64>,
    /// Why the last try to renew it went wrong.
    pub failed: Option<String>,
}

const MOST: usize = 12 << 20;
/// After nobody answered, wait this long.
const AGAIN: u64 = 3600;
/// After one came that isn't good or can't be kept, at least this long: each try loads it whole from every place.
const REFUSED: u64 = 4 * 3600;
/// Names the set inside the program.
const FIRST: &str = include_str!("../res/first.txt");

impl Shelf {
    pub fn new(folder: &Path) -> Shelf {
        Shelf { folder: folder.into(), annoyances: false, own: String::new() }
    }

    fn wanted(&self) -> impl Iterator<Item = &'static List> + use<> {
        let annoyances = self.annoyances;
        LISTS.iter().filter(move |l| annoyances || !l.annoyances)
    }

    fn index(&self) -> Index {
        fs::read(self.folder.join("lists.json")).ok().and_then(|text| serde_json::from_slice(&text).ok()).unwrap_or_default()
    }

    fn save_index(&self, index: &Index) -> io::Result<()> {
        write(&self.folder.join("lists.json"), &serde_json::to_vec(index)?)
    }

    fn file(&self, list: &List) -> PathBuf {
        self.folder.join(format!("{}.txt", list.id))
    }

    /// The rules as they are now. Never fails: without a usable file there is the set inside the program.
    pub fn rules(&self) -> Rules {
        let mut index = self.index();
        let ready = fs::read(self.folder.join("ready.bin")).ok();
        if let Some(rules) = ready.and_then(|file| Rules::open(&file, &self.mark(&index))) {
            return rules;
        }
        let mut within: Option<HashMap<String, String>> = None;
        let mut texts = vec![];
        for list in self.wanted() {
            let kept = index.get(list.id).and_then(|entry| {
                let text = fs::read_to_string(self.file(list)).ok()?;
                (hash([text.as_bytes()]) == entry.hash).then_some(text)
            });
            if kept.is_none() {
                // Damaged or gone: the next renewal fetches it whole.
                index.remove(list.id);
            }
            if let Some(text) = kept.or_else(|| within.get_or_insert_with(first).remove(list.id)) {
                texts.push((list, text));
            }
        }
        let mark = self.mark(&index);
        let built = Rules::build(texts.iter().map(|(list, text)| (*list, text.as_str())), &self.own, mark.clone());
        drop((texts, within));
        let kept = built.kept();
        // Nothing is lost when these can't be written: the next start takes longer.
        _ = write(&self.folder.join("ready.bin"), &kept);
        _ = self.save_index(&index);
        // Built, it lies in pieces among what it needed on the way: a third more memory until the next start (docs/BLOCKING.md).
        Rules::open(&kept, &mark).unwrap_or(built)
    }

    /// What the rules are made from, in one word.
    fn mark(&self, index: &Index) -> String {
        let lists = self.wanted().flat_map(|l| [l.id, index.get(l.id).map_or("", |e| &e.hash)]);
        let parts: Vec<&str> = [env!("CARGO_PKG_VERSION"), FIRST].into_iter().chain(lists).chain([self.own.as_str()]).collect();
        hash(parts.iter().map(|p| p.as_bytes()))
    }

    /// Whether `renew` would ask for anything.
    pub fn due(&self, now: u64) -> bool {
        let index = self.index();
        self.wanted().any(|l| index.get(l.id).is_none_or(|e| e.due(now)))
    }

    /// Fetches the lists that are due. True when something changed: then take `rules()` anew and give them to the windows.
    pub fn renew(&self, now: u64, get: &dyn Fn(&Get) -> Result<Got, String>) -> io::Result<bool> {
        fs::create_dir_all(&self.folder)?;
        let mut index = self.index();
        let mut within: Option<HashMap<String, String>> = None;
        let mut changed = false;
        for list in self.wanted() {
            let entry = index.entry(list.id.into()).or_default();
            if !entry.due(now) {
                continue;
            }
            let old = match fs::read_to_string(self.file(list)) {
                Ok(text) if hash([text.as_bytes()]) == entry.hash => Some(text),
                _ => {
                    *entry = Entry { failed: entry.failed, wait: entry.wait, why: entry.why.take(), ..Default::default() };
                    within.get_or_insert_with(first).remove(list.id)
                }
            };
            let (mut said, mut wait) = (Err("no address".to_string()), AGAIN);
            for url in list.addresses {
                let ask = Get { url, etag: entry.etag.as_deref(), modified: entry.modified.as_deref(), most: MOST };
                said = get(&ask).and_then(|got| match got {
                    Got::Same if entry.hash.is_empty() => Err("said nothing is new to somebody who had nothing".into()),
                    Got::Same => Ok(None),
                    Got::New { body, etag, modified } => {
                        wait = REFUSED.max(entry.lasts);
                        let text = fit(&body, old.as_deref())?;
                        write(&self.file(list), text.as_bytes()).map_err(|e| e.to_string())?;
                        let hash = hash([text.as_bytes()]);
                        changed |= hash != entry.hash;
                        Ok(Some(Entry { hash, etag, modified, lasts: list.lasts(text), ..Default::default() }))
                    }
                });
                if said.is_ok() {
                    break;
                }
            }
            match said {
                Ok(new) => {
                    *entry = Entry { checked: now, failed: 0, wait: 0, why: None, ..new.unwrap_or_else(|| entry.clone()) };
                }
                Err(why) => (entry.failed, entry.wait, entry.why) = (now, wait, Some(why)),
            }
            self.save_index(&index)?;
        }
        Ok(changed)
    }

    pub fn standing(&self) -> Vec<Standing> {
        let index = self.index();
        let one = |l: &'static List| {
            let entry = index.get(l.id);
            let checked = entry.filter(|e| !e.hash.is_empty()).map(|e| e.checked);
            Standing { id: l.id, title: l.title, licence: l.licence, credit: l.credit, checked, failed: entry.and_then(|e| e.why.clone()) }
        };
        self.wanted().map(one).collect()
    }
}

impl Entry {
    fn due(&self, now: u64) -> bool {
        let fresh = !self.hash.is_empty() && now < self.checked.saturating_add(self.lasts);
        let tried = self.failed > 0 && now < self.failed.saturating_add(self.wait);
        // A clock that was set back mustn't keep a list for years.
        !(fresh || tried) || self.checked.max(self.failed) > now
    }
}

/// The text of a list that may replace the one there is, or why it may not.
fn fit<'a>(body: &'a [u8], old: Option<&str>) -> Result<&'a str, String> {
    let text = std::str::from_utf8(body).map_err(|_| "it isn't text")?;
    if body.len() > MOST || text.contains('\0') {
        return Err("it is too long or damaged".into());
    }
    if !head(text).any(|l| l.starts_with("! Title:")) {
        return Err("it isn't a filter list".into());
    }
    let count = rules(text).count();
    let good = rules(text).filter(|l| usable(l)).count();
    // Of the real lists the worst has 85 in 100 that this engine can use (docs/BLOCKING.md), because the rest is meant for other programs.
    if good * 2 < count || count == 0 {
        return Err(format!("only {good} of its {count} rules can be read"));
    }
    // The quick fixes are a few hundred that move into the other lists from time to time.
    // shortcut: a list that really halves is refused until the program brings a new first set, add a way through when one does
    let before = old.map_or(0, |old| rules(old).count());
    if before > 1000 && count * 2 < before {
        return Err(format!("it shrank from {before} rules to {count}"));
    }
    Ok(text)
}

fn hash<'a>(parts: impl IntoIterator<Item = &'a [u8]>) -> String {
    let mut all = Sha256::new();
    for part in parts {
        all.update((part.len() as u64).to_le_bytes());
        all.update(part);
    }
    all.finalize().iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// Whole or not at all when the program stops in the middle. When the computer does, the hash finds what is damaged.
fn write(path: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let next = path.with_extension("new");
    fs::write(&next, data)?;
    fs::rename(&next, path)
}

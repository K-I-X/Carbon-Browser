//! Everything VANTA keeps, in one SQLite file. The file is opened once and lives on a thread of its own, so slow disks
//! never hold up a window.
pub mod bookmarks;
pub mod downloads;
mod error;
pub mod favicons;
pub mod history;
mod schema;
pub mod search;
pub mod session;
pub mod settings;
#[cfg(test)]
mod tests;

pub use error::{Error, Kind};
/// What the work handed to `run` gets. A connection, ready for statements.
pub type Db = rusqlite::Connection;

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};
use std::{
    ffi::OsString,
    fs,
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, Sender, channel},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// What was found when opening.
#[derive(Debug, Default)]
pub struct Opened {
    /// Something the person has to know about their data, as a text to show them.
    pub trouble: Option<String>,
    /// VANTA didn't end properly the last time.
    pub crashed: bool,
    /// How many times in a row it didn't.
    pub crashes: u32,
    /// There was no data yet.
    pub first: bool,
}

/// Gets the file, or `None` once it is closed. Says whether the file turned out to be damaged.
type Job = Box<dyn FnOnce(Option<&mut Db>) -> bool + Send>;
enum Message {
    Do(Job),
    Close(Sender<()>),
}

/// A handle to the thread with the file. Any number of them can be used from anywhere.
#[derive(Clone)]
pub struct Store {
    jobs: Sender<Message>,
}

impl Store {
    /// Opens the file or makes it. A damaged one is set aside, and one that a newer VANTA made is left alone; either way
    /// there is a working store and `trouble` says what happened. An `Err` means that nothing can be kept at all.
    pub fn open(path: &Path) -> Result<(Store, Opened), Error> {
        let (db, opened) = open(path)?;
        Ok((Store::start(db)?, opened))
    }

    fn start(db: Db) -> Result<Store, Error> {
        let (jobs, inbox) = channel();
        thread::Builder::new()
            .name("store".into())
            .spawn(move || work_off(db, &inbox))
            .map_err(|e| Error::new(Kind::Other, format!("Windows gave no thread for it: {e}")))?;
        Ok(Store { jobs })
    }

    /// Does `work` on the store's thread, after everything asked before, and hands its result to `done` on that thread
    /// too: send it on to your own from there.
    pub fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Db) -> Result<T, Error> + Send + 'static,
        done: impl FnOnce(Result<T, Error>) + Send + 'static,
    ) {
        let job: Job = Box::new(move |db| {
            let result = match db {
                // A mistake in one piece of work must not take the store away from all the others.
                Some(db) => catch_unwind(AssertUnwindSafe(|| work(db)))
                    .unwrap_or_else(|_| Err(Error::new(Kind::Other, "something went wrong inside VANTA"))),
                None => Err(Error::from(Kind::Ended)),
            };
            let damaged = result.as_ref().is_err_and(|e| e.kind == Kind::Damaged);
            done(result);
            damaged
        });
        if let Err(unsent) = self.jobs.send(Message::Do(job))
            && let Message::Do(job) = unsent.0
        {
            job(None);
        }
    }

    /// The same, but waits for the result. For the start and the end, when there is no window to hold up.
    pub fn wait<T: Send + 'static>(&self, work: impl FnOnce(&mut Db) -> Result<T, Error> + Send + 'static) -> Result<T, Error> {
        let (sender, receiver) = channel();
        // Nobody can have stopped listening: this thread waits right below.
        self.run(work, move |result| _ = sender.send(result));
        receiver.recv().unwrap_or(Err(Error::from(Kind::Ended)))
    }

    /// Finishes what was asked, notes that VANTA ended properly, and waits for all of it. Later work gets an error.
    pub fn close(&self) {
        let (sender, receiver) = channel();
        if self.jobs.send(Message::Close(sender)).is_ok() {
            _ = receiver.recv();
        }
    }
}

fn work_off(db: Db, inbox: &Receiver<Message>) {
    let mut db = Some(db);
    let mut damaged = false;
    for message in inbox {
        match message {
            Message::Do(job) => damaged |= job(db.as_mut()),
            Message::Close(done) => {
                if let Some(db) = db.take() {
                    // When this fails, the next start takes it for a crash and looks the file over, which is right.
                    if !damaged && schema::mark(&db, 0).is_ok() {
                        _ = favicons::sweep(&db);
                    }
                    // Closing moves the write-ahead log into the file.
                    drop(db);
                }
                _ = done.send(());
            }
        }
    }
}

fn open(path: &Path) -> Result<(Db, Opened), Error> {
    match schema::ready(path) {
        Ok((db, opened)) => Ok((db, opened)),
        Err(error) if error.kind == Kind::Damaged => {
            let kept = set_aside(path)?;
            let (db, opened) = schema::ready(path)?;
            let trouble = format!(
                "VANTA's data file was damaged, so VANTA starts with a new one: tabs, history, bookmarks and settings begin empty. \
                 The old file is kept as {kept} in the same folder."
            );
            Ok((db, Opened { trouble: Some(trouble), ..opened }))
        }
        Err(error) if error.kind == Kind::Newer => {
            let (db, opened) = open(&path.with_file_name(beside(path, &format!("-{}", schema::STEPS.len()))))?;
            let trouble = "A newer VANTA was used here before. Its data is untouched and comes back when you update VANTA. \
                           Until then this one keeps its own.";
            // That the older one's own file was damaged matters more, when both are true.
            Ok((db, Opened { trouble: opened.trouble.or(Some(trouble.into())), ..opened }))
        }
        Err(error) => Err(error),
    }
}

/// A text from the file. Damaged bytes in it become `\u{fffd}`, so that a bad letter costs a letter and not the list it is in.
struct Text(String);
impl FromSql for Text {
    fn column_result(value: ValueRef) -> FromSqlResult<Self> {
        match value {
            ValueRef::Text(bytes) | ValueRef::Blob(bytes) => Ok(Text(String::from_utf8_lossy(bytes).into_owned())),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

/// The rows that can be read. One with a value that makes no sense stays in the file and is left out. Trouble with the
/// file itself is an error as ever.
fn readable<T>(rows: impl Iterator<Item = rusqlite::Result<T>>) -> Result<Vec<T>, Error> {
    let odd = |row: &rusqlite::Result<T>| row.as_ref().is_err_and(|e| e.sqlite_error_code().is_none());
    Ok(rows.filter(|row| !odd(row)).collect::<Result<_, _>>()?)
}

/// `vanta.db` with something before the dot: `vanta-1.db`.
fn beside(path: &Path, addition: &str) -> OsString {
    let mut name = path.file_stem().unwrap_or_default().to_os_string();
    name.push(addition);
    name.push(".db");
    name
}

/// Renames a damaged file with its log, so that what is still in it can be got out. Returns the new name.
fn set_aside(path: &Path) -> Result<String, Error> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_millis();
    let name = beside(path, &format!(".damaged-{now}"));
    let with = |path: &Path, end: &str| {
        let mut path = path.as_os_str().to_os_string();
        path.push(end);
        PathBuf::from(path)
    };
    let kept = path.with_file_name(&name);
    for end in ["", "-wal", "-shm"] {
        match fs::rename(with(path, end), with(&kept, end)) {
            Err(error) if end.is_empty() || error.kind() != std::io::ErrorKind::NotFound => {
                return Err(Error::new(Kind::NoAccess, format!("the damaged file can't be renamed: {error}")));
            }
            _ => {}
        }
    }
    Ok(name.to_string_lossy().into_owned())
}

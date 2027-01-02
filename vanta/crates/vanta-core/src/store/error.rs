use rusqlite::ErrorCode;
use std::fmt;

/// Why something couldn't be kept or read. Shown as a sentence for the person.
#[derive(Debug)]
pub struct Error {
    pub kind: Kind,
    detail: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The disk is full. Nothing of what was asked happened.
    Full,
    /// Another program has the file.
    Busy,
    Damaged,
    /// Made by a VANTA that came after this one.
    Newer,
    NoAccess,
    /// VANTA is closing.
    Ended,
    /// What was asked makes no sense, and the detail is the whole sentence.
    Refused,
    Other,
}

impl Error {
    pub fn new(kind: Kind, detail: impl Into<String>) -> Error {
        Error { kind, detail: detail.into() }
    }
    /// A sentence for the person about something that can't be done.
    pub fn refused(why: &str) -> Error {
        Error::new(Kind::Refused, why)
    }
}

impl From<Kind> for Error {
    fn from(kind: Kind) -> Error {
        Error::new(kind, "")
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Error {
        let kind = match error.sqlite_error_code() {
            Some(ErrorCode::DiskFull) => Kind::Full,
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Kind::Busy,
            Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => Kind::Damaged,
            Some(ErrorCode::CannotOpen | ErrorCode::PermissionDenied | ErrorCode::ReadOnly) => Kind::NoAccess,
            _ => Kind::Other,
        };
        Error::new(kind, error.to_string())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let why = match self.kind {
            Kind::Refused => return f.write_str(&self.detail),
            Kind::Ended => return f.write_str("VANTA is closing."),
            Kind::Full => "There is no room left on the disk, so VANTA couldn't save. Free some space and try again",
            Kind::Busy => "Another program is using VANTA's data file. Close it and try again",
            Kind::Damaged => "VANTA's data file is damaged. Restart VANTA, and it puts the file aside and starts a new one",
            Kind::Newer => "VANTA's data file was made by a newer VANTA",
            Kind::NoAccess => "VANTA can't use its data file. Check that its folder isn't write-protected",
            Kind::Other => "VANTA couldn't read or write its data",
        };
        if self.detail.is_empty() { write!(f, "{why}.") } else { write!(f, "{why} ({}).", self.detail) }
    }
}

impl std::error::Error for Error {}

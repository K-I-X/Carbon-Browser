//! Spelling in both languages, from the words of the index itself.
use crate::{index::Reader, understand::Query};

pub struct Better {
    pub text: String,
    /// Sure enough to search for it at once. Otherwise it is only offered.
    pub sure: bool,
}

pub fn correct(_reader: &Reader, _query: &Query) -> Option<Better> {
    None
}

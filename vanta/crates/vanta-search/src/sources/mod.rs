//! The external sources. Each one is a `crate::source::Source`.
#[cfg(feature = "net")]
pub mod net;

use crate::source::{Fetch, Request, Source};
use std::sync::{Arc, atomic::AtomicBool};
use vanta_core::api::Id;

/// Where the results page may load pictures from, for its content policy.
pub const PICTURES: &[&str] = &[];

/// Every source, those that are off too.
pub fn all() -> Vec<Arc<dyn Source>> {
    vec![]
}

/// Sends nothing to anybody.
pub struct Nobody;

impl Fetch for Nobody {
    fn fetch(&self, _: &Id, _: &Request, _: &AtomicBool) -> Result<Vec<u8>, String> {
        Err("Nothing outside is asked here.".into())
    }
}

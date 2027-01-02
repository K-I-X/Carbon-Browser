//! The address bar: what was typed, how an address is shown, and what to suggest.
mod engines;
mod read;
mod show;
mod suggest;

pub use engines::{Engines, check_engines, encode, parse_suggestions};
pub use read::{Go, read};
pub use show::{page_key, show, show_host, show_text};
pub use suggest::{Sources, frecency, suggest};

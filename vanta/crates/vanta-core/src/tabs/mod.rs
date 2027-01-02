//! The tab book: every window's tabs, folders, splits, Spaces and what was closed, and the rules they keep.
mod book;
mod changes;
mod folders;
mod rest;
mod spaces;
mod tidy;

pub use book::{Ask, Book, Closed, Done, Open, Window};
pub use changes::{Changes, Empty, PageDo, Row, Saved, Table, Unsaved};
pub use rest::{Facts, Policy};

/// The Space a Ghost window's tabs are in. It isn't a real one: it has no name, look or settings, and is never saved.
pub const GHOST: &str = "ghost";

const GONE: &str = "That tab is already closed.";

#[cfg(test)]
mod tests;

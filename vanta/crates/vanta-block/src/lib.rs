//! What VANTA blocks, how, and what it can't: docs/BLOCKING.md. Which calls of the engine belong to which of these: the same, at the end.
//!
//! ```text
//! let shelf = Shelf::new(&folder);                                     // on a worker thread
//! let guard = Guard::new(Arc::new(shelf.rules()), Level::Standard, &[]);   // one for the windows, one for each Ghost window
//! guard.ask(&Ask { url, page, frame, kind, method })                   // Allow, Block(why), StandIn(why, answer)
//! guard.stopped(tab, url, &why)                                        // the engine took the answer: count it
//! scripts.before(&guard, page, frame)                                  // what to put into the view before a page opens
//! guard.answer(page, frame, look)                                      // the style, and what to hide that came later
//! guard.count(tab), guard.total(), guard.switch_off(&sites)
//! check(&own)                                                          // what is wrong with the person's own rules
//! if shelf.renew(now, &get)? { guard.renew(Arc::new(shelf.rules())) }  // every half hour; it asks only for what is due
//! ```
mod guard;
mod lists;
#[cfg(feature = "net")]
pub mod net;
mod page;
mod rules;
mod shelf;
#[cfg(test)]
mod tests;

pub use guard::{Count, Guard, Total};
pub use lists::{LISTS, List, What};
pub use page::{Look, Scripts, Step, WATCH};
pub use rules::{Answer, Ask, Kind, Level, OWN, Rules, StandIn, Why, Wrong, check};
pub use shelf::{Get, Got, Shelf, Standing};

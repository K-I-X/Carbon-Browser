use super::*;
use crate::api::address::Engine;

/// Read by `vanta-core/src/address/engines.rs`.
pub const ENGINE: Key<&str> = key("search.engine", "google");
/// Read by `vanta-core/src/address/engines.rs`.
pub const ENGINES: Key<Empty<Vec<Engine>>> = key("search.engines", Empty::new());
/// Read by `vanta-core/src/address/engines.rs`.
pub const SUGGEST: Key<bool> = key("search.suggest", false);
/// Read by `vanta-core/src/address/suggest.rs`.
pub const INLINE: Key<bool> = key("search.inline", true);

pub fn defs() -> Vec<Def> {
    vec![
        ENGINE
            .def(Kind::Engine, "Search engine", "Search with", "Used when you type words in the address bar.")
            .words("google bing duckduckgo brave default"),
        ENGINES
            .def(
                Kind::Engines,
                "Search engine",
                "Your search engines",
                "Any site with a search page can be one. Type its keyword and then your words to search there.",
            )
            .words("add custom keyword shortcut site search"),
        SUGGEST
            .def(
                Kind::Toggle,
                "Address bar",
                "Suggest searches while you type",
                "Sends what you type in the address bar to your search engine. Never in a Ghost window.",
            )
            .words("autocomplete predictions"),
        INLINE
            .def(
                Kind::Toggle,
                "Address bar",
                "Complete addresses",
                "Fills in the rest of an address you have been to before.",
            )
            .words("autocomplete url"),
    ]
}

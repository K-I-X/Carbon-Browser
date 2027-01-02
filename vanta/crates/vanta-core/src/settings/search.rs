use super::*;
use crate::api::address::Engine;

/// Read by `vanta-core/src/address/engines.rs`.
pub const ENGINE: Key<&str> = key("search.engine", "vanta");
/// Read by `vanta-core/src/address/engines.rs`.
pub const ENGINES: Key<Empty<Vec<Engine>>> = key("search.engines", Empty::new());
/// Read by `vanta-core/src/address/engines.rs`.
pub const SUGGEST: Key<bool> = key("search.suggest", false);
/// Read by `vanta-core/src/address/suggest.rs`.
pub const INLINE: Key<bool> = key("search.inline", true);
/// Read by `vanta/src/search.rs`, as all that follow, or by the page itself (`ui/src/search`).
pub const PAGE_LANGUAGE: Key<&str> = key("search.pageLanguage", "auto");
/// Read by `vanta/src/search.rs`.
pub const LANGUAGE: Key<&str> = key("search.language", "");
/// Read by `vanta/src/search.rs`.
pub const REGION: Key<&str> = key("search.region", "");
/// Read by `vanta/src/search.rs`.
pub const NEAR: Key<&str> = key("search.near", "");
/// Read by `vanta/src/search.rs`.
pub const SAFE: Key<&str> = key("search.safe", "moderate");
/// Read by `ui/src/search/state.ts`.
pub const UNITS: Key<&str> = key("search.units", "auto");
/// Read by `ui/src/search/Result.tsx`.
pub const NEW_TAB: Key<bool> = key("search.newTab", false);
/// Read by `ui/src/search/state.ts`.
pub const DISCUSSIONS: Key<bool> = key("search.discussions", true);
/// Read by `vanta/src/search.rs`.
pub const SHORTCUTS: Key<bool> = key("search.shortcuts", true);
/// Read by `vanta/src/search.rs`.
pub const SOURCES_OFF: Key<Empty<Vec<String>>> = key("search.sourcesOff", Empty::new());
/// Read by `vanta/src/search.rs`.
pub const CONTACT: Key<&str> = key("search.contact", "");
/// Read by `ui/src/settings/Secrets.tsx`: who has a key. The keys are in Windows' protected storage.
pub const KEYS: Key<Empty<Vec<String>>> = key("search.keys", Empty::new());
/// Read by `vanta/src/search.rs`.
pub const SERVICE: Key<&str> = key("search.service", "");

const PAGE_LANGUAGES: &[Choice] = &[choice("auto", "As you type"), choice("en", "English"), choice("ar", "العربية")];
const SAFETY: &[Choice] = &[choice("strict", "Strict"), choice("moderate", "Moderate"), choice("off", "Off")];
const MEASURES: &[Choice] = &[choice("auto", "As in your region"), choice("metric", "Metric"), choice("imperial", "Imperial")];
const WITH_KEYS: &[Choice] = &[choice("brave", "Brave Search"), choice("openverse", "Openverse")];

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
                "Sends what you type in the address bar to your search engine, or to the sources of VANTA Search. Never in a Ghost window.",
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
        PAGE_LANGUAGE
            .def(
                Kind::Choice { options: PAGE_LANGUAGES },
                "VANTA Search",
                "Language of the results page",
                "As you type means Arabic for a search in Arabic letters, and English for any other.",
            )
            .words("arabic english"),
        LANGUAGE.def(
            Kind::Text { placeholder: "Any language" },
            "VANTA Search",
            "Language of the results",
            "Results in this language only, as its short code: ar, en. Empty for any.",
        ),
        REGION
            .def(
                Kind::Text { placeholder: "Everywhere" },
                "VANTA Search",
                "Region",
                "What is from or about this country comes first, as its two letters: KW, SA. Empty for everywhere.",
            )
            .words("country kuwait"),
        NEAR.def(
            Kind::Text { placeholder: "A town" },
            "VANTA Search",
            "Near",
            "Where “near me” is. VANTA never looks for where you are by itself.",
        )
        .words("location town"),
        SAFE.def(
            Kind::Choice { options: SAFETY },
            "VANTA Search",
            "SafeSearch",
            "Moderate leaves out what was marked as not for everyone. Strict also leaves out what nobody has judged.",
        )
        .words("adult explicit filter children"),
        UNITS.def(
            Kind::Choice { options: MEASURES },
            "VANTA Search",
            "Units",
            "Kilometres and Celsius, or miles and Fahrenheit.",
        ),
        NEW_TAB.def(Kind::Toggle, "VANTA Search", "Open results in a new tab", "The results page stays where it is."),
        DISCUSSIONS
            .def(Kind::Toggle, "VANTA Search", "Show discussions", "A group of forum threads among the results, when there are good ones.")
            .words("forums reddit"),
        SHORTCUTS
            .def(
                Kind::Toggle,
                "VANTA Search",
                "Shortcuts with !",
                "!w otters goes straight to Wikipedia's own search. There are about ten thousand, and you can add yours.",
            )
            .words("bangs"),
        SOURCES_OFF.def(
            Kind::List { placeholder: "wikipedia" },
            "VANTA Search",
            "Sources that are off",
            "Nothing is asked there. The results page has the same as switches, with what each source gets to see.",
        ),
        CONTACT.def(
            Kind::Text { placeholder: "A web or email address" },
            "VANTA Search",
            "Contact for sources that want one",
            "crates.io and Open Food Facts answer only programs that name a contact. It is sent to them with your words. Empty: they aren't asked.",
        ),
        KEYS.def(
            Kind::Secrets { services: WITH_KEYS },
            "VANTA Search",
            "Your own keys",
            "With a key of yours these answer too, under your own terms with them. Windows keeps it so that only you can use it.",
        )
        .words("api key secret token"),
        SERVICE.def(
            Kind::Text { placeholder: "https://" },
            "VANTA Search",
            "Search service",
            "A server that keeps keys for outside search engines, yours or your company's. It gets your words when one of them is on.",
        ),
    ]
}

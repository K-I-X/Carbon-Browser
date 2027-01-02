use super::*;

/// Read by the program, for the blocker of each window.
pub const LEVEL: Key<&str> = key("blocking.level", "standard");
/// Read by the program, which then fetches the lists for them.
pub const ANNOYANCES: Key<bool> = key("blocking.annoyances", false);
/// Read by the program, for the blocker of each window. In a Ghost window it only reads them and keeps what is switched off there to itself.
pub const OFF: Key<&[&str]> = key("blocking.off", &[]);
/// Read by the program, which builds them into the rules; `vanta_block::check` says what is wrong in which line.
pub const RULES: Key<&[&str]> = key("blocking.rules", &[]);

pub fn defs() -> Vec<Def> {
    const LEVELS: &[Choice] = &[choice("off", "Off"), choice("standard", "Standard"), choice("strict", "Strict")];
    vec![
        LEVEL
            .def(
                Kind::Choice { options: LEVELS },
                "Ads and trackers",
                "Block ads and trackers",
                "Strict also stops reports that pages send to other sites, and pages that reach for devices in your home network. \
                 A few pages may not work with it.",
            )
            .words("adblock ad blocker advertising tracking privacy youtube"),
        ANNOYANCES
            .def(
                Kind::Toggle,
                "Ads and trackers",
                "Hide cookie questions and other notices",
                "Newsletter windows, chat bubbles and the like too. Some pages work only once their question is answered: switch \
                 blocking off for those.",
            )
            .words("cookie banner consent popup newsletter annoyances"),
        OFF.def(
            Kind::List { placeholder: "example.com" },
            "Ads and trackers",
            "Sites where nothing is blocked",
            "Their subdomains count too.",
        )
        .words("allow whitelist exception"),
        RULES
            .def(
                Kind::List { placeholder: "||ads.example.com^" },
                "Ads and trackers",
                "Your own rules",
                "One in each line, written like the rules of uBlock Origin and Adblock Plus.",
            )
            .words("filter custom element hide"),
    ]
}

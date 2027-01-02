use super::*;

/// Read by the program when it starts.
pub const OPEN: Key<&str> = key("startup.open", "continue");
/// Read by the program when it starts.
pub const PAGES: Key<&[&str]> = key("startup.pages", &[]);
/// Read by the program, which adds itself to what Windows starts.
pub const SIGN_IN: Key<bool> = key("startup.signIn", false);
/// Read by the program when it starts.
pub const CHECK_DEFAULT: Key<bool> = key("startup.checkDefault", true);

const OPENS: &[Choice] = &[
    choice("continue", "Where you left off"),
    choice("newTab", "The new tab page"),
    choice("pages", "Certain pages"),
];

pub fn defs() -> Vec<Def> {
    vec![
        OPEN.def(Kind::Choice { options: OPENS }, "When VANTA starts", "Open", "What you see when VANTA starts.")
            .words("restore session tabs continue last time"),
        PAGES
            .def(
                Kind::List { placeholder: "https://example.com" },
                "When VANTA starts",
                "Pages to open",
                "Used when VANTA opens certain pages at the start.",
            )
            .words("homepage addresses"),
        SIGN_IN
            .def(
                Kind::Toggle,
                "With Windows",
                "Start VANTA when you sign in",
                "Opens VANTA by itself when you sign in to Windows.",
            )
            .words("autostart boot login"),
        CHECK_DEFAULT.def(
            Kind::Toggle,
            "With Windows",
            "Offer to be your default browser",
            "Asks at the start when another browser opens your links.",
        ),
    ]
}

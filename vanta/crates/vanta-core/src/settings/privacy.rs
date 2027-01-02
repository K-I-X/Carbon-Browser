use super::*;

/// Read by the program, which tells the engine of every page outside Ghost windows.
pub const PASSWORDS: Key<bool> = key("privacy.passwords", false);
/// Read by the program, which tells the engine of every page outside Ghost windows.
pub const FORMS: Key<bool> = key("privacy.forms", true);

pub fn defs() -> Vec<Def> {
    vec![
        PASSWORDS
            .def(
                Kind::Toggle,
                "Passwords and forms",
                "Offer to save passwords",
                "The engine keeps them on this computer, encrypted for your Windows account, and fills them in. VANTA never sees \
                 them, so it can't show you a list. Never in Ghost windows.",
            )
            .words("login sign in autofill manager"),
        FORMS
            .def(
                Kind::Toggle,
                "Passwords and forms",
                "Remember what you type into forms",
                "Names, addresses and the like are offered again in the same kind of field. Never in Ghost windows.",
            )
            .words("autofill autocomplete address"),
    ]
}

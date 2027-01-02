use super::*;

/// Read by the interface's toolbar.
pub const HOME_BUTTON: Key<bool> = key("general.homeButton", false);
/// Read by the program for the command `page.home`.
pub const HOME_PAGE: Key<&str> = key("general.homePage", "");
/// Read by the program when a window is closed.
pub const CONFIRM_CLOSE: Key<bool> = key("general.confirmClose", false);

pub fn defs() -> Vec<Def> {
    vec![
        HOME_BUTTON.def(Kind::Toggle, "Home", "Show the home button", "Adds a home button to the toolbar."),
        HOME_PAGE
            .def(
                Kind::Text { placeholder: "New tab page" },
                "Home",
                "Home page",
                "What the home button opens. Empty opens the new tab page.",
            )
            .words("homepage address start"),
        CONFIRM_CLOSE
            .def(
                Kind::Toggle,
                "Windows",
                "Ask before closing several tabs",
                "Asks first when you close a window with more than one tab.",
            )
            .words("confirm warn quit exit"),
    ]
}

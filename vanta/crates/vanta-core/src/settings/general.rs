use super::*;

/// Read by the interface's toolbar.
pub const HOME_BUTTON: Key<bool> = key("general.homeButton", false);
/// Read by the program for the command `page.home`.
pub const HOME_PAGE: Key<&str> = key("general.homePage", "");
/// Read by the program when a window is closed.
pub const CONFIRM_CLOSE: Key<bool> = key("general.confirmClose", false);

/// Read by the interface's bookmarks bar.
pub const BOOKMARKS_BAR: Key<bool> = key("general.bookmarksBar", false);
/// Read by the interface, which then shows nothing but the page.
pub const IMMERSIVE: Key<bool> = key("general.immersive", false);
/// Read by the interface's toolbar: ids of commands, in order. Arranged on the toolbar itself.
pub const TOOLBAR: Key<&[&str]> = key("general.toolbar", &["tabs.split", "tabs.overview"]);
/// Read by the interface's sidebar: the keys at its foot.
pub const SIDE_KEYS: Key<&[&str]> = key("general.sideKeys", &["tabs.overview", "settings.open"]);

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
        BOOKMARKS_BAR
            .def(Kind::Toggle, "Toolbar", "Show the bookmarks bar", "A row below the address bar with the bookmarks you keep there.")
            .words("favourites favorites"),
        IMMERSIVE
            .def(
                Kind::Toggle,
                "Toolbar",
                "Show only the page",
                "Tabs and the address bar hide until the mouse is at the edge of the window.",
            )
            .words("immersive hide focus clean"),
        TOOLBAR.def(Kind::List { placeholder: "" }, "Toolbar", "Toolbar", "The tools on the toolbar."),
        SIDE_KEYS.def(Kind::List { placeholder: "" }, "Toolbar", "Sidebar tools", "The tools at the foot of the sidebar."),
    ]
}

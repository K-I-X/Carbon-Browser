//! Settings and commands whose feature is still being built. They are left out of the settings page and the list of
//! shortcuts, so nobody meets a switch that does nothing. Whoever builds the feature takes its line out of here; the
//! tests in `settings` and `keys` say so when it is forgotten.

pub const SETTINGS: &[&str] = &[
    "general.homeButton",
    "startup.signIn",
    "startup.checkDefault",
    "tabs.layout",
    "tabs.previews",
    "tabs.duplicates",
    "downloads.folder",
    "downloads.ask",
    "downloads.notify",
    "accessibility.zoom",
    "accessibility.textSize",
    "accessibility.motion",
    "accessibility.contrast",
    "accessibility.focus",
];

/// The same for commands: `keys::COMMANDS` holds them all, with their shortcuts.
pub const COMMANDS: &[&str] = &[
    "tabs.search",
    "tabs.overview",
    "tabs.split",
    "tabs.vertical",
    "spaces.next",
    "spaces.previous",
    "address.focus",
    "address.search",
    "command.open",
    "ai.open",
    "page.reader",
    "page.pictureInPicture",
    "bookmarks.add",
    "bookmarks.addAll",
    "bookmarks.bar",
    "bookmarks.open",
    "history.open",
    "history.clear",
    "downloads.open",
    "settings.open",
    "pulse.open",
    "menu.open",
];

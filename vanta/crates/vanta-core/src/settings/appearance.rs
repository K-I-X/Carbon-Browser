use super::*;

// The interface reads most of these in `ui/src/look/look.ts`. Its themes are in `ui/src/look/themes.ts`, with these ids.

/// Read by the interface.
pub const THEME: Key<&str> = key("appearance.theme", "obsidian");
/// Read by the interface.
pub const FOLLOW: Key<bool> = key("appearance.followWindows", false);
/// Read by the interface.
pub const DAY: Key<&str> = key("appearance.dayTheme", "glacier");
/// Read by the interface.
pub const NIGHT: Key<&str> = key("appearance.nightTheme", "obsidian");
/// Read by the interface.
pub const OWN_ACCENT: Key<bool> = key("appearance.ownAccent", false);
/// Read by the interface.
pub const ACCENT: Key<&str> = key("appearance.accent", "#dddee3");
/// Read by the interface's new tab page. Its wallpapers are in `ui/src/wallpaper/registry.ts`, with these ids.
pub const WALLPAPER: Key<&str> = key("appearance.wallpaper", "metal");
/// Read by the interface's new tab page: the address of the person's own picture or video. Set by choosing one.
pub const WALLPAPER_FILE: Key<&str> = key("appearance.wallpaperFile", "");
/// Read by the interface: `metal.grain=0.5`, one line for each that was changed. It checks and clamps them itself.
pub const WALLPAPER_OPTIONS: Key<&[&str]> = key("appearance.wallpaperOptions", &[]);
/// Read by the interface's new tab page.
pub const NEW_TAB: Key<&str> = key("appearance.newTab", "minimal");
/// Read by the interface's new tab page.
pub const CLOCK: Key<bool> = key("appearance.clock", true);
/// Read by the interface's new tab page: `closed 2`, a widget and its size, in the order they stand.
pub const WIDGETS: Key<&[&str]> = key("appearance.widgets", &["closed wide", "spaces small"]);
/// Read by the program, which asks Windows for it.
pub const MATERIAL: Key<&str> = key("appearance.material", "mica");
/// Read by the interface.
pub const SEE_THROUGH: Key<f64> = key("appearance.seeThrough", 35.0);
/// Read by the interface, which reports the corners of pages to the program.
pub const CORNERS: Key<f64> = key("appearance.corners", 7.0);
/// Read by the interface.
pub const ROWS: Key<&str> = key("appearance.rows", "32");
/// Read by the interface.
pub const LIFE: Key<&str> = key("appearance.life", "full");
/// Read by the interface.
pub const SPEED: Key<f64> = key("appearance.speed", 1.0);

const THEMES: &[Choice] = &[
    choice("obsidian", "Obsidian"),
    choice("glacier", "Glacier"),
    choice("eclipse", "Eclipse"),
    choice("inferno", "Inferno"),
    choice("titanium", "Titanium"),
    choice("aurora", "Aurora"),
    choice("royal", "Royal"),
    choice("spectre", "Spectre"),
    choice("nebula", "Nebula"),
    choice("monochrome", "Monochrome"),
    choice("sandstone", "Sandstone"),
    choice("emerald", "Emerald"),
];
const WALLPAPERS: &[Choice] = &[
    choice("metal", "Turned metal"),
    choice("silver", "Liquid silver"),
    choice("glass", "Smoked glass"),
    choice("filings", "Iron filings"),
    choice("aurora", "Aurora"),
    choice("picture", "Your picture"),
    choice("video", "Your video"),
    choice("none", "None"),
];
const NEW_TABS: &[Choice] = &[choice("minimal", "Minimal"), choice("productive", "Productive")];
const MATERIALS: &[Choice] =
    &[choice("mica", "Mica, from the wallpaper"), choice("acrylic", "Acrylic, from what is behind"), choice("none", "None")];
const HEIGHTS: &[Choice] = &[choice("28", "Compact"), choice("32", "Normal"), choice("36", "Roomy")];
const LIVES: &[Choice] = &[choice("full", "Full"), choice("calm", "Calm"), choice("off", "Off")];

pub fn defs() -> Vec<Def> {
    vec![
        THEME.def(Kind::Choice { options: THEMES }, "Theme", "Theme", "The colours of the whole window.").words("colour dark light look skin"),
        FOLLOW
            .def(Kind::Toggle, "Theme", "Follow Windows' light and dark", "Wears one theme while Windows is light and another while it is dark.")
            .words("day night automatic mode"),
        DAY.def(Kind::Choice { options: THEMES }, "Theme", "While Windows is light", "The theme for the day.").words("day light"),
        NIGHT.def(Kind::Choice { options: THEMES }, "Theme", "While Windows is dark", "The theme for the night.").words("night dark"),
        OWN_ACCENT
            .def(Kind::Toggle, "Accent", "Use an accent of my own", "Instead of the one that belongs to the theme.")
            .words("colour highlight"),
        ACCENT
            .def(
                Kind::Color,
                "Accent",
                "Accent",
                "The colour of anything that is switched on. VANTA makes it a little lighter or darker where words on it couldn't be read.",
            )
            .words("colour highlight"),
        WALLPAPER
            .def(Kind::Choice { options: WALLPAPERS }, "Wallpaper", "Wallpaper", "What lies behind a new tab. It answers your pointer.")
            .words("background picture new tab live animated"),
        WALLPAPER_FILE.def(Kind::Text { placeholder: "" }, "Wallpaper", "Your own picture or video", "VANTA's copy of the file you chose."),
        WALLPAPER_OPTIONS
            .def(Kind::List { placeholder: "metal.grain=1" }, "Wallpaper", "Fine tuning of the wallpaper", "How strong each part of it is.")
            .words("grain lamp speed background"),
        NEW_TAB
            .def(
                Kind::Choice { options: NEW_TABS },
                "New tab page",
                "Arrangement",
                "Minimal is the wallpaper, the search field and the clock. Productive adds your widgets.",
            )
            .words("layout widgets start page home"),
        CLOCK.def(Kind::Toggle, "New tab page", "Show the clock", "The day as a dial above the search field.").words("time date dial"),
        WIDGETS
            .def(Kind::List { placeholder: "closed wide" }, "New tab page", "Widgets", "What stands on the productive page, and in which order.")
            .words("recently closed spaces cards"),
        MATERIAL
            .def(Kind::Choice { options: MATERIALS }, "Window", "Material", "What shows through where no page is. Needs Windows 11.")
            .words("mica acrylic blur glass transparency"),
        SEE_THROUGH
            .def(
                Kind::Number { min: 0.0, max: 100.0, step: 5.0, unit: "%" },
                "Window",
                "See-through",
                "How much of the material you see. All of it is as much as the words can take.",
            )
            .words("transparency opacity glass"),
        CORNERS
            .def(
                Kind::Number { min: 0.0, max: 16.0, step: 1.0, unit: "px" },
                "Window",
                "Page corners",
                "0 is square, and gives the page every pixel.",
            )
            .words("radius round"),
        ROWS.def(Kind::Choice { options: HEIGHTS }, "Window", "Size of tabs and lists", "Compact also makes the icons of tabs smaller.").words("compact density row height"),
        LIFE
            .def(
                Kind::Choice { options: LIVES },
                "Movement",
                "How alive VANTA is",
                "Full: light follows the pointer and things move with weight. Calm: they answer without extras. Off: they change at once.",
            )
            .words("animation motion reflections effects"),
        SPEED
            .def(
                Kind::Number { min: 0.5, max: 2.0, step: 0.25, unit: "×" },
                "Movement",
                "Speed",
                "1 is normal, 2 is twice as quick.",
            )
            .words("animation motion fast slow"),
    ]
}

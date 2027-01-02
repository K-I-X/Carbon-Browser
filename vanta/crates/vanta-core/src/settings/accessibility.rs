use super::*;

/// Read by the program when a page opens that has no zoom of its own.
pub const ZOOM: Key<f64> = key("accessibility.zoom", 100.0);
/// Read by the program, which draws the interface larger.
pub const TEXT_SIZE: Key<f64> = key("accessibility.textSize", 100.0);
/// Read by the interface.
pub const MOTION: Key<&str> = key("accessibility.motion", "system");
/// Read by the interface.
pub const CONTRAST: Key<&str> = key("accessibility.contrast", "system");
/// Read by the interface.
pub const FOCUS: Key<bool> = key("accessibility.focus", false);

const MOTIONS: &[Choice] = &[choice("system", "Same as Windows"), choice("less", "Less"), choice("full", "All of it")];
const CONTRASTS: &[Choice] = &[choice("system", "Same as Windows"), choice("more", "More contrast")];

pub fn defs() -> Vec<Def> {
    vec![
        ZOOM.def(
            Kind::Number { min: 25.0, max: 500.0, step: 5.0, unit: "%" },
            "Size",
            "Page zoom",
            "The size of every website, unless you changed it for that site.",
        )
        .words("bigger larger text default"),
        TEXT_SIZE
            .def(
                Kind::Number { min: 80.0, max: 200.0, step: 5.0, unit: "%" },
                "Size",
                "Size of VANTA's interface",
                "Makes tabs, menus and settings smaller or larger.",
            )
            .words("scale font bigger"),
        MOTION
            .def(
                Kind::Choice { options: MOTIONS },
                "Sight and motion",
                "Movement",
                "Less movement replaces slides and zooms with short fades.",
            )
            .words("reduced motion animation"),
        CONTRAST
            .def(
                Kind::Choice { options: CONTRASTS },
                "Sight and motion",
                "Contrast",
                "More contrast makes borders and secondary text stand out.",
            )
            .words("high contrast"),
        FOCUS
            .def(
                Kind::Toggle,
                "Keyboard",
                "Always show what has the keyboard",
                "Draws a ring around the focused control, also after a click.",
            )
            .words("focus ring outline"),
    ]
}

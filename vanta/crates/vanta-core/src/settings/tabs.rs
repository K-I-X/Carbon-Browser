use super::*;

/// Read by the interface, which draws the tabs.
pub const LAYOUT: Key<&str> = key("tabs.layout", "horizontal");
/// Read by `vanta-core/src/tabs/book.rs`.
pub const NEW_TAB: Key<&str> = key("tabs.newTab", "end");
/// Read by the program when a window runs out of tabs.
pub const LAST_TAB: Key<&str> = key("tabs.lastTab", "close");
/// Read by the program for the commands `tabs.next` and `tabs.previous`.
pub const CTRL_TAB: Key<&str> = key("tabs.ctrlTab", "order");
/// Read by the interface's tabs.
pub const PREVIEWS: Key<bool> = key("tabs.previews", true);
/// Read by the interface, which offers to switch to the open tab.
pub const DUPLICATES: Key<bool> = key("tabs.duplicates", true);
/// Read by `vanta-core/src/tabs/rest.rs`.
pub const SLEEP: Key<bool> = key("tabs.sleep", true);
/// Read by `vanta-core/src/tabs/rest.rs`.
pub const SLEEP_AFTER: Key<f64> = key("tabs.sleepAfter", 1.0);
/// Read by `vanta-core/src/tabs/rest.rs`.
pub const UNLOAD: Key<&str> = key("tabs.unload", "1");
/// Read by `vanta-core/src/tabs/rest.rs`.
pub const KEEP: Key<&[&str]> = key("tabs.keep", &[]);

/// Read by the interface: how the list of tabs at the side stands. Picked together with the layout.
pub const SIDE: Key<&str> = key("tabs.side", "wide");
/// Read by the interface: the sidebar's width, changed by pulling its edge.
pub const WIDTH: Key<f64> = key("tabs.width", 246.0);

const LAYOUTS: &[Choice] = &[choice("horizontal", "Across the top"), choice("vertical", "Down the side")];
const SIDES: &[Choice] = &[
    choice("wide", "Wide"),
    choice("narrow", "Narrow, opens when pointed at"),
    choice("pinned", "Narrow, kept open"),
    choice("hidden", "Hidden until pointed at"),
];
const NEW_TABS: &[Choice] = &[choice("end", "After the last tab"), choice("next", "Next to the current tab")];
const LAST_TABS: &[Choice] = &[choice("close", "Close the window"), choice("newTab", "Open a new tab")];
const CTRL_TABS: &[Choice] = &[choice("order", "The next tab in order"), choice("recent", "The tab you used last")];
const UNLOADS: &[Choice] = &[
    choice("never", "Never"),
    choice("6", "After 6 hours"),
    choice("4", "After 4 hours"),
    choice("2", "After 2 hours"),
    choice("1", "After 1 hour"),
    choice("0.5", "After 30 minutes"),
];

pub fn defs() -> Vec<Def> {
    vec![
        LAYOUT
            .def(Kind::Choice { options: LAYOUTS }, "Tab bar", "Where tabs are", "Tabs across the top or in a list at the side.")
            .words("vertical horizontal sidebar position"),
        NEW_TAB.def(Kind::Choice { options: NEW_TABS }, "Opening and closing", "New tabs open", "Where a new tab goes."),
        LAST_TAB.def(
            Kind::Choice { options: LAST_TABS },
            "Opening and closing",
            "When you close the last tab",
            "What happens to a window without tabs.",
        ),
        CTRL_TAB
            .def(Kind::Choice { options: CTRL_TABS }, "Opening and closing", "Ctrl+Tab goes to", "The order Ctrl+Tab follows.")
            .words("switch recent mru"),
        PREVIEWS
            .def(Kind::Toggle, "Tab bar", "Show a preview on hover", "Pointing at a tab shows its title, address and a picture.")
            .words("thumbnail card"),
        DUPLICATES
            .def(
                Kind::Toggle,
                "Opening and closing",
                "Point out pages that are already open",
                "Offers to switch to the open tab when you go to the same page again.",
            )
            .words("duplicate same twice"),
        SLEEP
            .def(
                Kind::Toggle,
                "Memory",
                "Let unused tabs sleep",
                "A sleeping tab stops working in the background and continues where it was when you open it. Tabs that play \
                 sound, are in a call or download something stay awake.",
            )
            .words("suspend freeze memory saver battery"),
        SLEEP_AFTER.def(
            Kind::Number { min: 1.0, max: 240.0, step: 1.0, unit: "minutes" },
            "Memory",
            "Sleep after",
            "How long a tab has to be unused.",
        ),
        UNLOAD
            .def(
                Kind::Choice { options: UNLOADS },
                "Memory",
                "Unload tabs",
                "An unloaded tab gives its memory back. When you open it, it loads again and scrolls to where you were. Pinned tabs, \
                 tabs with text you typed and tabs that are doing something for you are never unloaded.",
            )
            .words("discard memory saver ram"),
        KEEP.def(
            Kind::List { placeholder: "example.com" },
            "Memory",
            "Always keep these sites awake",
            "Tabs on these sites never sleep and are never unloaded.",
        )
        .words("exception whitelist allow active"),
        SIDE.def(Kind::Choice { options: SIDES }, "Tab bar", "Sidebar", "How much room the list of tabs at the side takes."),
        WIDTH.def(
            Kind::Number { min: 176.0, max: 440.0, step: 1.0, unit: "pixels" },
            "Tab bar",
            "Width of the sidebar",
            "You can also pull the sidebar's edge.",
        ),
    ]
}

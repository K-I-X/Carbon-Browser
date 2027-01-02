use super::*;

/// Read by the program's downloads. Empty is Windows' own Downloads folder.
pub const FOLDER: Key<&str> = key("downloads.folder", "");
/// Read by the program's downloads.
pub const ASK: Key<bool> = key("downloads.ask", false);
/// Read by the program's downloads.
pub const NOTIFY: Key<bool> = key("downloads.notify", true);

pub fn defs() -> Vec<Def> {
    vec![
        FOLDER
            .def(Kind::Folder, "Saving", "Save files in", "Where downloads go. Empty is your Downloads folder.")
            .words("location path directory"),
        ASK.def(Kind::Toggle, "Saving", "Ask where to save each file", "Lets you pick the folder and name every time."),
        NOTIFY.def(
            Kind::Toggle,
            "When a download is done",
            "Tell me when a download is done",
            "Shows a notification when VANTA isn't the window in front.",
        ),
    ]
}

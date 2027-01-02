use super::*;

/// Read by `vanta-core/src/keys.rs`.
pub const SHORTCUTS: Key<Empty<BTreeMap<String, Vec<String>>>> = key("keyboard.shortcuts", Empty::new());

pub fn defs() -> Vec<Def> {
    vec![
        SHORTCUTS
            .def(Kind::Keys, "Shortcuts", "Keyboard shortcuts", "Every command with its shortcuts. Click one to change it.")
            .words("keys hotkeys bindings"),
    ]
}

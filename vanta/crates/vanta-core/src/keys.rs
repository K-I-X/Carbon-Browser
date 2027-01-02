//! What the keyboard can do: the commands, their default shortcuts, the person's own, and which command a key press means.
use crate::{
    api::keys::{Command, KeysCmd},
    settings::{Change, Settings, arriving, keyboard},
};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/// A command as it is built in.
struct Known {
    id: &'static str,
    title: &'static str,
    group: &'static str,
    keys: &'static [&'static str],
    /// The page in front gets the key first and may use it itself, as web apps do with Ctrl+S.
    page_first: bool,
}

const fn vanta(id: &'static str, group: &'static str, title: &'static str, keys: &'static [&'static str]) -> Known {
    Known { id, title, group, keys, page_first: false }
}
const fn page(id: &'static str, group: &'static str, title: &'static str, keys: &'static [&'static str]) -> Known {
    Known { id, title, group, keys, page_first: true }
}

/// Every command with its default shortcuts: the brief's, and around them Chromium's. `vanta` ones work whatever page is
/// in front, so a page can't hold on to the person by taking Ctrl+W.
const COMMANDS: &[Known] = &[
    vanta("tabs.new", "Tabs", "New tab", &["Ctrl+T"]),
    vanta("tabs.close", "Tabs", "Close tab", &["Ctrl+W", "Ctrl+F4"]),
    vanta("tabs.reopen", "Tabs", "Reopen what was closed last", &["Ctrl+Shift+T"]),
    vanta("tabs.next", "Tabs", "Next tab", &["Ctrl+Tab", "Ctrl+PageDown"]),
    vanta("tabs.previous", "Tabs", "Previous tab", &["Ctrl+Shift+Tab", "Ctrl+PageUp"]),
    vanta("tabs.go1", "Tabs", "Go to tab 1", &["Ctrl+1"]),
    vanta("tabs.go2", "Tabs", "Go to tab 2", &["Ctrl+2"]),
    vanta("tabs.go3", "Tabs", "Go to tab 3", &["Ctrl+3"]),
    vanta("tabs.go4", "Tabs", "Go to tab 4", &["Ctrl+4"]),
    vanta("tabs.go5", "Tabs", "Go to tab 5", &["Ctrl+5"]),
    vanta("tabs.go6", "Tabs", "Go to tab 6", &["Ctrl+6"]),
    vanta("tabs.go7", "Tabs", "Go to tab 7", &["Ctrl+7"]),
    vanta("tabs.go8", "Tabs", "Go to tab 8", &["Ctrl+8"]),
    vanta("tabs.goLast", "Tabs", "Go to the last tab", &["Ctrl+9"]),
    page("tabs.moveRight", "Tabs", "Move tab right", &["Ctrl+Shift+PageDown"]),
    page("tabs.moveLeft", "Tabs", "Move tab left", &["Ctrl+Shift+PageUp"]),
    page("tabs.search", "Tabs", "Search tabs", &["Ctrl+Shift+E"]),
    page("tabs.overview", "Tabs", "Show all tabs", &[]),
    page("tabs.duplicate", "Tabs", "Duplicate tab", &[]),
    page("tabs.pin", "Tabs", "Pin or unpin tab", &[]),
    page("tabs.mute", "Tabs", "Mute or unmute tab", &["Ctrl+M"]),
    page("tabs.split", "Tabs", "Split screen", &["Ctrl+Shift+S"]),
    page("tabs.vertical", "Tabs", "Switch between tabs on top and at the side", &["Ctrl+Shift+Comma"]),
    vanta("window.new", "Windows", "New window", &["Ctrl+N"]),
    vanta("window.ghost", "Windows", "New Ghost window", &["Ctrl+Shift+N"]),
    vanta("window.close", "Windows", "Close window", &["Ctrl+Shift+W"]),
    vanta("window.fullscreen", "Windows", "Full screen", &["F11"]),
    page("spaces.next", "Spaces", "Next Space", &["Ctrl+Alt+Right"]),
    page("spaces.previous", "Spaces", "Previous Space", &["Ctrl+Alt+Left"]),
    page("address.focus", "Address bar", "Go to the address bar", &["Ctrl+L", "Alt+D", "F6"]),
    page("address.search", "Address bar", "Search the web", &["Ctrl+E"]),
    vanta("command.open", "VANTA", "Command palette", &["Ctrl+K"]),
    vanta("ai.open", "VANTA", "VANTA Intelligence", &["Ctrl+Shift+A"]),
    page("page.back", "Page", "Back", &["Alt+Left", "BrowserBack"]),
    page("page.forward", "Page", "Forward", &["Alt+Right", "BrowserForward"]),
    page("page.reload", "Page", "Reload", &["Ctrl+R", "F5", "BrowserRefresh"]),
    page("page.reloadHard", "Page", "Reload everything again", &["Ctrl+Shift+R", "Ctrl+F5", "Shift+F5"]),
    page("page.home", "Page", "Home page", &["Alt+Home", "BrowserHome"]),
    page("page.find", "Page", "Find on the page", &["Ctrl+F"]),
    page("page.findNext", "Page", "Find the next one", &["Ctrl+G", "F3"]),
    page("page.findPrevious", "Page", "Find the one before", &["Ctrl+Shift+G", "Shift+F3"]),
    page("page.zoomIn", "Page", "Zoom in", &["Ctrl+Plus", "Ctrl+Shift+Plus"]),
    page("page.zoomOut", "Page", "Zoom out", &["Ctrl+Minus", "Ctrl+Shift+Minus"]),
    page("page.zoomReset", "Page", "Normal size", &["Ctrl+0"]),
    page("page.print", "Page", "Print", &["Ctrl+P"]),
    page("page.save", "Page", "Save page", &["Ctrl+S"]),
    page("page.source", "Page", "Show the page's source", &["Ctrl+U"]),
    page("page.openFile", "Page", "Open a file", &["Ctrl+O"]),
    page("page.reader", "Page", "Reader mode", &["F9"]),
    page("page.readAloud", "Page", "Read aloud", &["Ctrl+Shift+U"]),
    page("page.translate", "Page", "Translate this page", &[]),
    page("page.picture", "Page", "Take a screenshot", &["Ctrl+Shift+X"]),
    page("page.pdf", "Page", "Save as PDF", &[]),
    page("page.copyLink", "Page", "Copy link", &[]),
    page("page.share", "Page", "Share", &[]),
    page("page.qr", "Page", "QR code", &[]),
    page("page.media", "Page", "What is playing", &[]),
    page("page.pictureInPicture", "Page", "Picture in picture", &[]),
    page("page.permissions", "Page", "What this site may do", &[]),
    vanta("page.devtools", "Page", "Developer tools", &["F12", "Ctrl+Shift+I", "Ctrl+Shift+J"]),
    page("page.star", "Page", "Bookmark this page", &["Ctrl+D"]),
    page("bookmarks.addAll", "Library", "Bookmark all tabs", &["Ctrl+Shift+D"]),
    page("bookmarks.bar", "Library", "Bookmarks bar", &["Ctrl+Shift+B"]),
    page("bookmarks.open", "Library", "Bookmarks", &["Ctrl+Shift+O"]),
    page("bookmarks.import", "Library", "Bring in bookmarks from a file", &[]),
    page("bookmarks.export", "Library", "Write all bookmarks to a file", &[]),
    page("history.open", "Library", "History", &["Ctrl+H"]),
    page("history.clear", "Library", "Clear browsing data", &["Ctrl+Shift+Delete"]),
    page("downloads.open", "Library", "Downloads", &["Ctrl+J"]),
    page("settings.open", "VANTA", "Settings", &["Ctrl+Comma"]),
    page("tools.calculator", "VANTA", "Calculator and units", &[]),
    vanta("tools.tasks", "VANTA", "Task manager", &["Shift+Escape"]),
    page("extensions.open", "VANTA", "Extensions", &[]),
    page("accessibility.open", "VANTA", "Accessibility", &[]),
    page("passwords.open", "VANTA", "Passwords and forms", &[]),
    page("pulse.open", "VANTA", "VANTA Pulse", &[]),
    page("menu.open", "VANTA", "VANTA's menu", &["Alt+F"]),
    page("tools.open", "VANTA", "Browser Tools", &["Alt+E"]),
];

fn commands() -> impl Iterator<Item = &'static Known> {
    // The tests work with all of them, built already or not.
    COMMANDS.iter().filter(|c| cfg!(test) || !arriving::COMMANDS.contains(&c.id))
}

/// Key names, and the numbers Windows has for them (virtual-key codes). The number pad does the same as the keys it
/// repeats. Letters and digits are their own code.
const NAMED: &[(&str, &[u16])] = &[
    ("Backspace", &[0x08]),
    ("Tab", &[0x09]),
    ("Enter", &[0x0D]),
    ("Escape", &[0x1B]),
    ("Space", &[0x20]),
    ("PageUp", &[0x21]),
    ("PageDown", &[0x22]),
    ("End", &[0x23]),
    ("Home", &[0x24]),
    ("Left", &[0x25]),
    ("Up", &[0x26]),
    ("Right", &[0x27]),
    ("Down", &[0x28]),
    ("Insert", &[0x2D]),
    ("Delete", &[0x2E]),
    ("BrowserBack", &[0xA6]),
    ("BrowserForward", &[0xA7]),
    ("BrowserRefresh", &[0xA8]),
    ("BrowserHome", &[0xAC]),
    ("Semicolon", &[0xBA]),
    ("Plus", &[0xBB, 0x6B]),
    ("Comma", &[0xBC]),
    ("Minus", &[0xBD, 0x6D]),
    ("Period", &[0xBE]),
    ("Slash", &[0xBF]),
    ("Backquote", &[0xC0]),
    ("BracketLeft", &[0xDB]),
    ("Backslash", &[0xDC]),
    ("BracketRight", &[0xDD]),
    ("Quote", &[0xDE]),
];

/// A key with the modifiers that are held. Written `Ctrl+Alt+Shift+T`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Shortcut {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    key: String,
}

impl Shortcut {
    /// From a Windows key message. `None` for a key no shortcut can have, Ctrl and Shift themselves among them.
    pub fn from_vk(vk: u16, ctrl: bool, shift: bool, alt: bool) -> Option<Shortcut> {
        let key = match vk {
            0x30..=0x39 | 0x41..=0x5A => char::from(vk as u8).to_string(),
            0x60..=0x69 => (vk - 0x60).to_string(),
            0x70..=0x87 => format!("F{}", vk - 0x6F),
            _ => NAMED.iter().find(|(_, codes)| codes.contains(&vk))?.0.to_string(),
        };
        Some(Shortcut { ctrl, alt, shift, key })
    }

    pub fn parse(text: &str) -> Option<Shortcut> {
        let mut shortcut = Shortcut { ctrl: false, alt: false, shift: false, key: String::new() };
        let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
        let key = parts.pop()?;
        for part in parts {
            let held = match part.to_ascii_lowercase().as_str() {
                "ctrl" => &mut shortcut.ctrl,
                "alt" => &mut shortcut.alt,
                "shift" => &mut shortcut.shift,
                _ => return None,
            };
            if std::mem::replace(held, true) {
                return None;
            }
        }
        let upper = key.to_ascii_uppercase();
        let letter = upper.len() == 1 && upper.as_bytes()[0].is_ascii_alphanumeric();
        let function = upper.strip_prefix('F').is_some_and(|n| !n.starts_with('0') && n.parse().is_ok_and(|n| (1..=24).contains(&n)));
        shortcut.key = match NAMED.iter().find(|(name, _)| name.eq_ignore_ascii_case(key)) {
            Some((name, _)) => name.to_string(),
            None if letter || function => upper,
            None => return None,
        };
        Some(shortcut)
    }

    /// Why this can't be a shortcut, as a sentence.
    fn problem(&self) -> Option<String> {
        let (key, one) = (self.key.as_str(), self.key.len() == 1);
        let function = !one && key.starts_with('F') || key.starts_with("Browser");
        let types = one || ["Space", "Plus", "Minus", "Comma", "Period", "Slash", "Semicolon", "Backquote", "Quote"].contains(&key)
            || key.starts_with("Bra")
            || key == "Backslash";
        let (ctrl, alt, shift) = (self.ctrl, self.alt, self.shift);
        let windows = alt && !ctrl && ["Tab", "F4", "Space", "Escape"].contains(&key)
            || alt && ctrl && key == "Delete"
            || ctrl && !alt && key == "Escape";
        let edits = ctrl && !alt && ["A", "C", "V", "X", "Y", "Z", "Left", "Right", "Up", "Down", "Home", "End", "Insert", "Backspace", "Enter"].contains(&key)
            && !(shift && ["A", "C", "X", "Y"].contains(&key))
            || ctrl && !alt && !shift && key == "Delete";
        if windows {
            Some(format!("Windows uses {self} itself."))
        } else if edits {
            Some(format!("{self} is for writing and editing text on every page."))
        } else if ctrl && alt && types {
            Some(format!("On many keyboards {self} types a character. Leave out Ctrl or Alt."))
        } else if !ctrl && !alt && !function && !(shift && key == "Escape") {
            Some(format!("{self} alone is for typing. Add Ctrl or Alt."))
        } else {
            None
        }
    }
}

impl std::fmt::Display for Shortcut {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for (held, name) in [(self.ctrl, "Ctrl+"), (self.alt, "Alt+"), (self.shift, "Shift+")] {
            f.write_str(if held { name } else { "" })?;
        }
        f.write_str(&self.key)
    }
}

/// The setting `keyboard.shortcuts`: only the commands the person changed.
type Own = BTreeMap<String, Vec<String>>;

/// Which shortcut means which command, as it is now.
pub struct Keymap {
    by_key: HashMap<Shortcut, &'static Known>,
}

impl Keymap {
    /// The person's own shortcuts come first: one they gave to a command is gone from the command that has it by default.
    pub fn from(settings: &Settings) -> Keymap {
        let own = settings.get(&keyboard::SHORTCUTS);
        let mut by_key = HashMap::new();
        let mut add = |keys: &mut dyn Iterator<Item = &str>, command| {
            for key in keys.filter_map(Shortcut::parse) {
                by_key.entry(key).or_insert(command);
            }
        };
        for command in commands() {
            add(&mut own.get(command.id).into_iter().flatten().map(String::as_str), command);
        }
        for command in commands().filter(|c| !own.contains_key(c.id)) {
            add(&mut command.keys.iter().copied(), command);
        }
        Keymap { by_key }
    }

    /// The command, and whether the page in front may have the key first.
    pub fn find(&self, pressed: &Shortcut) -> Option<(&'static str, bool)> {
        self.by_key.get(pressed).map(|c| (c.id, c.page_first))
    }

    fn list(&self, own: &Own) -> Vec<Command> {
        let keys = |c: &Known| {
            let mine = own.get(c.id).map(|keys| keys.iter().map(String::as_str).collect());
            let keys = mine.unwrap_or_else(|| c.keys.to_vec()).into_iter().filter_map(Shortcut::parse);
            // Without the ones another command took.
            keys.filter(|k| self.by_key.get(k).is_some_and(|holder| holder.id == c.id)).map(|k| k.to_string()).collect()
        };
        let command = |c: &'static Known| {
            Command { id: c.id, title: c.title, group: c.group, keys: keys(c), changed: own.contains_key(c.id) }
        };
        commands().map(command).collect()
    }
}

/// Every command with its shortcuts.
pub fn list(settings: &Settings) -> Vec<Command> {
    Keymap::from(settings).list(&settings.get(&keyboard::SHORTCUTS))
}

/// Does `Set` and `Reset`; `List` changes nothing. An `Err` is a sentence for the person.
pub fn apply(cmd: &KeysCmd, settings: &mut Settings) -> Result<Change, String> {
    let mut own = settings.get(&keyboard::SHORTCUTS);
    let known = |id: &str| commands().find(|c| c.id == id).ok_or_else(|| format!("There is no command called “{id}”."));
    match cmd {
        // The program's own work.
        KeysCmd::List | KeysCmd::Record { .. } | KeysCmd::Run { .. } => return Ok(Change::default()),
        KeysCmd::Reset { command: None } => own.clear(),
        KeysCmd::Reset { command: Some(id) } => _ = own.remove(known(id)?.id),
        KeysCmd::Set { command, keys, take } => {
            let command = known(command)?;
            let mut wanted = vec![];
            for text in keys {
                let key = Shortcut::parse(text).ok_or_else(|| format!("“{text}” isn't a shortcut."))?;
                if let Some(why) = key.problem() {
                    return Err(why);
                }
                if !wanted.contains(&key) {
                    wanted.push(key);
                }
            }
            let map = Keymap::from(settings);
            for key in &wanted {
                let Some(other) = map.by_key.get(key).filter(|c| c.id != command.id) else { continue };
                if !take {
                    return Err(format!("{key} already does “{}”.", other.title));
                }
                // A default gives way by itself; the person's own has to be taken away.
                if let Some(theirs) = own.get_mut(other.id) {
                    theirs.retain(|k| Shortcut::parse(k).as_ref() != Some(key));
                }
            }
            own.insert(command.id.into(), wanted.iter().map(Shortcut::to_string).collect());
        }
    }
    own.retain(|id, keys| commands().any(|c| c.id == id) && !is_default(id, keys));
    settings.set(keyboard::SHORTCUTS.name, &serde_json::to_value(own).map_err(|e| e.to_string())?)
}

fn is_default(id: &str, keys: &[String]) -> bool {
    commands().any(|c| c.id == id && c.keys == keys)
}

/// Checks the setting `keyboard.shortcuts`. Commands this VANTA doesn't know may stay: Sync can bring them from a newer
/// one.
pub fn check(value: &Value) -> Result<Value, String> {
    let own: Own = serde_json::from_value(value.clone()).map_err(|_| "That isn't a list of shortcuts.".to_string())?;
    if own.len() > 500 {
        return Err("Those are too many shortcuts.".into());
    }
    let mut taken = HashMap::new();
    for (id, keys) in &own {
        for text in keys {
            let key = Shortcut::parse(text).ok_or_else(|| format!("“{text}” isn't a shortcut."))?;
            if let Some(why) = key.problem() {
                return Err(why);
            }
            if taken.insert(key, id).is_some_and(|other| other != id) {
                return Err(format!("{text} is there for two commands."));
            }
        }
    }
    Ok(value.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn press(map: &Keymap, text: &str) -> Option<&'static str> {
        map.find(&Shortcut::parse(text).unwrap()).map(|(id, _)| id)
    }
    fn set(s: &mut Settings, command: &str, keys: &[&str], take: bool) -> Result<Change, String> {
        apply(&KeysCmd::Set { command: command.into(), keys: keys.iter().map(|k| k.to_string()).collect(), take }, s)
    }
    fn keys(s: &Settings, id: &str) -> Vec<String> {
        list(s).into_iter().find(|c| c.id == id).unwrap().keys
    }

    #[test]
    fn the_defaults_are_possible_and_dont_collide() {
        let mut taken = HashMap::new();
        for command in COMMANDS {
            for text in command.keys {
                let key = Shortcut::parse(text).unwrap_or_else(|| panic!("{text}"));
                assert_eq!(key.to_string(), *text, "written the one way");
                assert_eq!(key.problem(), None, "{text}");
                if let Some(other) = taken.insert(key, command.id) {
                    panic!("{text} is for both {other} and {}", command.id);
                }
            }
        }
    }

    #[test]
    fn the_briefs_shortcuts_are_all_there() {
        let all = |key: &str| COMMANDS.iter().find(|c| c.keys.contains(&key)).map(|c| c.id);
        for (key, id) in [
            ("Ctrl+T", "tabs.new"),
            ("Ctrl+W", "tabs.close"),
            ("Ctrl+Shift+T", "tabs.reopen"),
            ("Ctrl+L", "address.focus"),
            ("Ctrl+K", "command.open"),
            ("Ctrl+N", "window.new"),
            ("Ctrl+Shift+N", "window.ghost"),
            ("Ctrl+Tab", "tabs.next"),
            ("Ctrl+Shift+Tab", "tabs.previous"),
            ("Ctrl+D", "page.star"),
            ("Ctrl+H", "history.open"),
            ("Ctrl+J", "downloads.open"),
            ("Ctrl+F", "page.find"),
            ("Ctrl+Shift+A", "ai.open"),
            ("Ctrl+Shift+S", "tabs.split"),
            ("F11", "window.fullscreen"),
            ("F12", "page.devtools"),
            ("Alt+Left", "page.back"),
            ("Alt+Right", "page.forward"),
        ] {
            assert_eq!(all(key), Some(id), "{key}");
        }
    }

    #[test]
    fn keys_come_from_windows_codes() {
        let key = |vk, ctrl, shift, alt| Shortcut::from_vk(vk, ctrl, shift, alt).map(|s| s.to_string());
        assert_eq!(key(0x54, true, true, false).as_deref(), Some("Ctrl+Shift+T"));
        assert_eq!(key(0x7A, false, false, false).as_deref(), Some("F11"));
        assert_eq!(key(0x6B, true, false, false).as_deref(), Some("Ctrl+Plus"), "the number pad zooms too");
        assert_eq!(key(0x60, true, false, false).as_deref(), Some("Ctrl+0"));
        assert_eq!(key(0x25, false, false, true).as_deref(), Some("Alt+Left"));
        assert_eq!(key(0x11, true, false, false), None, "Ctrl alone");
        for (name, codes) in NAMED {
            assert_eq!(key(codes[0], false, false, false).as_deref(), Some(*name));
            assert_eq!(Shortcut::parse(name).unwrap().to_string(), *name);
        }
    }

    #[test]
    fn shortcuts_are_read_forgivingly_and_nonsense_is_not() {
        assert_eq!(Shortcut::parse("shift + CTRL+t").unwrap().to_string(), "Ctrl+Shift+T");
        for text in ["", "Ctrl", "Ctrl+", "Ctrl+Ctrl+T", "Win+T", "Ctrl+F25", "Ctrl+F0", "Ctrl+é", "Ctrl+AB", "+"] {
            assert_eq!(Shortcut::parse(text), None, "{text}");
        }
    }

    #[test]
    fn a_shortcut_that_is_taken_says_by_what_and_can_be_taken_over() {
        let mut s = Settings::default();
        let said = set(&mut s, "tabs.new", &["Ctrl+D"], false).unwrap_err();
        assert_eq!(said, "Ctrl+D already does “Bookmark this page”.");
        let change = set(&mut s, "tabs.new", &["ctrl+d", "Ctrl+T"], true).unwrap();
        assert_eq!(change.values["keyboard.shortcuts"], json!({"tabs.new": ["Ctrl+D", "Ctrl+T"]}));
        assert_eq!(press(&Keymap::from(&s), "Ctrl+D"), Some("tabs.new"));
        assert!(keys(&s, "page.star").is_empty(), "and the list shows that it is gone there");
        // Taking it from the person's own.
        set(&mut s, "history.open", &["Ctrl+D"], true).unwrap();
        assert_eq!(keys(&s, "tabs.new"), ["Ctrl+T"]);
        assert_eq!(press(&Keymap::from(&s), "Ctrl+H"), None, "its old shortcut is gone");
        apply(&KeysCmd::Reset { command: Some("history.open".into()) }, &mut s).unwrap();
        assert_eq!(press(&Keymap::from(&s), "Ctrl+D"), Some("page.star"), "the default is free again");
        assert_eq!(press(&Keymap::from(&s), "Ctrl+H"), Some("history.open"));
        apply(&KeysCmd::Reset { command: None }, &mut s).unwrap();
        assert!(list(&s).iter().all(|c| !c.changed));
    }

    #[test]
    fn a_command_can_have_no_shortcut_and_setting_the_default_is_no_change() {
        let mut s = Settings::default();
        set(&mut s, "window.fullscreen", &[], false).unwrap();
        assert_eq!(press(&Keymap::from(&s), "F11"), None);
        set(&mut s, "window.fullscreen", &["F11"], false).unwrap();
        assert!(list(&s).iter().all(|c| !c.changed));
    }

    #[test]
    fn keys_that_people_need_cant_be_taken() {
        let mut s = Settings::default();
        for key in ["T", "Shift+T", "Tab", "Ctrl+C", "Ctrl+V", "Ctrl+Shift+V", "Ctrl+Z", "Alt+F4", "Alt+Tab", "Ctrl+Alt+E", "Ctrl+Backspace", "Nope"] {
            assert!(set(&mut s, "tabs.new", &[key], true).unwrap_err().ends_with('.'), "{key}");
        }
        for key in ["Ctrl+Shift+C", "Alt+T", "F2", "Ctrl+Alt+F2", "Ctrl+Alt+Up"] {
            set(&mut s, "tabs.new", &[key], true).unwrap();
        }
        assert!(set(&mut s, "no.such", &["F2"], true).is_err());
    }

    #[test]
    fn stored_shortcuts_are_checked() {
        assert!(check(&json!({"tabs.new": ["Ctrl+Q"], "from.the.future": ["Alt+Q"]})).is_ok());
        for bad in [json!([]), json!({"a": "Ctrl+Q"}), json!({"a": ["Q"]}), json!({"a": ["Ctrl+Q"], "b": ["Ctrl+Q"]})] {
            assert!(check(&bad).is_err(), "{bad}");
        }
    }

    /// As for settings: a command nothing does is a lie in the list of shortcuts.
    #[test]
    fn every_command_is_done_by_something() {
        let mut wrong = vec![];
        for c in COMMANDS {
            let done = crate::seen::text(c.id) || crate::seen::text(c.id.trim_end_matches(|n: char| n.is_ascii_digit()));
            match (done, arriving::COMMANDS.contains(&c.id)) {
                (false, false) => wrong.push(format!("Nothing does {}.", c.id)),
                (true, true) => wrong.push(format!("{} is done now: take it out of settings/arriving.rs.", c.id)),
                _ => {}
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        for id in arriving::COMMANDS {
            assert!(COMMANDS.iter().any(|c| c.id == *id), "arriving.rs names {id}, which doesn't exist");
        }
    }
}

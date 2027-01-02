//! Every setting, in one list, one file per section. A file holds the keys (each knows its type and default) and the words
//! the settings page shows for them. Reading goes through the key: `settings.get(&settings::tabs::SLEEP)`.
use crate::api::settings::{Choice, Def, Kind, Values};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{collections::BTreeMap, marker::PhantomData, sync::LazyLock};

pub mod accessibility;
pub mod appearance;
pub mod arriving;
pub mod blocking;
pub mod downloads;
pub mod general;
pub mod keyboard;
pub mod privacy;
pub mod search;
pub mod startup;
pub mod tabs;

type Section = (&'static str, fn() -> Vec<Def>);
/// In the order the settings page lists them.
const SECTIONS: &[Section] = &[
    ("general", general::defs),
    ("startup", startup::defs),
    ("appearance", appearance::defs),
    ("tabs", tabs::defs),
    ("search", search::defs),
    ("downloads", downloads::defs),
    ("privacy", privacy::defs),
    ("blocking", blocking::defs),
    ("accessibility", accessibility::defs),
    ("keyboard", keyboard::defs),
];

static ALL: LazyLock<Vec<Def>> = LazyLock::new(|| {
    let section = |(name, defs): &(&'static str, fn() -> Vec<Def>)| {
        defs().into_iter().map(|def| Def { section: name, ..def }).collect::<Vec<_>>()
    };
    SECTIONS.iter().flat_map(section).collect()
});

/// What the settings page shows: every setting that something already reads.
pub fn defs() -> Vec<Def> {
    ALL.iter().filter(|d| !arriving::SETTINGS.contains(&d.key)).cloned().collect()
}

fn find(key: &str) -> Option<&'static Def> {
    static BY_KEY: LazyLock<BTreeMap<&str, &Def>> = LazyLock::new(|| ALL.iter().map(|d| (d.key, d)).collect());
    BY_KEY.get(key).copied()
}

/// The name of a setting, its type and its default.
pub struct Key<T> {
    pub name: &'static str,
    pub default: T,
}

const fn key<T>(name: &'static str, default: T) -> Key<T> {
    Key { name, default }
}

impl<T: Kept> Key<T> {
    fn def(&self, kind: Kind, group: &'static str, title: &'static str, description: &'static str) -> Def {
        let default = self.default.json();
        Def { key: self.name, section: "", group, title, description, words: "", kind, default, restart: false }
    }
}

impl Def {
    fn words(self, words: &'static str) -> Def {
        Def { words, ..self }
    }
}

const fn choice(value: &'static str, label: &'static str) -> Choice {
    Choice { value, label }
}

/// A type a setting can have: how it is kept, and what reading it gives.
pub trait Kept {
    type Out: DeserializeOwned;
    fn json(&self) -> Value;
}
impl Kept for bool {
    type Out = bool;
    fn json(&self) -> Value {
        (*self).into()
    }
}
impl Kept for f64 {
    type Out = f64;
    fn json(&self) -> Value {
        (*self).into()
    }
}
impl Kept for &'static str {
    type Out = String;
    fn json(&self) -> Value {
        (*self).into()
    }
}
impl Kept for &'static [&'static str] {
    type Out = Vec<String>;
    fn json(&self) -> Value {
        (*self).into()
    }
}

/// Starts as an empty `T` (a list, a map).
pub struct Empty<T>(PhantomData<T>);
impl<T> Empty<T> {
    const fn new() -> Self {
        Empty(PhantomData)
    }
}
impl<T: DeserializeOwned + serde::Serialize + Default> Kept for Empty<T> {
    type Out = T;
    fn json(&self) -> Value {
        serde_json::to_value(T::default()).unwrap_or_default()
    }
}

/// What a change did: `values` goes to every window as `settings.changed`, `rows` to the store (`None` is a row to
/// delete: the setting is back at its default).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Change {
    pub values: Values,
    pub rows: Vec<(String, Option<Value>)>,
}

/// The settings as they are now. Holds only what differs from the defaults, and only values that passed the check.
#[derive(Debug, Default, Clone)]
pub struct Settings {
    values: Values,
    /// Stored settings this VANTA doesn't know or can't accept, with the reason. They stay in the file: a newer VANTA
    /// may have written them.
    pub ignored: Vec<String>,
}

impl Settings {
    pub fn load(stored: Values) -> Settings {
        let mut settings = Settings::default();
        for (key, value) in stored {
            match find(&key).ok_or("not a setting of this version".to_string()).and_then(|def| check(def, &value)) {
                Ok(value) => _ = settings.values.insert(key, value),
                Err(why) => settings.ignored.push(format!("{key}: {why}")),
            }
        }
        settings
    }

    pub fn get<T: Kept>(&self, key: &Key<T>) -> T::Out {
        let read = |value: &Value| serde_json::from_value(value.clone()).ok();
        let stored = self.values.get(key.name).and_then(read);
        // The default always reads back as its own type; the test below goes through all of them.
        #[allow(clippy::expect_used)]
        stored.unwrap_or_else(|| read(&key.default.json()).expect("a default has its key's type"))
    }

    pub fn set(&mut self, key: &str, value: &Value) -> Result<Change, String> {
        let def = find(key).ok_or_else(|| format!("There is no setting called “{key}”."))?;
        let value = check(def, value)?;
        if matches!(def.kind, Kind::Engine) && !crate::address::Engines::from(self).has(value.as_str().unwrap_or_default()) {
            return Err("That search engine isn't there any more. Pick another one.".into());
        }
        let mut change = Change::default();
        let now = self.values.get(key).unwrap_or(&def.default);
        if *now == value {
            return Ok(change);
        }
        let stored = (value != def.default).then(|| value.clone());
        match &stored {
            Some(value) => _ = self.values.insert(key.into(), value.clone()),
            None => _ = self.values.remove(key),
        }
        change.values.insert(key.into(), value);
        change.rows.push((key.into(), stored));
        Ok(change)
    }

    /// Back to the defaults. Changes nothing when one of the keys doesn't exist.
    pub fn reset(&mut self, keys: &[String]) -> Result<Change, String> {
        if let Some(key) = keys.iter().find(|key| find(key).is_none()) {
            return Err(format!("There is no setting called “{key}”."));
        }
        let mut change = Change::default();
        for def in keys.iter().filter_map(|key| find(key)) {
            if self.values.remove(def.key).is_some() {
                change.values.insert(def.key.into(), def.default.clone());
                change.rows.push((def.key.into(), None));
            }
        }
        Ok(change)
    }

    /// Every setting with its value, defaults included.
    pub fn all(&self) -> Values {
        let value = |d: &Def| (d.key.to_string(), self.values.get(d.key).unwrap_or(&d.default).clone());
        ALL.iter().map(value).collect()
    }

    /// These settings with a Space's own on top.
    pub fn over(&self, values: &Values) -> Settings {
        let mut all = self.clone();
        all.values.extend(Settings::load(values.clone()).values);
        all
    }
}

/// Checks a Space's own settings. Returns them cleaned, or a sentence about the first one that is wrong.
pub fn check_all(values: &Values) -> Result<Values, String> {
    let check = |(key, value): (&String, &Value)| {
        let def = find(key).ok_or_else(|| format!("There is no setting called “{key}”."))?;
        Ok((key.clone(), check(def, value)?))
    };
    values.iter().map(check).collect()
}

/// The value as it may be stored, or a sentence that says what is wrong with it.
fn check(def: &Def, value: &Value) -> Result<Value, String> {
    let wrong = |why: &str| Err(format!("{}: {why}", def.title));
    let plain = |text: &str, most: usize| text.len() <= most && !text.chars().any(char::is_control);
    match &def.kind {
        Kind::Toggle if value.is_boolean() => Ok(value.clone()),
        Kind::Toggle => wrong("this is either on or off."),
        Kind::Choice { options } if options.iter().any(|o| value.as_str() == Some(o.value)) => Ok(value.clone()),
        Kind::Choice { .. } => wrong("pick one of the choices."),
        // As a float always, or 5 and 5.0 would count as different values.
        Kind::Number { min, max, unit, .. } => match value.as_f64() {
            Some(n) if n >= *min && n <= *max => Ok(n.into()),
            _ => Err(format!("{}: pick a number from {min} to {max} {unit}", def.title).trim_end().to_string() + "."),
        },
        // `C:\…` or `\\computer\…`, or nothing for the usual one.
        Kind::Folder if value.as_str().is_some_and(|t| !t.trim().is_empty() && !is_whole_path(t.trim())) => {
            wrong(r"that has to be a whole path, like C:\Users\You\Downloads.")
        }
        Kind::Text { .. } | Kind::Folder | Kind::Engine => match value.as_str().map(str::trim) {
            Some(text) if plain(text, 2000) => Ok(text.into()),
            _ => wrong("that text is too long or has characters that can't be used."),
        },
        Kind::Color => match value.as_str() {
            Some(text) if is_color(text) => Ok(text.to_ascii_lowercase().into()),
            _ => wrong("a colour looks like #c0c4cc."),
        },
        Kind::List { .. } => {
            let Some(items) = value.as_array().filter(|items| items.len() <= 1000) else {
                return wrong("that list is too long.");
            };
            let mut kept: Vec<&str> = vec![];
            for item in items {
                match item.as_str().map(str::trim) {
                    Some(text) if !plain(text, 2000) => return wrong("one of the lines is too long."),
                    Some(text) if !text.is_empty() && !kept.contains(&text) => kept.push(text),
                    Some(_) => {}
                    None => return wrong("every line has to be text."),
                }
            }
            Ok(kept.into())
        }
        Kind::Engines => crate::address::check_engines(value),
        Kind::Keys => crate::keys::check(value),
        Kind::Secrets { services } => match serde_json::from_value::<Vec<String>>(value.clone()) {
            Ok(ids) if ids.iter().all(|id| services.iter().any(|s| s.value == id)) => Ok(ids.into()),
            _ => wrong("there is no such service."),
        },
    }
}

fn is_whole_path(text: &str) -> bool {
    let drive = text.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && text[1..].starts_with(r":\");
    drive || text.starts_with(r"\\")
}

pub(crate) fn is_color(text: &str) -> bool {
    text.len() == 7 && text.starts_with('#') && text[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_folder_is_a_whole_path() {
        let mut s = Settings::default();
        for good in ["", r"C:\Files", r"\\nas\files", "  D:\\ "] {
            s.set("downloads.folder", &good.into()).unwrap();
        }
        for bad in ["Files", r"\Files", "C:", "C:Files", "é:\\", "..\\x"] {
            assert!(s.set("downloads.folder", &bad.into()).is_err(), "{bad}");
        }
    }

    #[test]
    fn every_default_passes_its_own_check_and_every_key_is_used_once() {
        let mut keys = std::collections::HashSet::new();
        for def in ALL.iter() {
            assert!(keys.insert(def.key), "{} is there twice", def.key);
            assert_eq!(check(def, &def.default).as_ref(), Ok(&def.default), "{}", def.key);
            assert!(def.key.starts_with(&format!("{}.", def.section)), "{} belongs to {}", def.key, def.section);
            assert!(def.title.ends_with(|c: char| c != '.') && def.description.ends_with(['.', '?']), "{}", def.key);
        }
    }

    #[test]
    fn a_key_reads_its_default_its_value_and_its_default_again() {
        let mut s = Settings::default();
        assert_eq!(s.get(&tabs::SLEEP_AFTER), 1.0);
        assert_eq!(s.get(&tabs::LAYOUT), "horizontal");
        assert_eq!(s.get(&tabs::KEEP), Vec::<String>::new());
        let change = s.set("tabs.sleepAfter", &json!(30)).unwrap();
        assert_eq!(change.values["tabs.sleepAfter"], json!(30.0));
        assert_eq!(change.rows, vec![("tabs.sleepAfter".to_string(), Some(json!(30.0)))]);
        assert_eq!(s.get(&tabs::SLEEP_AFTER), 30.0);
        assert_eq!(s.set("tabs.sleepAfter", &json!(30)).unwrap(), Change::default(), "nothing changed");
        let change = s.set("tabs.sleepAfter", &json!(1)).unwrap();
        assert_eq!(change.rows, vec![("tabs.sleepAfter".to_string(), None)], "a default isn't stored");
        s.set("tabs.keep", &json!(["a.com"])).unwrap();
        let change = s.reset(&["tabs.keep".into(), "tabs.sleep".into()]).unwrap();
        assert_eq!(change.values, Values::from([("tabs.keep".into(), json!([]))]), "only what was different");
        assert!(s.reset(&["no.such".into()]).is_err());
    }

    #[test]
    fn a_wrong_value_is_refused_with_a_sentence_and_changes_nothing() {
        let mut s = Settings::default();
        for (key, value) in [
            ("tabs.sleep", json!("yes")),
            ("tabs.layout", json!("diagonal")),
            ("tabs.sleepAfter", json!(0)),
            ("tabs.sleepAfter", json!("5")),
            ("tabs.keep", json!([1])),
            ("tabs.keep", json!("a.com")),
            ("general.homePage", json!("a\u{0}b")),
            ("search.engine", json!("altavista")),
            ("no.such", json!(1)),
        ] {
            let said = s.set(key, &value).unwrap_err();
            assert!(said.ends_with('.') && said.len() > 10, "{key}: {said}");
        }
        assert!(s.values.is_empty());
    }

    #[test]
    fn a_list_is_cleaned() {
        let mut s = Settings::default();
        s.set("tabs.keep", &json!([" a.com ", "", "b.com", "a.com"])).unwrap();
        assert_eq!(s.get(&tabs::KEEP), ["a.com", "b.com"]);
    }

    #[test]
    fn what_cant_be_used_is_left_out_and_named() {
        let stored = Values::from([
            ("tabs.sleep".into(), json!(false)),
            ("tabs.layout".into(), json!(7)),
            ("from.the.future".into(), json!(1)),
        ]);
        let s = Settings::load(stored);
        assert!(!s.get(&tabs::SLEEP));
        assert_eq!(s.get(&tabs::LAYOUT), "horizontal");
        assert_eq!(s.ignored.len(), 2, "{:?}", s.ignored);
        assert_eq!(s.all().len(), ALL.len());
    }

    #[test]
    fn nothing_speaks_of_a_button_that_isnt_there_yet() {
        if arriving::SETTINGS.contains(&general::HOME_BUTTON.name) {
            defs().iter().for_each(|d| assert!(!d.description.contains("home button"), "{}", d.key));
        }
    }

    #[test]
    fn a_space_can_have_settings_of_its_own() {
        let mut s = Settings::default();
        s.set("tabs.sleep", &json!(false)).unwrap();
        let space = s.over(&Values::from([("tabs.layout".into(), json!("vertical")), ("bad".into(), json!(1))]));
        assert_eq!(space.get(&tabs::LAYOUT), "vertical");
        assert!(!space.get(&tabs::SLEEP));
        assert!(check_all(&Values::from([("bad".into(), json!(1))])).is_err());
    }

    /// A setting nothing reads is a switch that does nothing. Keys whose feature is still being built stand in
    /// `arriving.rs`, and aren't shown until they leave it.
    #[test]
    fn every_setting_is_read_by_something() {
        let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/settings");
        let mut wrong = vec![];
        for (section, _) in SECTIONS {
            let source = std::fs::read_to_string(here.join(format!("{section}.rs"))).unwrap();
            let mut comment = "";
            let mut known = vec![];
            for line in source.lines() {
                if let Some(rest) = line.strip_prefix("pub const ").filter(|l| l.contains("= key(")) {
                    let name = rest.split(':').next().unwrap();
                    let key = line.split('"').nth(1).unwrap();
                    assert!(comment.starts_with("/// Read by "), "say above {name} what reads it");
                    known.push(key);
                    let read = crate::seen::constant(&format!("{section}::{name}")) || crate::seen::text(key);
                    match (read, arriving::SETTINGS.contains(&key)) {
                        (false, false) => wrong.push(format!("Nothing reads {key} ({section}::{name}).")),
                        (true, true) => wrong.push(format!("{key} is read now: take it out of settings/arriving.rs.")),
                        _ => {}
                    }
                }
                comment = line;
            }
            let listed: Vec<_> = ALL.iter().filter(|d| d.section == *section).map(|d| d.key).collect();
            assert_eq!(known, listed, "{section}.rs: one `pub const` line per setting, in the order of `defs`");
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        for key in arriving::SETTINGS {
            assert!(find(key).is_some(), "arriving.rs names {key}, which doesn't exist");
        }
    }
}

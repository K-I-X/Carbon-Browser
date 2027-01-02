//! Search engines: VANTA's own and the person's.
use crate::{
    api::address::Engine,
    settings::{Settings, search},
};
use serde_json::Value;

/// The id of VANTA Search, which the program answers itself.
pub const VANTA: &str = "vanta";

/// id, name, keyword, search address, suggestions address. VANTA's own keywords start with `!`, so an ordinary search
/// such as "w hotels" is never taken for one.
const BUILT_IN: &[[&str; 5]] = &[
    [VANTA, "VANTA Search", "!vanta", "vanta://search/?q=%s", ""],
    [
        "google",
        "Google",
        "!g",
        "https://www.google.com/search?q=%s",
        "https://www.google.com/complete/search?client=firefox&q=%s",
    ],
    ["bing", "Bing", "!b", "https://www.bing.com/search?q=%s", "https://api.bing.com/osjson.aspx?query=%s"],
    ["duckduckgo", "DuckDuckGo", "!d", "https://duckduckgo.com/?q=%s", "https://duckduckgo.com/ac/?q=%s&type=list"],
    ["brave", "Brave Search", "!br", "https://search.brave.com/search?q=%s", "https://search.brave.com/api/suggest?q=%s"],
    ["ecosia", "Ecosia", "!e", "https://www.ecosia.org/search?q=%s", "https://ac.ecosia.org/autocomplete?q=%s&type=list"],
    ["startpage", "Startpage", "!s", "https://www.startpage.com/do/search?q=%s", ""],
    [
        "wikipedia",
        "Wikipedia",
        "!w",
        "https://en.wikipedia.org/w/index.php?search=%s",
        "https://en.wikipedia.org/w/api.php?action=opensearch&search=%s",
    ],
    [
        "youtube",
        "YouTube",
        "!yt",
        "https://www.youtube.com/results?search_query=%s",
        "https://www.google.com/complete/search?client=firefox&ds=yt&q=%s",
    ],
];

pub struct Engines {
    all: Vec<Engine>,
    current: String,
    suggest: bool,
}

impl Engines {
    pub fn from(settings: &Settings) -> Engines {
        let own = BUILT_IN.iter().map(|[id, name, keyword, url, suggest]| Engine {
            id: id.to_string(),
            name: name.to_string(),
            keyword: keyword.to_string(),
            url: url.to_string(),
            suggest: suggest.to_string(),
            built_in: true,
        });
        let all = own.chain(settings.get(&search::ENGINES)).collect();
        Engines { all, current: settings.get(&search::ENGINE), suggest: settings.get(&search::SUGGEST) }
    }

    pub fn all(&self) -> &[Engine] {
        &self.all
    }

    pub fn has(&self, id: &str) -> bool {
        self.all.iter().any(|e| e.id == id)
    }

    /// The one in use. An engine that was removed falls back to the first.
    pub fn current(&self) -> &Engine {
        self.all.iter().find(|e| e.id == self.current).unwrap_or(&self.all[0])
    }

    /// Which engine the text is for, and the words without its keyword.
    pub fn pick<'a>(&self, text: &'a str) -> (&Engine, &'a str) {
        let text = text.trim();
        if let Some((first, rest)) = text.split_once(char::is_whitespace)
            && let Some(engine) = self.all.iter().find(|e| !e.keyword.is_empty() && e.keyword.eq_ignore_ascii_case(first))
        {
            return (engine, rest.trim());
        }
        (self.current(), text)
    }

    /// Who may be asked for suggestions while this is typed, and the words. `None` when the person didn't allow it, or the text
    /// looks like an address, a path, a sum for VANTA itself, or a password-like secret that is nobody's business.
    pub fn may_suggest<'a>(&self, text: &'a str) -> Option<(&Engine, &'a str)> {
        let (engine, words) = self.pick(text);
        let private = words.starts_with('=') || words.contains("://") || words.contains('@') || words.contains('\\') || words.len() > 200;
        (self.suggest && !words.is_empty() && !private).then_some((engine, words))
    }

    /// Where an engine on the web suggests searches, when it does.
    pub fn suggest_url(&self, text: &str) -> Option<String> {
        let (engine, words) = self.may_suggest(text)?;
        (!engine.suggest.is_empty()).then(|| engine.suggest.replace("%s", &encode(words)))
    }
}

/// Percent-encodes everything but letters, digits and `-_.~`, which is right in any part of an address.
pub fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    for byte in text.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// The suggestions in an engine's answer: `["words", ["first", "second"], …]`. Anything else gives none.
pub fn parse_suggestions(body: &str) -> Vec<String> {
    let Ok(Value::Array(parts)) = serde_json::from_str(body) else { return vec![] };
    let list = parts.get(1).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let texts = list.iter().filter_map(Value::as_str).map(str::trim);
    texts.filter(|t| !t.is_empty() && t.len() <= 300 && !t.chars().any(char::is_control)).take(10).map(String::from).collect()
}

/// Checks the setting that holds the person's own engines and returns it cleaned.
pub fn check_engines(value: &Value) -> Result<Value, String> {
    let engines: Vec<Engine> =
        serde_json::from_value(value.clone()).map_err(|_| "That isn't a list of search engines.".to_string())?;
    if engines.len() > 200 {
        return Err("200 search engines is the most.".into());
    }
    let mut ids: Vec<&str> = BUILT_IN.iter().map(|b| b[0]).collect();
    let mut keywords: Vec<String> = BUILT_IN.iter().map(|b| b[2].into()).collect();
    for engine in &engines {
        let name = engine.name.trim();
        let long = |text: &str, most| text.len() > most || text.chars().any(char::is_control);
        if name.is_empty() || long(name, 100) {
            return Err("Give the search engine a short name.".into());
        }
        if long(&engine.id, 100) || !engine.id.is_empty() && ids.contains(&engine.id.as_str()) {
            return Err(format!("“{name}” is in the list twice."));
        }
        let web = |url: &str| {
            let url = url::Url::parse(&url.replace("%s", "x"));
            url.is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.has_host())
        };
        if !engine.url.contains("%s") || long(&engine.url, 2000) || !web(&engine.url) {
            return Err(format!("The address of “{name}” has to be a website's, with %s where the words go."));
        }
        if !engine.suggest.is_empty() && (!engine.suggest.contains("%s") || long(&engine.suggest, 2000) || !web(&engine.suggest))
        {
            return Err(format!("The suggestions address of “{name}” has to be a website's, with %s where the words go."));
        }
        let keyword = engine.keyword.trim().to_lowercase();
        if keyword.contains(char::is_whitespace) || long(&keyword, 40) {
            return Err(format!("The keyword of “{name}” has to be one short word."));
        }
        if !keyword.is_empty() && keywords.contains(&keyword) {
            return Err(format!("Another search engine already has the keyword “{keyword}”."));
        }
        ids.push(&engine.id);
        keywords.push(keyword);
    }
    let clean = |e: &Engine| Engine {
        id: if e.id.is_empty() { crate::new_id() } else { e.id.clone() },
        name: e.name.trim().into(),
        keyword: e.keyword.trim().to_lowercase(),
        built_in: false,
        ..e.clone()
    };
    serde_json::to_value(engines.iter().map(clean).collect::<Vec<_>>()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn with(engines: Value) -> Settings {
        let mut s = Settings::default();
        s.set("search.engines", &engines).unwrap();
        s
    }

    #[test]
    fn a_keyword_picks_its_engine_and_ordinary_words_never_do() {
        let s = with(json!([{"id": "gh", "name": "GitHub", "keyword": "GH", "url": "https://github.com/search?q=%s"}]));
        let e = Engines::from(&s);
        let pick = |t| (e.pick(t).0.id.as_str(), e.pick(t).1);
        assert_eq!(pick("otters"), ("vanta", "otters"));
        assert_eq!(pick("!w  otters in winter"), ("wikipedia", "otters in winter"));
        assert_eq!(pick("gh rust"), ("gh", "rust"));
        assert_eq!(pick("w hotels"), ("vanta", "w hotels"));
        assert_eq!(pick("!w"), ("vanta", "!w"), "a keyword alone is just a word");
    }

    #[test]
    fn the_persons_engine_can_be_the_default_and_removing_it_falls_back() {
        let mut s = with(json!([{"id": "gh", "name": "GitHub", "url": "https://github.com/search?q=%s"}]));
        s.set("search.engine", &json!("gh")).unwrap();
        assert_eq!(Engines::from(&s).current().name, "GitHub");
        s.reset(&["search.engines".into()]).unwrap();
        assert_eq!(Engines::from(&s).current().name, "VANTA Search");
    }

    #[test]
    fn typing_is_sent_only_when_allowed_and_never_addresses() {
        let mut s = Settings::default();
        s.set("search.engine", &json!("google")).unwrap();
        assert_eq!(Engines::from(&s).suggest_url("rust"), None, "off until the person turns it on");
        s.set("search.suggest", &json!(true)).unwrap();
        let e = Engines::from(&s);
        let url = e.suggest_url("rust & co").unwrap();
        assert!(url.ends_with("q=rust%20%26%20co"), "{url}");
        for text in ["=1900/12", "", "https://bank.example/?token=1", "me@example.com", "C:\\me\\taxes", "!s secret"] {
            assert_eq!(e.suggest_url(text), None, "{text}");
        }
    }

    #[test]
    fn a_bad_engine_is_refused() {
        let good = json!({"id": "a", "name": "A", "keyword": "a", "url": "https://a.com/?q=%s"});
        let bad = |key: &str, value: &str| {
            let mut engine = good.clone();
            engine[key] = value.into();
            check_engines(&json!([engine])).unwrap_err()
        };
        assert!(check_engines(&json!([good])).is_ok());
        let new = check_engines(&json!([{"name": "A", "url": "https://a.com/?q=%s", "builtIn": true}])).unwrap();
        assert!(new[0]["id"] != "" && new[0]["builtIn"] == false);
        bad("name", " ");
        bad("id", "google");
        bad("url", "https://a.com/");
        bad("url", "javascript:alert(%s)");
        bad("url", "file:///c:/%s");
        bad("suggest", "ftp://a/%s");
        bad("keyword", "two words");
        bad("keyword", "!G");
        assert!(check_engines(&json!([good, good])).is_err(), "the same id twice");
    }

    #[test]
    fn suggestions_are_read_as_untrusted_text() {
        assert_eq!(parse_suggestions(r#"["ru",["rust","ruby ",""],[],{"x":1}]"#), ["rust", "ruby"]);
        for body in ["", "<html>", "{}", "[1]", r#"["a","b"]"#, r#"["a",[1,null]]"#] {
            assert!(parse_suggestions(body).is_empty(), "{body}");
        }
    }

    #[test]
    fn vantas_own_engines_are_sound() {
        let e = Engines::from(&Settings::default());
        for engine in e.all() {
            assert!(engine.url.starts_with("https://") != (engine.id == VANTA) && engine.url.contains("%s"));
            assert!(engine.suggest.is_empty() || engine.suggest.starts_with("https://") && engine.suggest.contains("%s"));
        }
    }
}

//! What the Browser Tools do that isn't tied to an operating system: the two scripts that look into a page, what may be
//! believed of their answers, and names for the files that are made of a page.
//!
//! The scripts are evaluated with the tools protocol (`Runtime.evaluate`, `returnByValue`), not with `ExecuteScript`, which
//! would count as a click of the person in that page.
use crate::api::tools::{Article, Media, MediaAct};
use serde_json::Value;

pub const ARTICLE: &str = include_str!("tools/article.js");
pub const MEDIA: &str = include_str!("tools/media.js");

/// To be evaluated in the page's main frame.
pub fn article_script() -> String {
    format!("({ARTICLE})(document)")
}
/// Looks, and does what is wished first. Only picture in picture needs the protocol's `userGesture`.
// shortcut: only the page's main frame, so a player another site put there isn't found; each frame has to be asked for it
pub fn media_script(wish: Option<MediaAct>) -> String {
    format!("({MEDIA})({})", serde_json::json!(wish))
}

/// The page's answer, cut to what a person could read, without signs that turn lines round or can't be seen.
pub fn article(answer: Value, url: &str) -> Option<Article> {
    const BLOCKS: usize = 2000;
    let mut a: Article = serde_json::from_value(answer).ok()?;
    a.url = url.into();
    a.title = line(&a.title, 300);
    a.by = a.by.map(|by| line(&by, 200)).filter(|by| !by.is_empty());
    a.language = a.language.filter(|l| (2..=35).contains(&l.len()) && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    a.blocks.truncate(BLOCKS);
    for block in &mut a.blocks {
        block.text = plain(&block.text, 20_000);
    }
    a.blocks.retain(|b| !b.text.trim().is_empty());
    (!a.blocks.is_empty()).then_some(a)
}

pub fn media(answer: Value, tab: &str) -> Option<Media> {
    let mut m: Media = serde_json::from_value(answer).ok()?;
    let second = |n: f64| n.is_finite() && (0.0..=1e9).contains(&n);
    m.tab = tab.into();
    m.title = line(&m.title, 300);
    m.by = m.by.map(|by| line(&by, 200)).filter(|by| !by.is_empty());
    m.at = if second(m.at) { m.at } else { 0.0 };
    m.length = m.length.filter(|n| second(*n));
    Some(m)
}

/// A name for a file made of a page, from its title: what Windows allows in one, and not too long.
pub fn file_name(title: &str, ending: &str) -> String {
    let forbidden = |c: char| matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*');
    let name: String = line(title, 100).chars().map(|c| if forbidden(c) { ' ' } else { c }).collect();
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = name.trim_matches(['.', ' ']);
    // `CON.pdf` is the console, whatever comes after the point.
    let first = name.split('.').next().unwrap_or_default().trim().to_ascii_uppercase();
    let device = ["CON", "PRN", "AUX", "NUL"].contains(&first.as_str())
        || first.len() == 4 && (first.starts_with("COM") || first.starts_with("LPT")) && first.ends_with(|c: char| c.is_ascii_digit());
    match (name.is_empty(), device) {
        (true, _) => format!("Page.{ending}"),
        (_, true) => format!("Page {name}.{ending}"),
        _ => format!("{name}.{ending}"),
    }
}

fn line(text: &str, most: usize) -> String {
    plain(&text.split_whitespace().collect::<Vec<_>>().join(" "), most)
}
fn plain(text: &str, most: usize) -> String {
    let hidden = |c: char| {
        c.is_control() && !matches!(c, '\n' | '\t') || matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    text.chars().filter(|c| !hidden(*c)).take(most).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::tools::BlockKind;
    use serde_json::json;

    #[test]
    fn a_page_cant_send_more_than_an_article() {
        let long = "x".repeat(50_000);
        let blocks: Vec<_> = (0..5000).map(|_| json!({ "kind": "text", "text": long })).collect();
        let a = article(json!({ "title": "A\u{202e}b\nc", "by": " ", "language": "en\" onload=", "blocks": blocks }), "https://a.example/").unwrap();
        assert_eq!((a.title.as_str(), a.by, a.language), ("Ab c", None, None));
        assert_eq!((a.blocks.len(), a.blocks[0].text.len()), (2000, 20_000));
        assert_eq!(a.url, "https://a.example/", "the address is the tab's, not what the page says");
        let code = json!({ "language": "ar-KW", "rightToLeft": true, "blocks": [{ "kind": "code", "text": "a\n\tb" }, { "kind": "text", "text": "\u{0}" }] });
        let a = article(code, "").unwrap();
        assert_eq!((a.blocks.len(), a.blocks[0].kind, a.blocks[0].text.as_str()), (1, BlockKind::Code, "a\n\tb"));
        assert_eq!(a.language.as_deref(), Some("ar-KW"));
        for nothing in [json!(null), json!("text"), json!({ "blocks": [] }), json!({ "blocks": "many" })] {
            assert_eq!(article(nothing.clone(), ""), None, "{nothing}");
        }
    }

    #[test]
    fn a_player_is_believed_only_as_far_as_it_makes_sense() {
        let m = media(json!({ "title": "Song", "at": -4, "length": 1e99, "playing": true, "tab": "other" }), "t1").unwrap();
        assert_eq!((m.tab.as_str(), m.at, m.length, m.playing), ("t1", 0.0, None, true));
        assert_eq!(media(json!(null), "t1"), None);
        assert!(media_script(Some(MediaAct::Go(12.5))).ends_with(r#"({"go":12.5})"#));
        assert!(media_script(Some(MediaAct::PictureInPicture(true))).ends_with(r#"({"pictureInPicture":true})"#));
        assert!(media_script(None).ends_with("(null)"));
    }

    #[test]
    fn files_have_names_windows_takes() {
        for (title, name) in [
            ("Ten days: \"an\" empty/patch?", "Ten days an empty patch.pdf"),
            ("الكويت - ويكيبيديا", "الكويت - ويكيبيديا.pdf"),
            (r"..\..\evil", "evil.pdf"),
            ("con", "Page con.pdf"),
            ("LPT1.x", "Page LPT1.x.pdf"),
            (" ... ", "Page.pdf"),
            ("tail. ", "tail.pdf"),
        ] {
            assert_eq!(file_name(title, "pdf"), name);
        }
        assert!(file_name(&"ب".repeat(400), "png").chars().count() <= 104);
    }

    #[test]
    fn the_calculators_examples_have_answers() {
        let ui = include_str!("../../../ui/src/tools/Calculator.tsx");
        let line = ui.lines().find(|l| l.starts_with("const EXAMPLES")).unwrap();
        let examples: Vec<&str> = line.split('"').skip(1).step_by(2).collect();
        assert!(examples.len() > 3);
        for sum in examples {
            assert!(crate::calc::answer(&format!("={sum}")).is_some(), "{sum}");
        }
    }
}

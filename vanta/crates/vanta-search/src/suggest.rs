//! What the search box offers while someone types: titles, names and questions of the index that begin like it, then titles
//! that have the words somewhere. Nothing that other people typed, because nobody collects that.
use crate::{
    index::{Reader, Trouble, bare_title},
    spell, understand, words,
};
use std::collections::HashSet;
use vanta_core::api::search::{Search, SearchKind};

const MOST: usize = 8;
/// A suggestion is read at a glance.
const LONGEST: usize = 60;

pub fn suggest(reader: &Reader, typed: &str) -> Result<Vec<String>, Trouble> {
    let key = words::key(typed);
    // With an operator or a `!` the person knows what they want.
    if key.is_empty() || typed.chars().count() > 80 || typed.contains([':', '"', '!']) {
        return Ok(vec![]);
    }
    let mut out: Vec<String> = vec![];
    let mut seen: HashSet<String> = [key.clone()].into();
    let mut add = |out: &mut Vec<String>, text: &str| {
        if out.len() < MOST && text.chars().count() <= LONGEST && seen.insert(words::key(text)) {
            out.push(text.to_string());
        }
    };
    reader.hints(&key, 2 * MOST)?.iter().for_each(|h| add(&mut out, &h.0));
    if out.len() == MOST {
        return Ok(out);
    }
    within(reader, typed)?.iter().for_each(|t| add(&mut out, t));
    if out.is_empty() && key.chars().count() >= 5 {
        let query = understand::read(&Search { text: typed.trim().into(), ..Default::default() });
        if let Some(better) = spell::correct(reader, &query) {
            add(&mut out, &better.text);
            reader.hints(&words::key(&better.text), MOST)?.iter().for_each(|h| add(&mut out, &h.0));
        }
    }
    Ok(out)
}

/// Titles that have all the words, the last of them perhaps not finished.
fn within(reader: &Reader, typed: &str) -> Result<Vec<String>, Trouble> {
    let split = words::split(typed);
    let Some((last, before)) = split.split_last() else { return Ok(vec![]) };
    let before: Vec<String> = before.iter().filter(|w| !words::is_small(&w.exact)).map(|w| format!("\"{}\"", w.stem.replace('"', ""))).collect();
    let open = !typed.ends_with(char::is_whitespace);
    // Two letters begin too many words to say anything.
    if open && last.exact.chars().count() < 3 || before.len() > 8 {
        return Ok(vec![]);
    }
    let last = if open { format!("\"{}\"*", last.exact.replace('"', "")) } else { format!("\"{}\"", last.stem.replace('"', "")) };
    let question = format!("{{title}} : ({last}{}) NOT \"=adult\" NOT \"=kimage\"", before.iter().map(|w| format!(" AND {w}")).collect::<String>());
    let ids = reader.first(&question, 20)?;
    let mut out = vec![];
    for id in ids {
        if let Some(entry) = reader.entry(id)?.filter(|e| e.kind != SearchKind::Images) {
            out.push(bare_title(&entry.title, &entry.site, &entry.host).to_string());
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::{Document, Writer, tests::folder};

    #[test]
    fn titles_names_and_questions_are_offered() {
        let path = folder("suggest").join("i.db");
        let mut writer = Writer::open(&path).unwrap();
        let mut add = |url: &str, title: &str, names: &[&str], text: &str, standing: f64, adult: Option<bool>| {
            let names = names.iter().map(|n| n.to_string()).collect();
            let document = Document { url: url.into(), title: title.into(), names, text: text.into(), standing, adult, ..Default::default() };
            writer.add(&document).unwrap();
        };
        add("https://a.example/", "Kuwait", &["الكويت"], "# Where is Kuwait?\nIt lies at the Gulf.", 0.9, None);
        add("https://a.example/t", "Kuwait Towers", &["أبراج الكويت"], "Three towers", 0.7, None);
        add("https://a.example/h", "History of Kuwait", &[], "Long ago", 0.6, None);
        add("https://a.example/x", "Kuwait for adults", &[], "No", 0.9, Some(true));
        writer.finish(0.0).unwrap();
        let reader = Reader::open(&path).unwrap();
        let said = |typed: &str| suggest(&reader, typed).unwrap();
        assert_eq!(said("ku"), ["Kuwait", "Kuwait Towers"]);
        assert_eq!(said("Kuwait"), ["Kuwait Towers", "History of Kuwait"]);
        assert_eq!(said("kuwait tow"), ["Kuwait Towers"]);
        assert_eq!(said("towers kuw"), ["Kuwait Towers"]);
        assert_eq!(said("where is"), ["Where is Kuwait?"]);
        assert_eq!(said("ابراج"), ["أبراج الكويت"]);
        assert_eq!(said("الكو"), ["الكويت"]);
        for none in ["", " ", "site:a.example kuwait", "!w kuwait", "zzz"] {
            assert!(said(none).is_empty(), "{none}");
        }
        for a in ["\"", "*", "ا", "a", "(", ")", "NOT", "'", "😀", "-", "^", "\u{0}", " "] {
            for b in ["\"", "*", "الك", "kuw", "(", " ", "AND", "{"] {
                said(&format!("{a}{b}"));
                said(&format!("{b}{a}{b}{a}"));
            }
        }
    }
}

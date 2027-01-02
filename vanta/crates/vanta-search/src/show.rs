//! What a result looks like: its title and the part of its text that answers, with the words that were asked for marked.
use crate::{
    look::{Hit, Sought},
    rank::Item,
    words::{self, Word},
};
use std::ops::Range;
use vanta_core::{
    address::show,
    api::search::{Found, Words},
};

/// Letters in a snippet: two to three lines.
const LONG: usize = 230;
/// Words of a text that are looked through for its best part.
const LOOKED: usize = 4000;

pub fn found(item: &Item, sought: &Sought) -> Found {
    let entry = &item.entry;
    Found {
        url: entry.url.clone(),
        shown: show(&entry.url),
        title: marked(&entry.title, sought),
        snippet: snippet(item, sought),
        date: entry.date,
        language: entry.language.clone(),
        sources: item.sources.iter().map(|s| s.0.clone()).collect(),
        visited: false,
        moved: item.moved(),
        picture: entry.picture.clone(),
        length: entry.length,
        place: entry.place.clone(),
        offer: item.offer.clone(),
    }
}

pub fn marked(text: &str, sought: &Sought) -> Vec<Words> {
    let words = words::split(text);
    mark(text, 0..text.len(), &words, &sought.hits(&words), sought)
}

/// Cuts `range` of a text into pieces that were asked for and others.
fn mark(text: &str, range: Range<usize>, words: &[Word], hits: &[Hit], sought: &Sought) -> Vec<Words> {
    let mut spots: Vec<Range<usize>> = vec![];
    let real = |h: &&Hit| sought.clauses.get(h.clause).is_some_and(|c| !c.weak);
    let mut places: Vec<(usize, usize)> = hits.iter().filter(real).map(|h| (h.at, h.at + h.long)).collect();
    places.sort_unstable();
    for (from, to) in places {
        let spot = words[from].at.start..words[to - 1].at.end;
        if spot.start < range.start || spot.end > range.end {
            continue;
        }
        match spots.last_mut() {
            // Words next to each other are one mark.
            Some(last) if last.end >= spot.start || text[last.end..spot.start].trim().is_empty() => last.end = last.end.max(spot.end),
            _ => spots.push(spot),
        }
    }
    let mut out: Vec<Words> = vec![];
    let mut add = |range: Range<usize>, hit: bool| {
        if !range.is_empty() {
            out.push(Words { text: text[range].replace(['\n', '\t'], " "), hit });
        }
    };
    let mut at = range.start;
    for spot in spots {
        add(at..spot.start, false);
        at = spot.end;
        add(spot, true);
    }
    add(at..range.end, false);
    out
}

/// What ends with a full stop in the middle of a sentence, besides single letters like in `U.S.`
const SHORT: &[&str] = &["Dr", "Mr", "Mrs", "Ms", "Prof", "St", "Mt", "No", "vs", "Jr", "Sr", "Gen", "Col", "Lt", "Sgt", "Rev", "Hon", "approx"];

/// Sentences and headings of a text, as they are cut for reading.
pub fn sentences(text: &str) -> Vec<Range<usize>> {
    let mut out = vec![];
    let mut line = 0;
    for part in text.split_inclusive('\n') {
        let (from, whole) = (line, part.trim_end());
        line += part.len();
        let skip = if whole.starts_with("# ") { 2 } else { part.len() - part.trim_start().len() };
        let end = from + whole.len();
        let mut start = from + skip;
        let first = start;
        let mut letters = text[start.min(end)..end].char_indices().map(|(n, c)| (n + first, c)).peekable();
        while let Some((at, c)) = letters.next() {
            if !matches!(c, '.' | '!' | '?' | '؟' | '۔' | '。') {
                continue;
            }
            let after = at + c.len_utf8();
            let mut next = text[after..end].chars();
            // `e.g. this` and `3.5` go on; `U.S. Army` and `Dr. No` do too.
            let space = next.next().is_some_and(char::is_whitespace);
            let begins = next.next().is_some_and(|c| !c.is_lowercase() && c.is_alphanumeric() || matches!(c, '"' | '“' | '(' | '«'));
            let before = text[start..at].rsplit(|c: char| !c.is_alphabetic()).next().unwrap_or_default();
            if c == '。' || space && begins && (c != '.' || before.chars().count() != 1 && !SHORT.contains(&before)) {
                out.push(start..after);
                start = after + text[after..end].len() - text[after..end].trim_start().len();
                while letters.peek().is_some_and(|(n, _)| *n < start) {
                    letters.next();
                }
            }
        }
        if start < end {
            out.push(start..end);
        }
    }
    out
}

fn snippet(item: &Item, sought: &Sought) -> Vec<Words> {
    let (text, body) = (item.text.as_str(), &item.body[..item.body.len().min(LOOKED)]);
    let hits = sought.hits(body);
    let sentences = sentences(text);
    let hit_in = |range: &Range<usize>| -> f64 {
        let mut best = vec![0.0f64; sought.clauses.len()];
        for hit in &hits {
            if let Some(b) = best.get_mut(hit.clause)
                && range.contains(&body[hit.at].at.start)
            {
                *b = b.max(hit.fit * sought.clauses[hit.clause].weight);
            }
        }
        best.iter().sum()
    };
    // From each sentence on, as many as fit.
    let mut best: Option<(f64, Range<usize>)> = None;
    let last = body.last().map_or(0, |w| w.at.end);
    for (n, first) in sentences.iter().enumerate().take_while(|(_, s)| s.start <= last) {
        let mut range = first.clone();
        for next in &sentences[n + 1..] {
            if letters(&text[range.start..next.end]) > LONG {
                break;
            }
            range.end = next.end;
        }
        // The sentence that begins it should have a word itself. Of equals the earlier one, which mostly says what it is about.
        let worth = hit_in(&range) + 0.3 * hit_in(first) - 0.0005 * n as f64;
        if best.as_ref().is_none_or(|b| worth > b.0 + 1e-9) {
            best = Some((worth, range));
        }
    }
    let Some((worth, mut range)) = best else { return marked(&item.entry.short, sought) };
    if worth <= 0.0 && !item.entry.short.is_empty() {
        return marked(&item.entry.short, sought);
    }
    let (mut before, mut after) = ("", "");
    if letters(&text[range.clone()]) > LONG {
        // A long sentence begins a little before its first word.
        let sentence = range.clone();
        let inside = |w: &&Word| sentence.contains(&w.at.start);
        let first = hits.iter().map(|h| h.at).filter(|at| inside(&&body[*at])).min();
        if let Some(first) = first
            && letters(&text[range.start..body[first].at.start]) > LONG / 2
        {
            range.start = body[first.saturating_sub(8)].at.start.max(range.start);
            before = "… ";
        }
        let end = body.iter().filter(|w| sentence.contains(&w.at.start) && w.at.start >= range.start).map(|w| w.at.end).take_while(|end| letters(&text[range.start..*end]) <= LONG).last();
        if let Some(end) = end.filter(|e| *e < range.end) {
            range.end = end;
            after = " …";
        }
    }
    let mut out = mark(text, range, body, &hits, sought);
    let plain = |text: &str| Words { text: text.into(), hit: false };
    if !before.is_empty() {
        out.insert(0, plain(before));
    }
    if !after.is_empty() {
        out.push(plain(after));
    }
    out
}

fn letters(text: &str) -> usize {
    text.chars().count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{index::Entry, understand};
    use vanta_core::api::search::Search;

    fn sought(text: &str) -> Sought {
        Sought::new(&understand::read(&Search { text: text.into(), ..Default::default() }), None)
    }

    fn drawn(words: &[Words]) -> String {
        words.iter().map(|w| if w.hit { format!("[{}]", w.text) } else { w.text.clone() }).collect()
    }

    fn shown(text: &str, asked: &str) -> String {
        let item = Item::new(Entry { url: "https://a.org".into(), title: "T".into(), ..Default::default() }, text.into(), "x".into(), None);
        drawn(&snippet(&item, &sought(asked)))
    }

    #[test]
    fn marks_stay_on_the_words_as_they_were_written() {
        assert_eq!(drawn(&marked("How to INSTALL Rust-lang, the Café way", &sought("installing rust cafe"))), "How to [INSTALL Rust]-lang, the [Café] way");
        assert_eq!(drawn(&marked("أفضل المطاعم في الكُوَيْتِ", &sought("مطعم الكويت"))), "أفضل [المطاعم] في [الكُوَيْتِ]");
        assert_eq!(drawn(&marked("nothing", &sought("x"))), "nothing");
    }

    #[test]
    fn sentences_end_where_a_reader_ends_them() {
        let cut = |t: &str| sentences(t).into_iter().map(|r| t[r].to_string()).collect::<Vec<_>>();
        assert_eq!(cut("# Head\nOne is 3.5 km. Two! Is it? Yes.\n\nDr. No met the U.S. Army. End"), ["Head", "One is 3.5 km.", "Two!", "Is it?", "Yes.", "Dr. No met the U.S. Army.", "End"]);
        assert_eq!(cut("تقع الكويت في آسيا. عاصمتها مدينة الكويت؟ نعم"), ["تقع الكويت في آسيا.", "عاصمتها مدينة الكويت؟", "نعم"]);
        assert!(cut("").is_empty() && cut("\n \n").is_empty());
    }

    #[test]
    fn the_snippet_is_the_part_that_has_the_words() {
        let text = "A page about birds of all kinds and where they live in the world today. ".repeat(6) + "\n# Otters\nSea otters eat urchins. They hold hands.\nMore birds here.";
        assert!(shown(&text, "otters urchins").starts_with("Sea [otters] eat [urchins]."), "{}", shown(&text, "otters urchins"));
        assert!(shown(&text, "zebra").starts_with("A page about birds"));
        let long = "word ".repeat(200) + "needle " + &"more ".repeat(200);
        let cut = shown(&long, "needle");
        assert!(cut.starts_with("… ") && cut.ends_with(" …") && cut.contains("[needle]") && cut.chars().count() < LONG + 20, "{cut}");
        assert_eq!(shown("", "x"), "");
    }

    #[test]
    fn no_text_can_break_it() {
        let parts = [".", "? ", "# ", "\n", "a", "الكويت", "😀", "é", "\u{64b}", " ", "3.5", "。", "x\n"];
        for a in parts {
            for b in parts {
                for c in parts {
                    let text = format!("{a}{b}{c}{b}{a}");
                    shown(&text, "a الكويت é");
                    shown(&text.repeat(60), "a الكويت é");
                }
            }
        }
    }
}

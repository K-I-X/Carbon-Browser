//! Finds entries from a few letters: whole words, starts of words, initials (`np` finds "New private window"), letters
//! in order, and one or two typing mistakes. Accents and capitals don't matter.
use crate::text::fold_char;

/// A text got ready to be searched. Making one costs more than searching it, so keep them while the entries stay.
#[derive(Debug, Clone)]
struct Field {
    /// The folded letters.
    text: Vec<char>,
    /// For each folded letter, where its own letter is in the original text, in UTF-16 units as JavaScript counts.
    at: Vec<u32>,
    /// This letter begins a word, or a hump in `camelCase`.
    start: Vec<bool>,
    /// Which letters are in it at all, to skip hopeless entries without looking further.
    has: u64,
}

fn bit(c: char) -> u64 {
    match c {
        'a'..='z' => 1 << (c as u32 - 'a' as u32),
        '0'..='9' => 1 << (26 + c as u32 - '0' as u32),
        _ => 1 << (36 + (c as u32 % 28)),
    }
}

impl Field {
    fn new(original: &str) -> Field {
        let mut field = Field { text: vec![], at: vec![], start: vec![], has: 0 };
        let (mut position, mut before) = (0, ' ');
        for c in original.chars() {
            let starts = c.is_alphanumeric()
                && (!before.is_alphanumeric()
                    || c.is_uppercase() && !before.is_uppercase()
                    || c.is_numeric() != before.is_numeric());
            let mut first = true;
            fold_char(c, &mut |folded| {
                field.text.push(folded);
                field.at.push(position);
                field.start.push(starts && first);
                field.has |= bit(folded);
                first = false;
            });
            position += c.len_utf16() as u32;
            before = c;
        }
        field
    }
}

/// One thing to find: its main text first, then others that count for less (an address, more words).
#[derive(Debug, Clone)]
pub struct Entry {
    fields: Vec<Field>,
}

impl Entry {
    pub fn new(texts: &[&str]) -> Entry {
        Entry { fields: texts.iter().map(|t| Field::new(t)).collect() }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    /// Which entry.
    pub at: usize,
    /// Higher is better. 1000 and up means every word was found as it was typed.
    pub score: u32,
    /// The parts of the first text that matched, as start and end in UTF-16 units.
    pub marks: Vec<(u32, u32)>,
}

pub struct Query {
    words: Vec<(Vec<char>, u64)>,
    /// Only whole pieces, no initials and no mistakes.
    strict: bool,
}

impl Query {
    pub fn new(text: &str) -> Query {
        Query::with(text, false)
    }

    /// Finds only what contains the words as they were typed. For places where a far-fetched match gets in the way.
    pub fn strict(text: &str) -> Query {
        Query::with(text, true)
    }

    fn with(text: &str, strict: bool) -> Query {
        let word = |word: &str| {
            let letters = Field::new(word);
            (letters.text, letters.has)
        };
        Query { words: text.split_whitespace().take(12).map(word).filter(|(w, _)| !w.is_empty()).collect(), strict }
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// How well an entry matches, or `None` when one of the words isn't in it. An empty query matches everything.
    pub fn score(&self, entry: &Entry) -> Option<u32> {
        let mut total = 0;
        for (word, letters) in &self.words {
            let fields = entry.fields.iter().enumerate();
            let best = fields.filter_map(|(n, f)| Some(self.find(word, *letters, f)?.0 * if n == 0 { 10 } else { 7 } / 10)).max()?;
            total += best;
        }
        Some(total / self.words.len().max(1) as u32)
    }

    /// The best match of one word in one text: its score and the letters it covers.
    fn find(&self, word: &[char], letters: u64, field: &Field) -> Option<(u32, Vec<usize>)> {
        let missing = (letters & !field.has).count_ones() as usize;
        // Mistakes that are forgiven: none in short words, where nearly everything is one mistake away.
        let mistakes = if self.strict { 0 } else { word.len() / 4 }.min(2);
        if missing > mistakes {
            return None;
        }
        if missing == 0 {
            if let Some((score, at)) = piece(word, field) {
                return Some((score, (at..at + word.len()).collect()));
            }
            if !self.strict
                && let Some(found) = in_order(word, field)
            {
                return Some(found);
            }
        }
        (mistakes > 0).then(|| mistyped(word, mistakes, field)).flatten()
    }

    fn marks(&self, entry: &Entry) -> Vec<(u32, u32)> {
        let Some(field) = entry.fields.first() else { return vec![] };
        let mut covered = vec![false; field.text.len()];
        for (word, letters) in &self.words {
            for at in self.find(word, *letters, field).map(|(_, at)| at).unwrap_or_default() {
                covered[at] = true;
            }
        }
        let mut marks: Vec<(u32, u32)> = vec![];
        for (n, _) in covered.iter().enumerate().filter(|(_, c)| **c) {
            let (from, to) = (field.at[n], field.at[n..].iter().find(|at| **at > field.at[n]).copied());
            // The last letter of the text has nothing after it: one unit, or two for the rare letter that needs them.
            let to = to.unwrap_or(from + field.text[n].len_utf16() as u32);
            match marks.last_mut() {
                Some(last) if last.1 >= from => last.1 = last.1.max(to),
                _ => marks.push((from, to)),
            }
        }
        marks
    }
}

/// The word as one piece. The start of the text beats the start of a word, which beats the middle of one.
fn piece(word: &[char], field: &Field) -> Option<(u32, usize)> {
    let mut best: Option<(u32, usize)> = None;
    let last = field.text.len().checked_sub(word.len())?;
    for at in 0..=last {
        if field.text[at] != word[0] || field.text[at..at + word.len()] != *word {
            continue;
        }
        let end = at + word.len();
        let whole = end == field.text.len() || field.start[end] || !field.text[end].is_alphanumeric();
        let begins = field.start[at] || !word[0].is_alphanumeric();
        let score = match (at, begins, whole) {
            (0, _, true) => 2000,
            (0, _, false) => 1800,
            (_, true, true) => 1700,
            (_, true, false) => 1500,
            (_, false, _) => 1000,
        };
        // Among equals the earlier one, in the shorter text.
        let score = score - (at.min(50) as u32) - (field.text.len().min(100) as u32 / 2);
        if best.is_none_or(|(s, _)| score > s) {
            best = Some((score, at));
        }
        if begins && best.is_some_and(|(s, _)| s >= 1600) {
            break;
        }
    }
    best
}

/// The letters in order with gaps, each gap jumping to the start of a word: `gml` in "Google Mail", `ntp` in `newTabPage`.
fn in_order(word: &[char], field: &Field) -> Option<(u32, Vec<usize>)> {
    if word.len() < 2 {
        return None;
    }
    'from: for first in (0..field.text.len()).filter(|&n| field.start[n] && field.text[n] == word[0]) {
        let mut at = vec![first];
        let mut jumps = 0;
        for &c in &word[1..] {
            let next = at[at.len() - 1] + 1;
            if field.text.get(next) == Some(&c) {
                at.push(next);
                continue;
            }
            match (next..field.text.len()).find(|&n| field.start[n] && field.text[n] == c) {
                Some(n) => at.push(n),
                None => continue 'from,
            }
            jumps += 1;
        }
        return Some((900 - (jumps * 20).min(300) - (first.min(50) as u32), at));
    }
    None
}

/// A word of the text that is at most `most` mistakes away: a letter too many, missing, wrong, or two swapped. The text's
/// word may go on after what was typed.
fn mistyped(word: &[char], most: usize, field: &Field) -> Option<(u32, Vec<usize>)> {
    let mut best: Option<(u32, Vec<usize>)> = None;
    for from in (0..field.text.len()).filter(|&n| field.start[n]) {
        let rest = &field.text[from..field.text.len().min(from + word.len() + most)];
        // Nearly nobody gets both of the first two letters wrong, and this skips most words.
        if rest.len() + most < word.len() || rest.first() != word.first() && rest.get(1) != word.get(1) && rest.first() != word.get(1)
        {
            continue;
        }
        let (wrong, length) = distance(word, rest, most);
        if wrong <= most && length > 0 {
            let score = 800 - 200 * wrong as u32 - from.min(50) as u32;
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, (from..from + length).collect()));
            }
        }
    }
    best
}

/// The fewest mistakes between `word` and any beginning of `text`, and how long that beginning is. Anything above `most`
/// is only known to be above it.
fn distance(word: &[char], text: &[char], most: usize) -> (usize, usize) {
    const LONGEST: usize = 40;
    const FAR: u8 = 99;
    let (rows, columns) = (word.len(), text.len().min(LONGEST));
    if rows > LONGEST {
        return (usize::MAX, 0);
    }
    let mut two = [FAR; LONGEST + 1];
    let mut one: [u8; LONGEST + 1] = std::array::from_fn(|n| n as u8);
    for r in 1..=rows {
        let mut row = [FAR; LONGEST + 1];
        row[0] = r as u8;
        let mut least = row[0];
        // Further from the diagonal there are more letters missing or too many than are forgiven.
        for c in r.saturating_sub(most).max(1)..=(r + most).min(columns) {
            let same = word[r - 1] == text[c - 1];
            let mut cell = (one[c - 1] + u8::from(!same)).min(one[c] + 1).min(row[c - 1] + 1);
            if r > 1 && c > 1 && word[r - 1] == text[c - 2] && word[r - 2] == text[c - 1] {
                cell = cell.min(two[c - 2] + 1);
            }
            row[c] = cell;
            least = least.min(cell);
        }
        if usize::from(least) > most {
            return (usize::MAX, 0);
        }
        (two, one) = (one, row);
    }
    // Among equals the longest beginning, so "recieve" covers all of "receive".
    let ends = (0..=columns).map(|c| (usize::from(one[c]), c));
    ends.min_by_key(|&(wrong, c)| (wrong, std::cmp::Reverse(c))).unwrap_or((usize::MAX, 0))
}

/// The best `limit` entries, best first; equals stay in their own order. An empty query gives the first ones.
pub fn find(entries: &[Entry], query: &Query, limit: usize) -> Vec<Hit> {
    let mut found: Vec<(u32, usize)> =
        entries.iter().enumerate().filter_map(|(at, entry)| Some((query.score(entry)?, at))).collect();
    found.sort_by_key(|&(score, at)| (std::cmp::Reverse(score), at));
    found.truncate(limit);
    found.into_iter().map(|(score, at)| Hit { at, score, marks: query.marks(&entries[at]) }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order<'a>(texts: &[&'a str], query: &str) -> Vec<&'a str> {
        let entries: Vec<Entry> = texts.iter().map(|t| Entry::new(&[t])).collect();
        find(&entries, &Query::new(query), 100).into_iter().map(|h| texts[h.at]).collect()
    }

    #[test]
    fn better_matches_come_first() {
        assert_eq!(
            order(&["Overtab", "Keyboard tabs", "Tablature", "Tab", "The animal box", "Bat"], "tab"),
            ["Tab", "Tablature", "Keyboard tabs", "Overtab", "The animal box"]
        );
        assert_eq!(order(&["New tab", "New private window", "Open window"], "npw"), ["New private window"]);
        assert_eq!(order(&["gubernatorial", "GitHub", "getUserById"], "gubi"), ["getUserById", "gubernatorial"]);
    }

    #[test]
    fn every_word_has_to_be_there_in_any_order() {
        let texts = ["Rust book: ownership", "The Rust language", "A book about owls"];
        assert_eq!(order(&texts, "book rust"), ["Rust book: ownership"]);
        assert_eq!(order(&texts, "rust cooking"), Vec::<&str>::new());
        assert_eq!(order(&texts, "  ").len(), 3);
    }

    #[test]
    fn typing_mistakes_are_forgiven_in_longer_words() {
        let texts = ["Downloads", "Keyboard shortcuts", "History"];
        for (typed, finds) in [
            ("donwloads", "Downloads"),
            ("dowloads", "Downloads"),
            ("downlaod", "Downloads"),
            ("keybord", "Keyboard shortcuts"),
            ("shortcusts", "Keyboard shortcuts"),
            ("histroy", "History"),
            ("jistory", "History"),
        ] {
            assert_eq!(order(&texts, typed), [finds], "{typed}");
        }
        assert!(order(&texts, "his7").len() == 1 && order(&texts, "hxs").is_empty(), "three letters have to be right");
        assert!(order(&["Downloads"], "uploads").is_empty());
    }

    #[test]
    fn strict_finds_only_what_was_typed() {
        let entry = Entry::new(&["New private window"]);
        assert!(Query::strict("npw").score(&entry).is_none());
        assert!(Query::strict("privaet").score(&entry).is_none());
        assert!(Query::strict("vate new").score(&entry).is_some());
    }

    #[test]
    fn accents_and_capitals_dont_matter_and_marks_fit_the_original() {
        let text = "😀 Café Zürich";
        let hit = &find(&[Entry::new(&[text])], &Query::new("zurich cafe"), 1)[0];
        let units: Vec<u16> = text.encode_utf16().collect();
        let marked: Vec<String> =
            hit.marks.iter().map(|&(a, b)| String::from_utf16(&units[a as usize..b as usize]).unwrap()).collect();
        assert_eq!(marked, ["Café", "Zürich"]);
        assert_eq!(order(&["Łódź", "Straße"], "lodz"), ["Łódź"]);
        assert_eq!(order(&["Łódź", "Straße"], "STRASSE"), ["Straße"]);
        let hit = &find(&[Entry::new(&["newTabPage"])], &Query::new("ntp"), 1)[0];
        assert_eq!(hit.marks, [(0, 1), (3, 4), (6, 7)]);
    }

    #[test]
    fn the_first_text_counts_most() {
        let entries = [Entry::new(&["Mail", "https://example.com"]), Entry::new(&["Example", "https://mail.com"])];
        let hits = find(&entries, &Query::new("mail"), 9);
        assert_eq!(hits.iter().map(|h| h.at).collect::<Vec<_>>(), [0, 1]);
        assert!(hits[1].marks.is_empty(), "the match is in the address, so nothing is marked in the title");
    }

    /// The promise is under 5 ms for 10,000 entries. Only a release build can say: `cargo test --release`.
    #[test]
    fn ten_thousand_entries_are_searched_in_time() {
        let words = ["review", "Keyboard", "guide", "the", "best", "Rust", "How to", "download", "GitHub", "price", "news", "über"];
        let entries: Vec<Entry> = (0..10_000usize)
            .map(|n| {
                let pick = |k: usize| words[(n * 7 + k * k * 31 + n / 13 * k) % words.len()];
                let title = format!("{} {} {} {} {n} | {}", pick(1), pick(2), pick(3), pick(4), pick(5));
                Entry::new(&[&title, &format!("https://www.site{}.com/{}/{n}?q={}", n % 97, pick(6), pick(7))])
            })
            .collect();
        for query in ["r", "keyb", "rust guide", "donwlod", "zzzz", "keybaord reveiw", "gtr", "how to download github best"] {
            let query = Query::new(query);
            let times = (0..9).map(|_| {
                let start = std::time::Instant::now();
                std::hint::black_box(find(&entries, &query, 50));
                start.elapsed()
            });
            let time = times.min().unwrap();
            println!("{:?} {time:?}", query.words.iter().map(|w| w.0.iter().collect::<String>()).collect::<Vec<_>>());
            if !cfg!(debug_assertions) {
                assert!(time.as_micros() < 5000, "{time:?}");
            }
        }
    }
}

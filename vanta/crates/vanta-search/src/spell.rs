//! Spelling in both languages, from the words of the index itself. The index doesn't know every word there is, so a word
//! that is missing there is changed only when everything speaks for a slip; otherwise another spelling is just offered.
use crate::{
    index::{Known, Reader},
    names,
    understand::{Field, Query},
    words::{self, Word},
};

pub struct Better {
    pub text: String,
    /// Sure enough to search for it at once. Otherwise it is only offered.
    pub sure: bool,
}

/// A word to put in place of another.
struct Change {
    word: Word,
    with: String,
    sure: bool,
}

pub fn correct(reader: &Reader, query: &Query) -> Option<Better> {
    if let Some(text) = other_layout(reader, query) {
        return Some(Better { text, sure: true });
    }
    let plain: Vec<&Word> =
        query.parts().filter(|p| !p.exact && p.field != Field::Address && p.words.len() == 1).map(|p| &p.words[0]).take(12).collect();
    let strange = |w: &&&Word| !words::is_small(&w.exact) && rare(reader, w);
    let doubtful: Vec<&Word> = plain.iter().filter(strange).copied().collect();
    // Mostly unknown words: another language or a field the index doesn't have, not a row of slips.
    let many = doubtful.iter().filter(|w| known(reader, &w.exact).is_none()).count();
    let mostly = many > 1 && many * 2 > plain.len();
    if many > 3 {
        return None;
    }
    let mut changes: Vec<Change> = doubtful.into_iter().filter_map(|w| better(reader, query, w, &plain)).collect();
    if changes.is_empty() {
        return None;
    }
    if mostly {
        let all: Vec<String> = changes.iter().map(|c| format!("\"{}\"", words::stem(&words::key(&c.with)))).collect();
        let together = reader.first(&all.join(" AND "), 1).is_ok_and(|ids| !ids.is_empty());
        let good = many == changes.len() && together && changes.iter().all(|c| c.sure);
        changes.iter_mut().for_each(|c| c.sure = good);
    }
    let sure = changes.iter().any(|c| c.sure);
    changes.retain(|c| c.sure == sure);
    let mut text = query.text.clone();
    changes.sort_by_key(|c| std::cmp::Reverse(c.word.at.start));
    for change in changes {
        // The places are in this very text, and the later ones are changed first.
        text.replace_range(change.word.at.clone(), &change.with);
    }
    Some(Better { text, sure })
}

/// In so few documents that it may be a slip. Code, numbers, short words and known names never are.
fn rare(reader: &Reader, word: &Word) -> bool {
    let long = word.exact.chars().count();
    (4..=30).contains(&long)
        && word.exact.chars().all(char::is_alphabetic)
        && names::others(&word.exact).is_empty()
        && crate::places::find(&word.exact).is_none()
        && known(reader, &word.exact).is_none_or(|k| !k.named && k.docs < 50)
        // Half a word, `promis`, finds all that `promise` finds.
        && reader.docs_with(&word.stem).unwrap_or(0) < 50
}

fn known(reader: &Reader, word: &str) -> Option<Known> {
    reader.word(word).ok().flatten()
}

/// How many documents a word has to be in before others are changed to it.
fn common(reader: &Reader) -> u32 {
    (reader.documents().unwrap_or(0) / 10_000).max(5)
}

fn better(reader: &Reader, query: &Query, word: &Word, all: &[&Word]) -> Option<Change> {
    let own = known(reader, &word.exact).map_or(0, |k| k.docs).max(reader.docs_with(&word.stem).unwrap_or(0));
    let typed = query.text.get(word.at.clone()).unwrap_or_default();
    // `McLaren`, `NASA`, and a name among small words.
    let capital = typed.chars().next().is_some_and(char::is_uppercase);
    if typed.chars().skip(1).any(char::is_uppercase) {
        return None;
    }
    let others: Vec<&Word> = all.iter().filter(|w| w.at != word.at && !words::is_small(&w.exact) && reader.docs_with(&w.stem).unwrap_or(0) > 0).copied().collect();
    let together = |candidate: &str| {
        let stem = words::stem(candidate);
        others.iter().any(|w| reader.first(&format!("\"{}\" AND \"{}\"", stem.replace('"', ""), w.stem.replace('"', "")), 1).is_ok_and(|ids| !ids.is_empty()))
    };
    let least = common(reader);
    let change = |with: String, sure: bool| Some(Change { word: word.clone(), with, sure });

    // `kuwaitairways`
    if own == 0
        && let Some(two) = two_words(reader, &word.exact)
    {
        return change(two, true);
    }

    let mut found: Vec<(f64, Slip, Known)> = vec![];
    for (slip, text) in slips(&word.exact) {
        if let Some(k) = known(reader, &text).filter(|k| k.docs >= 2)
            && !found.iter().any(|f| f.2.word == k.word)
        {
            found.push((f64::from(k.docs) * slip.worth(), slip, k));
        }
    }
    let long = word.exact.chars().count();
    if found.is_empty() && long >= 7 && own == 0 {
        found = two_slips(reader, &word.exact);
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut fitting: Vec<&(f64, Slip, Known)> = found.iter().take(5).filter(|f| together(&f.2.word)).collect();
    let (worth, slip, best) = *fitting.first().or(found.first().as_ref())?;
    let fits = !fitting.is_empty();
    let second = if fits { fitting.drain(..).nth(1).map_or(0.0, |f| f.0) } else { found.get(1).map_or(0.0, |f| f.0) };
    let clear = *worth > 8.0 * second;
    let with = best.shown.clone().unwrap_or_else(|| best.word.clone());
    // A word that is in the index too may be meant. It takes a far more common one to even offer that.
    if own > 0 {
        return if best.docs / 100 > own && *slip != Slip::Far { change(with, false) } else { None };
    }
    let sure = best.docs >= least
        && clear
        && !(capital && !fits)
        && match slip {
            Slip::Usual => long >= 5 || fits,
            Slip::Other => long >= 6 && fits,
            Slip::Far => long >= 9 && fits,
        };
    (sure || best.docs >= 2 && (fits || others.is_empty())).then(|| change(with, sure)).flatten()
}

/// What kind of slip lies between two words.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Slip {
    /// Two letters swapped, one doubled, left out or too much, a vowel or a letter that sounds the same.
    Usual,
    /// Any other letter.
    Other,
    /// More than one.
    Far,
}

impl Slip {
    fn worth(self) -> f64 {
        match self {
            Slip::Usual => 1.0,
            Slip::Other => 0.15,
            Slip::Far => 0.05,
        }
    }
}

const LATIN: &str = "abcdefghijklmnopqrstuvwxyz";
/// In the form `words` gives them.
const ARABIC: &str = "ابتثجحخدذرزسشصضطظعغفقكلمنهويء";
/// Letters that are taken for each other, because they sound or look alike.
const ALIKE: &[&str] = &["aeiouy", "ckq", "sz", "sc", "vw", "fv", "td", "pb", "gj", "mn", "ضظ", "ذزظ", "ثسص", "تط", "دض", "هح", "كق", "قغ", "اعء", "يء", "وء"];

fn alike(a: char, b: char) -> bool {
    ALIKE.iter().any(|set| set.contains(a) && set.contains(b))
}

/// Every word that is one slip away.
fn slips(word: &str) -> Vec<(Slip, String)> {
    let letters: Vec<char> = word.chars().collect();
    let all: Vec<char> = if words::is_arabic(word) { ARABIC } else { LATIN }.chars().collect();
    let join = |parts: &[&[char]]| parts.iter().copied().flatten().collect::<String>();
    let mut out = vec![];
    for n in 0..letters.len() {
        let (before, after) = (&letters[..n], &letters[n + 1..]);
        // The first letter is nearly always right.
        let inside = if n == 0 { Slip::Other } else { Slip::Usual };
        out.push((inside, join(&[before, after])));
        if let Some((next, rest)) = after.split_first() {
            out.push((Slip::Usual, join(&[before, &[*next, letters[n]], rest])));
        }
        for &c in all.iter().filter(|c| **c != letters[n]) {
            out.push((if alike(c, letters[n]) { inside } else { Slip::Other }, join(&[before, &[c], after])));
        }
    }
    for n in 0..=letters.len() {
        let kind = if n == 0 { Slip::Other } else { Slip::Usual };
        out.extend(all.iter().map(|c| (kind, join(&[&letters[..n], &[*c], &letters[n..]]))));
    }
    out
}

/// Common words two slips away that begin alike.
fn two_slips(reader: &Reader, word: &str) -> Vec<(f64, Slip, Known)> {
    let letters: Vec<char> = word.chars().collect();
    let start: String = letters[..if word.starts_with("ال") { 4 } else { 2 }].iter().collect();
    let least = common(reader);
    let mut found = vec![];
    // An unreadable index finds nothing, and the search itself says so.
    _ = reader.words_from(&start, |k| {
        if k.docs >= least && k.word.chars().count().abs_diff(letters.len()) <= 2 && distance(&letters, &k.word.chars().collect::<Vec<_>>()) == 2 {
            found.push((f64::from(k.docs) * Slip::Far.worth(), Slip::Far, k));
        }
    });
    found
}

/// How many letters have to be changed, put in, left out or swapped.
fn distance(a: &[char], b: &[char]) -> usize {
    let (mut before, mut last) = (vec![0; b.len() + 1], (0..=b.len()).collect::<Vec<usize>>());
    for (n, x) in a.iter().enumerate() {
        let mut row = vec![n + 1];
        for (m, y) in b.iter().enumerate() {
            let mut least = (last[m] + usize::from(x != y)).min(last[m + 1] + 1).min(row[m] + 1);
            if n > 0 && m > 0 && *x == b[m - 1] && a[n - 1] == *y {
                least = least.min(before[m - 1] + 1);
            }
            row.push(least);
        }
        before = std::mem::replace(&mut last, row);
    }
    last[b.len()]
}

/// Two words of the index that were written as one and stand next to each other in some documents.
fn two_words(reader: &Reader, word: &str) -> Option<String> {
    if word.chars().count() < 7 {
        return None;
    }
    let least = common(reader);
    let cuts = word.char_indices().skip(3).map(|c| c.0).filter(|at| word[*at..].chars().count() >= 3);
    cuts.filter_map(|at| {
        let (a, b) = (known(reader, &word[..at])?, known(reader, &word[at..])?);
        let phrase = format!("\"{} {}\"", words::stem(&a.word), words::stem(&b.word));
        let times = reader.first(&phrase, 50).ok()?.len() as u32;
        (a.docs >= least && b.docs >= least && times >= 2).then(|| (times, format!("{} {}", a.shown.unwrap_or(a.word), b.shown.unwrap_or(b.word))))
    })
    .max_by_key(|f| f.0)
    .map(|f| f.1)
}

/// The keys of an Arabic keyboard and what they give in English. `B` is two letters and comes last.
const KEYS: &[(&str, char)] = &[
    ("ض", 'q'), ("ص", 'w'), ("ث", 'e'), ("ق", 'r'), ("ف", 't'), ("غ", 'y'), ("ع", 'u'), ("ه", 'i'), ("خ", 'o'), ("ح", 'p'), ("ج", '['), ("د", ']'),
    ("ش", 'a'), ("س", 's'), ("ي", 'd'), ("ب", 'f'), ("ل", 'g'), ("ا", 'h'), ("ت", 'j'), ("ن", 'k'), ("م", 'l'), ("ك", ';'), ("ط", '\''),
    ("ئ", 'z'), ("ء", 'x'), ("ؤ", 'c'), ("ر", 'v'), ("ى", 'n'), ("ة", 'm'), ("و", ','), ("ز", '.'), ("ظ", '/'), ("ذ", '`'),
    ("أ", 'H'), ("إ", 'Y'), ("آ", 'N'), ("لا", 'b'),
];

/// `hg;,dj` is `الكويت` with the keyboard on English, and `لخخلمث` is `google` the other way round.
fn other_layout(reader: &Reader, query: &Query) -> Option<String> {
    let typed = query.text.trim();
    let count = typed.chars().count();
    if !(4..=60).contains(&count) || typed.contains(['"', ':', '(', '-', '+']) {
        return None;
    }
    let turned = if words::is_arabic(typed) {
        let all = typed.replace("لا", "b");
        all.chars().map(|c| KEYS.iter().find(|k| k.0.starts_with(c) && k.0.chars().count() == 1).map_or(c, |k| k.1)).collect::<String>()
    } else {
        typed.chars().map(|c| KEYS.iter().find(|k| k.1 == c).map_or(c.to_string(), |k| k.0.to_string())).collect()
    };
    let docs = |text: &str| -> Vec<u32> {
        words::split(text).iter().filter(|w| !words::is_small(&w.exact)).map(|w| known(reader, &w.exact).map_or(0, |k| k.docs)).collect()
    };
    let (is, was) = (docs(&turned), docs(typed));
    let all_known = !is.is_empty() && is.iter().all(|d| *d >= 2) && is.iter().sum::<u32>() >= common(reader);
    // Not one of the words as typed may mean anything.
    (all_known && was.iter().all(|d| *d == 0) && turned.chars().filter(|c| c.is_alphabetic()).count() >= 4).then_some(turned)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        index::{Document, Writer, tests::folder},
        understand,
    };
    use vanta_core::api::search::Search;

    fn reader(name: &str) -> Reader {
        let path = folder(name).join("i.db");
        let mut writer = Writer::open(&path).unwrap();
        let texts = [
            ("Restaurants in the city", "The best restaurants receive guests in the evening and google lists them"),
            ("A definition of weather", "Weather definitely changes the environment of a restaurant"),
            ("Kuwait Airways", "Kuwait Airways flies to many cities from Kuwait"),
            ("مدرسة في الكويت", "أفضل المدارس الخاصة في دولة الكويت ومواعيد التسجيل في المدرسة"),
            ("مستشفى الكويت", "مواعيد المستشفى وأرقام الاتصال في الكويت"),
        ];
        for n in 0..60 {
            let (title, text) = texts[n % texts.len()];
            let filler: String = (0..30).map(|i| format!(" w{}x{n}", i * n)).collect();
            let rare = if n == 7 { " zebrafish recieve" } else { "" };
            let document = Document { url: format!("https://s{n}.example/"), title: format!("{title} {n}"), text: format!("{text}{rare}{filler}"), ..Default::default() };
            writer.add(&document).unwrap();
        }
        writer.add(&Document { url: "https://n.example/".into(), title: "Weathar Ltd".into(), text: "A company".into(), ..Default::default() }).unwrap();
        writer.finish(0.0).unwrap();
        Reader::open(&path).unwrap()
    }

    fn corrected(reader: &Reader, text: &str) -> Option<(String, bool)> {
        correct(reader, &understand::read(&Search { text: text.into(), ..Default::default() })).map(|b| (b.text, b.sure))
    }

    #[test]
    fn slips_are_found_in_both_languages() {
        let r = reader("spell");
        for (typed, is) in [
            ("best restaurnats", "best restaurants"),
            ("resturants in the city", "restaurants in the city"),
            ("weathr definiton", "weather definition"),
            ("الكوييت", "الكويت"),
            ("المدارص الخاصة", "المدارس الخاصة"),
            ("مواعيد المستشفي الكويت", ""),
            ("kuwaitairways", "kuwait airways"),
            ("hg;,dj", "الكويت"),
            ("لخخلمث", "google"),
            ("site:example.com restaurnats", "site:example.com restaurants"),
        ] {
            let found = corrected(&r, typed);
            if is.is_empty() {
                assert_eq!(found, None, "{typed}");
            } else {
                assert_eq!(found, Some((is.to_string(), true)), "{typed}");
            }
        }
    }

    #[test]
    fn what_may_be_meant_stays() {
        let r = reader("spell-not");
        for typed in [
            "restaurants", "\"restaurnats\"", "weathar", "zebrafish", "err_resturant", "iPhone15", "McWeathr", "kubectl", "+restaurnats", "xqzt vbnk wrtz", "a", "", "otters",
            "intitle:\"weathr\"",
        ] {
            assert!(corrected(&r, typed).is_none_or(|b| !b.1), "{typed}: {:?}", corrected(&r, typed));
        }
        assert_eq!(corrected(&r, "weathar"), None, "it is a name in the index");
    }

    #[test]
    fn distances() {
        let d = |a: &str, b: &str| distance(&a.chars().collect::<Vec<_>>(), &b.chars().collect::<Vec<_>>());
        assert_eq!([d("abc", "abc"), d("abc", "acb"), d("abc", "ab"), d("", "ab"), d("restaurnats", "restaurants"), d("definitly", "definitely"), d("abcd", "dcba")], [0, 1, 1, 2, 1, 1, 3]);
    }
}

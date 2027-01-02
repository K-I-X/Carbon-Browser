//! Text made comparable: small letters without accents, so "Café" is found by "cafe".
use icu_normalizer::properties::{CanonicalDecompositionBorrowed, Decomposed};

/// Calls `each` with every letter the folded `c` is made of.
pub fn fold_char(c: char, each: &mut impl FnMut(char)) {
    if c.is_ascii() {
        return each(c.to_ascii_lowercase());
    }
    for c in c.to_lowercase() {
        // Letters that are a base letter with a stroke to a person but one letter to Unicode.
        let pair = match c {
            'ı' => "i",
            'ł' => "l",
            'ø' => "o",
            'đ' | 'ð' => "d",
            'ħ' => "h",
            'ß' => "ss",
            'æ' => "ae",
            'œ' => "oe",
            'þ' => "th",
            _ => "",
        };
        if !pair.is_empty() {
            pair.chars().for_each(&mut *each);
        } else if !is_accent(c) {
            each(base(c));
        }
    }
}

fn is_accent(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}

/// `ế` to `ê` to `e`. Marks of other scripts carry meaning (が isn't か), so they stay.
fn base(mut c: char) -> char {
    while let Decomposed::Expansion(first, mark) = CanonicalDecompositionBorrowed::new().decompose(c) {
        if !is_accent(mark) {
            break;
        }
        c = first;
    }
    c
}

pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    text.chars().for_each(|c| fold_char(c, &mut |c| out.push(c)));
    out
}

#[cfg(test)]
mod tests {
    use super::fold;

    #[test]
    fn accents_and_capitals_go_and_other_scripts_stay() {
        assert_eq!(fold("Café ĆWIRLEJ Ångström Straße"), "cafe cwirlej angstrom strasse");
        assert_eq!(fold("Tiếng Việt"), "tieng viet");
        assert_eq!(fold("cafe\u{301}"), "cafe");
        assert_eq!(fold("Мой İstanbul"), "мои istanbul");
        assert_eq!(fold("がくせい 한국어 हिन्दी 東京"), "がくせい 한국어 हिन्दी 東京");
    }
}

//! Text cut into words, the same way when VANTA's index is written and when it is asked. A word has its exact form and a
//! stem; only the stem is in the index, and the exact form decides the order.
use icu_normalizer::ComposingNormalizerBorrowed;
use std::{collections::HashMap, ops::Range, sync::LazyLock};
use vanta_core::text::fold_char;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Word {
    /// Small letters without accents; Arabic in its common form: `الكويت`, `c++`, `err_connection_reset`.
    pub exact: String,
    /// What is looked up: `running` and `runs` are `run`, `السيارات` is `سياره`.
    pub stem: String,
    /// Where it stands in the text, in bytes.
    pub at: Range<usize>,
    /// Other forms it is found under: `node.js` is also `node` and `js`, `wi-fi` is also `wifi`.
    pub more: Vec<String>,
}

/// Words longer than this are data, not words.
const LONGEST: usize = 64;

/// What a letter is for the splitter.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Letter,
    Arabic,
    /// One word each: Chinese and Japanese are written without spaces.
    Alone,
    Digit,
    Other(char),
    /// Marks and joiners that change nothing.
    Nothing,
}

/// Calls `each` with the plain letters of `c` and says what kind they are.
fn plain(c: char, each: &mut impl FnMut(char)) -> Kind {
    if c.is_ascii() {
        return match c {
            'a'..='z' | 'A'..='Z' => {
                each(c.to_ascii_lowercase());
                Kind::Letter
            }
            '0'..='9' => {
                each(c);
                Kind::Digit
            }
            _ => Kind::Other(c),
        };
    }
    match c {
        // Short vowels, the long dash inside words, and marks for reading the Quran aloud.
        '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{6d6}'..='\u{6ed}' | '\u{640}' => Kind::Nothing,
        '\u{ad}' | '\u{200c}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}' | '\u{fe0e}' | '\u{fe0f}' => {
            Kind::Nothing
        }
        '\u{300}'..='\u{36f}' => Kind::Nothing,
        '\u{660}'..='\u{669}' => digit(c, 0x660, each),
        '\u{6f0}'..='\u{6f9}' => digit(c, 0x6f0, each),
        '٫' => Kind::Other('.'),
        '٬' => Kind::Other(','),
        '’' | 'ʼ' | '‘' | '＇' => Kind::Other('\''),
        '‐' | '‑' | '–' => Kind::Other('-'),
        '\u{620}'..='\u{64a}' | '\u{66e}'..='\u{6d3}' | '\u{6fa}'..='\u{6ff}' | '\u{750}'..='\u{77f}' => {
            each(arabic(c));
            Kind::Arabic
        }
        // Forms of letters that only old programs and some PDFs write, and full-width Latin.
        '\u{fb50}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}' | '\u{ff00}'..='\u{ffef}' => {
            let mut buffer = [0; 4];
            let whole = ComposingNormalizerBorrowed::new_nfkc().normalize(c.encode_utf8(&mut buffer));
            let mut kind = Kind::Nothing;
            for part in whole.chars() {
                // What a form stands for is never such a form again, so this ends.
                let inner = if part == c { Kind::Other(c) } else { plain(part, each) };
                if kind == Kind::Nothing || matches!(kind, Kind::Other(_)) {
                    kind = inner;
                }
            }
            kind
        }
        '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{3ffff}' => {
            each(c);
            Kind::Alone
        }
        // Signs of Indian alphabets belong to their word though they aren't letters.
        _ if c.is_alphanumeric() || ('\u{900}'..='\u{dff}').contains(&c) => {
            fold_char(c, each);
            Kind::Letter
        }
        _ => Kind::Other(c),
    }
}

fn digit(c: char, zero: u32, each: &mut impl FnMut(char)) -> Kind {
    if let Some(d) = char::from_digit(c as u32 - zero, 10) {
        each(d);
    }
    Kind::Digit
}

/// People write these letters one for the other.
fn arabic(c: char) -> char {
    match c {
        'أ' | 'إ' | 'آ' | 'ٱ' | 'ٲ' | 'ٳ' => 'ا',
        'ى' | 'ئ' | 'ی' | 'ې' => 'ي',
        'ؤ' => 'و',
        'ة' | 'ۀ' | 'ە' | 'ہ' | 'ھ' => 'ه',
        'ک' | 'ڪ' => 'ك',
        'ڤ' | 'ڥ' => 'ف',
        'پ' => 'ب',
        'چ' => 'ج',
        _ => c,
    }
}

/// Small letters without accents and Arabic in its common form, everything else as it is.
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if let Kind::Other(c) = plain(c, &mut |c| out.push(c)) {
            out.push(c);
        }
    }
    out
}

/// The plain words of a text with one space between them: the same for two texts that say the same.
pub fn key(text: &str) -> String {
    let words: Vec<String> = split(text).into_iter().map(|w| w.exact).collect();
    words.join(" ")
}

pub fn is_arabic(word: &str) -> bool {
    word.chars().next().is_some_and(|c| ('\u{620}'..='\u{6ff}').contains(&c))
}

/// A word in the making.
#[derive(Default)]
struct Making {
    text: String,
    from: usize,
    to: usize,
    kind: Option<Kind>,
    /// Where `.` or `_` joined two parts.
    joints: Vec<usize>,
    /// Where a small letter was followed by a capital one.
    humps: Vec<usize>,
    /// It hangs on the word before it by a hyphen or an `&`.
    hangs: bool,
}

pub fn split(text: &str) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::with_capacity(text.len() / 6);
    let mut word = Making::default();
    let mut before = ' ';
    // The hyphen was the last thing seen, right after a word.
    let mut hyphen = false;
    let mut letters = text.char_indices().peekable();
    while let Some((at, c)) = letters.next() {
        let next = letters.peek().map(|n| n.1).unwrap_or(' ');
        let old = word.text.len();
        let kind = plain(c, &mut |c| word.text.push(c));
        match kind {
            Kind::Nothing => {
                // A mark at the end of a word is still inside it, for marking it on the screen.
                if old > 0 {
                    word.to = at + c.len_utf8();
                }
                continue;
            }
            Kind::Other(sign) => {
                let inside = old > 0 && next.is_alphanumeric();
                let digits = before.is_numeric() && next.is_numeric();
                match sign {
                    '_' if old > 0 || next.is_alphanumeric() => {
                        if old > 0 {
                            word.joints.push(old);
                            word.text.push('_');
                        }
                    }
                    // `node.js`, `3.5`, `ASP.NET`, but not the end of a sentence without a space.
                    '.' if inside && (digits || !next.is_uppercase() || before.is_uppercase()) => {
                        word.joints.push(old);
                        word.text.push('.');
                    }
                    // `1,000` is a number.
                    ',' if digits && thousands(&text[at + c.len_utf8()..]) => {}
                    '\'' if inside => {
                        if next == 's' && !text[at..].chars().nth(2).is_some_and(char::is_alphanumeric) {
                            letters.next();
                            let bare = word.text.clone();
                            finish(&mut word, &mut out);
                            if let Some(last) = out.last_mut() {
                                last.more.push(bare + "s");
                            }
                        }
                    }
                    // `C++`, `C#`, `notepad++`
                    '+' | '#' if old > 0 && !before.is_numeric() && word.kind == Some(Kind::Letter) && tail(&text[at..]) => {
                        word.text.push(sign);
                        word.to = at + 1;
                        before = c;
                        continue;
                    }
                    // `.NET`, `.gitignore`
                    '.' if old == 0 && !before.is_alphanumeric() && before != '.' && dotted(&text[at + c.len_utf8()..]) => {
                        word.text.push('.');
                        word.from = at;
                        word.to = at + c.len_utf8();
                        word.kind = Some(Kind::Letter);
                    }
                    '-' | '&' if inside => {
                        finish(&mut word, &mut out);
                        hyphen = true;
                        before = c;
                        continue;
                    }
                    _ => finish(&mut word, &mut out),
                }
                hyphen = false;
                before = c;
                continue;
            }
            _ => {}
        }
        // Arabic and Latin letters are never one word, and digits don't belong to an Arabic one.
        let apart = match word.kind {
            Some(Kind::Arabic) => kind != Kind::Arabic,
            Some(Kind::Digit | Kind::Letter) => kind == Kind::Arabic || kind == Kind::Alone,
            Some(Kind::Alone) => true,
            _ => false,
        };
        if apart && old > 0 {
            let started = word.text.split_off(old);
            finish(&mut word, &mut out);
            word.text = started;
        }
        if word.kind.is_none() {
            word.from = at;
            word.kind = Some(kind);
            word.hangs = hyphen;
            hyphen = false;
        } else if word.kind == Some(Kind::Digit) && kind == Kind::Letter {
            word.kind = Some(Kind::Letter);
        }
        if c.is_uppercase() && before.is_lowercase() && old > 0 {
            word.humps.push(old);
        }
        word.to = at + c.len_utf8();
        before = c;
    }
    finish(&mut word, &mut out);
    out
}

/// After the comma: three digits and no fourth.
fn thousands(rest: &str) -> bool {
    let digits = rest.chars().take(4).take_while(|c| c.is_numeric()).count();
    digits == 3
}

/// Only `+` and `#` until the word ends.
fn tail(rest: &str) -> bool {
    !rest.trim_start_matches(['+', '#']).starts_with(char::is_alphanumeric) && rest.chars().take_while(|c| matches!(c, '+' | '#')).count() <= 2
}

/// A name that begins with a dot: small letters, or capitals throughout.
fn dotted(rest: &str) -> bool {
    let mut next = rest.chars();
    match (next.next(), next.next()) {
        (Some(a), Some(b)) => a.is_ascii_lowercase() && b.is_ascii_alphanumeric() || a.is_ascii_uppercase() && b.is_ascii_uppercase(),
        _ => false,
    }
}

fn finish(word: &mut Making, out: &mut Vec<Word>) {
    let mut made = std::mem::take(word);
    let whole = made.text.trim_end_matches(['_', '.']).len();
    made.text.truncate(whole);
    if made.text.is_empty() {
        return;
    }
    if made.text.len() > LONGEST {
        made.text.truncate((0..=LONGEST).rev().find(|n| made.text.is_char_boundary(*n)).unwrap_or(0));
    }
    let mut more = vec![];
    let len = made.text.len();
    let parts = |cuts: &[usize], skip: usize| -> Vec<String> {
        let mut from = 0;
        let mut parts = vec![];
        for &cut in cuts.iter().filter(|c| **c < len).chain([&len]) {
            if let Some(part) = made.text.get(from..cut).filter(|p| !p.is_empty()) {
                parts.push(part.to_string());
            }
            from = cut + skip;
        }
        parts
    };
    if !made.joints.is_empty() {
        let pieces = parts(&made.joints, 1);
        if pieces.iter().all(|p| p.chars().count() == 1 && !p.starts_with(|c: char| c.is_ascii_digit())) {
            // `U.A.E.` is `uae`.
            made.text = pieces.concat();
        } else if !made.text.starts_with(|c: char| c.is_ascii_digit()) {
            more = pieces;
        }
    } else if made.humps.len() > 1 {
        more = parts(&made.humps, 0);
    }
    let bare = made.text.trim_start_matches('.').trim_end_matches(['+', '#']);
    if bare.len() != made.text.len() && bare.len() > 1 {
        more.push(bare.to_string());
    }
    if made.hangs
        && let Some(last) = out.last_mut()
        && made.text.len() + last.exact.len() <= LONGEST
        && !(made.kind == Some(Kind::Digit) && last.exact.starts_with(|c: char| c.is_ascii_digit()))
    {
        last.more.push(format!("{}{}", last.exact, made.text));
    }
    let stem = if made.kind == Some(Kind::Arabic) { arabic_stem(&made.text) } else { english_stem(&made.text) };
    out.push(Word { stem, exact: made.text, at: made.from..made.to, more });
}

/// The stem of a word that is already in its plain form.
pub fn stem(plain: &str) -> String {
    if is_arabic(plain) { arabic_stem(plain) } else { english_stem(plain) }
}

/// Words that look like they have an ending and don't, or whose stem is another word.
const WHOLE: &str = " news james paris texas jesus christmas canvas atlas alias bias lens series species https always perhaps united \
evening being boeing beijing during nothing something anything everything string king ring spring thing bring sting wing bing \
need speed feed seed weed deed indeed exceed proceed succeed hundred sacred limited kansas dubai swing sling \
mercedes hermes rolex windows ";

fn whole() -> &'static std::collections::HashSet<&'static str> {
    static ALL: LazyLock<std::collections::HashSet<&str>> = LazyLock::new(|| WHOLE.split_whitespace().collect());
    &ALL
}

/// How many groups of vowels: about the number of syllables.
fn beats(word: &[u8]) -> usize {
    let vowel = |n: usize| matches!(word[n], b'a' | b'e' | b'i' | b'o' | b'u') || word[n] == b'y' && n > 0;
    (0..word.len()).filter(|&n| vowel(n) && (n == 0 || !vowel(n - 1))).count()
}

/// Common words that change inside, and what they are the past or the plural of.
const CHANGED: &[(&str, &str)] = &[
    ("became", "become"), ("began", "begin"), ("begun", "begin"), ("built", "build"), ("bought", "buy"), ("made", "make"), ("wrote", "write"),
    ("written", "write"), ("went", "go"), ("gone", "go"), ("died", "die"), ("sold", "sell"), ("sent", "send"), ("paid", "pay"), ("broke", "break"),
    ("broken", "break"), ("chose", "choose"), ("chosen", "choose"), ("taken", "take"), ("took", "take"), ("gave", "give"), ("given", "give"),
    ("grew", "grow"), ("grown", "grow"), ("frozen", "freeze"), ("froze", "freeze"), ("stolen", "steal"), ("taught", "teach"), ("children", "child"),
    ("women", "woman"), ("people", "person"), ("feet", "foot"), ("teeth", "tooth"), ("mice", "mouse"), ("wives", "wife"), ("knives", "knife"),
    ("leaves", "leaf"), ("wolves", "wolf"), ("lives", "life"),
];

fn english_stem(word: &str) -> String {
    static CHANGED_BY: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| CHANGED.iter().copied().collect());
    if let Some(whole) = CHANGED_BY.get(word) {
        return english_stem(whole);
    }
    let bytes = word.as_bytes();
    if bytes.len() < 4 || !bytes.iter().all(u8::is_ascii_lowercase) || whole().contains(word) {
        return word.to_string();
    }
    let mut base = word;
    let mut from_verb = false;
    if let Some(rest) = base.strip_suffix("ies").filter(|r| r.len() > 2) {
        return format!("{rest}y");
    }
    if ["sses", "xes", "zes", "ches", "shes"].iter().any(|e| base.ends_with(e)) {
        base = &base[..base.len() - 2];
    } else if let Some(rest) = base.strip_suffix('s')
        && !["s", "u", "i"].iter().any(|e| rest.ends_with(e))
    {
        base = rest;
    }
    if let Some(rest) = base.strip_suffix("ie").filter(|r| r.len() > 2) {
        return format!("{rest}y");
    }
    for ending in ["ing", "ed"] {
        if let Some(rest) = base.strip_suffix(ending)
            && rest.len() >= 2
            && beats(rest.as_bytes()) > 0
            && !(ending == "ed" && (rest.ends_with('e') || rest.len() < 3 && rest != "us"))
        {
            // `studied` is `study`.
            if ending == "ed" && rest.ends_with('i') {
                return format!("{}y", &rest[..rest.len() - 1]);
            }
            base = rest;
            from_verb = true;
            break;
        }
    }
    let b = base.as_bytes();
    let n = b.len();
    if from_verb && n > 2 && b[n - 1] == b[n - 2] && !matches!(b[n - 1], b'l' | b's' | b'z' | b'e' | b'o') {
        return base[..n - 1].to_string();
    }
    if beats(b) > 1 {
        // `update`, `updating`, `updated`
        return base.strip_suffix('e').filter(|_| n > 4 && (beats(&b[..n - 1]) > 1 || base.ends_with("eate"))).unwrap_or(base).to_string();
    }
    let vowel = |c: u8| matches!(c, b'a' | b'e' | b'i' | b'o' | b'u');
    if from_verb && n >= 2 && !vowel(b[n - 1]) && !matches!(b[n - 1], b'w' | b'x' | b'y') && vowel(b[n - 2]) && (n == 2 || !vowel(b[n - 3])) {
        // `making` is `make`.
        return format!("{base}e");
    }
    base.to_string()
}

/// Plurals that change inside the word, which no rule finds: plural and singular, in the common form of `arabic`.
const BROKEN: &[(&str, &str)] = &[
    ("مطاعم", "مطعم"), ("مدارس", "مدرسه"), ("شوارع", "شارع"), ("فنادق", "فندق"), ("كتب", "كتاب"), ("طرق", "طريقه"),
    ("اسعار", "سعر"), ("اخبار", "خبر"), ("وظايف", "وظيفه"), ("صور", "صوره"), ("افلام", "فيلم"), ("فلم", "فيلم"), ("بنوك", "بنك"),
    ("برامج", "برنامج"), ("العاب", "لعبه"), ("ارقام", "رقم"), ("مواقع", "موقع"), ("عطور", "عطر"), ("هواتف", "هاتف"),
    ("اجهزه", "جهاز"), ("دول", "دوله"), ("مدن", "مدينه"), ("اطباء", "طبيب"), ("ادويه", "دواء"), ("مساجد", "مسجد"),
    ("اسواق", "سوق"), ("حدايق", "حديقه"), ("مناطق", "منطقه"), ("بيوت", "بيت"), ("شقق", "شقه"), ("كلاب", "كلب"), ("قطط", "قطه"),
    ("الوان", "لون"), ("دروس", "درس"), ("اسيله", "سوال"), ("حلول", "حل"), ("شروط", "شرط"), ("قوانين", "قانون"), ("مصانع", "مصنع"),
    ("مكاتب", "مكتب"), ("ملاعب", "ملعب"), ("متاحف", "متحف"), ("مراكز", "مركز"), ("رسوم", "رسم"), ("عروض", "عرض"), ("شركاء", "شريك"),
    ("امراض", "مرض"), ("اعراض", "عرض"), ("اطفال", "طفل"), ("رجال", "رجل"), ("نساء", "امراه"), ("ايام", "يوم"),
    ("اشهر", "شهر"), ("شهور", "شهر"), ("اسابيع", "اسبوع"), ("سنوات", "سنه"), ("سنين", "سنه"), ("مشاكل", "مشكله"), ("رسايل", "رساله"),
    ("قواعد", "قاعده"), ("ملفات", "ملف"), ("مفاتيح", "مفتاح"), ("نوافذ", "نافذه"), ("شاشات", "شاشه"), ("كتل", "كتله"), ("وصفات", "وصفه"),
    ("اطعمه", "طعام"), ("مشاريع", "مشروع"), ("جزر", "جزيره"), ("انهار", "نهر"), ("جبال", "جبل"), ("بحار", "بحر"), ("ابراج", "برج"),
    ("عقود", "عقد"), ("فواتير", "فاتوره"), ("حروف", "حرف"), ("اغاني", "اغنيه"), ("حقوق", "حق"), ("علوم", "علم"), ("اعلام", "علم"),
    ("فحوصات", "فحص"), ("مطارات", "مطار"), ("تاشيرات", "تاشيره"), ("جوازات", "جواز"), ("رحلات", "رحله"), ("نتايج", "نتيجه"),
    ("جداول", "جدول"), ("مواعيد", "موعد"), ("اوقات", "وقت"), ("صيدليات", "صيدليه"), ("عيادات", "عياده"), ("مستشفيات", "مستشفي"),
    ("مباريات", "مباراه"), ("لغات", "لغه"), ("جامعات", "جامعه"), ("اهداف", "هدف"), ("فرق", "فريق"), ("لاعبين", "لاعب"),
];

/// Words that begin with `ال` or end like a plural as part of themselves.
const ROOTED: &str = " الله الي الا الان الف الم الذي التي الذين الماس الياف البوم المانيا الماني البانيا الكترون الكتروني الكترونيه \
الكترونيات اليه اليها اليوم فلسطين تلفزيون ياسمين ملايين عيون زيتون ليمون قانون تامين تدوين تكوين تحسين تمرين تموين \
بنزين بروتين فيتامين اثنين الصين بحرين حسين حنين ياسين تشرين لبنان سكين مساكين عنوان ذات نبات بنات وقود صلاه حياه وفاه ";

fn arabic_stem(word: &str) -> String {
    static BROKEN_BY: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| BROKEN.iter().copied().collect());
    static ROOTED_ALL: LazyLock<std::collections::HashSet<&str>> = LazyLock::new(|| ROOTED.split_whitespace().collect());
    let count = |w: &str| w.chars().count();
    let known = |w: &str| BROKEN_BY.get(w).map(|s| s.to_string()).or_else(|| ROOTED_ALL.contains(w).then(|| w.to_string()));
    // `اليوم` is a word of its own, and so is `يوم`: what people mean by it is the day.
    if word == "اليوم" {
        return "يوم".into();
    }
    if let Some(stem) = known(word) {
        return stem;
    }
    let mut base = word;
    for (article, least) in [("وال", 3), ("وبال", 3), ("ولل", 3), ("بال", 3), ("لل", 3), ("ال", 2)] {
        if let Some(rest) = base.strip_prefix(article).filter(|r| count(r) >= least) {
            base = rest;
            break;
        }
    }
    if let Some(stem) = known(base) {
        return stem;
    }
    // His, her, their: `شركتها` is `شركه`.
    for (ending, instead) in [("تهم", "ه"), ("تها", "ه"), ("ته", "ه"), ("هم", ""), ("ها", "")] {
        if let Some(rest) = base.strip_suffix(ending).filter(|r| count(r) >= 3) {
            return feminine(&format!("{rest}{instead}"));
        }
    }
    for ending in ["ون", "ين"] {
        if let Some(rest) = base.strip_suffix(ending).filter(|r| count(r) >= 4) {
            return rest.to_string();
        }
    }
    if let Some(rest) = base.strip_suffix("ات").filter(|r| count(r) >= 3) {
        return feminine(&format!("{rest}ه"));
    }
    feminine(base)
}

/// `كويتيه` is `كويتي`.
fn feminine(word: &str) -> String {
    match word.strip_suffix("يه").filter(|r| r.chars().count() >= 3) {
        Some(rest) => format!("{rest}ي"),
        None => word.to_string(),
    }
}

/// Words that say little by themselves, in their exact form.
pub fn is_small(word: &str) -> bool {
    static ALL: LazyLock<std::collections::HashSet<&str>> = LazyLock::new(|| SMALL.split_whitespace().collect());
    ALL.contains(word)
}

const SMALL: &str = "a an the of to in on at by for from with without and or is are was were be been am do does did done has have had \
i me my we our you your he she it its they them their this that these those there here what which who whom whose when where why how \
as if then than so not no can could should would will shall may might must about into over under up down out off again just also \
any some all more most such own same too very s t im ive dont cant \
في من الي علي عن مع هو هي هم هن انا انت نحن هذا هذه هذي ذلك تلك الذي التي الذين ما ماذا من متي اين وين كيف لماذا ليش شلون كم هل \
و او ثم لا لم لن ان انه انها كان كانت يكون تكون قد كل بعض اي ايش شنو شو منو بين عند بعد قبل حتي اذا لكن بل غير ال يا فيها فيه \
افضل احسن best top";

#[cfg(test)]
mod tests {
    use super::*;

    fn exact(text: &str) -> Vec<String> {
        split(text).into_iter().map(|w| w.exact).collect()
    }

    fn same(words: &[&str]) {
        let stems: Vec<String> = words.iter().map(|w| stem(&split(w)[0].exact)).collect();
        assert!(stems.windows(2).all(|p| p[0] == p[1]), "{words:?} {stems:?}");
    }

    fn apart(a: &str, b: &str) {
        assert_ne!(split(a)[0].stem, split(b)[0].stem, "{a} {b}");
    }

    #[test]
    fn code_versions_and_names_stay_whole() {
        for (text, words) in [
            ("C++ and C# or F#.", vec!["c++", "and", "c#", "or", "f#"]),
            (".NET 9 (ASP.NET)", vec![".net", "9", "asp.net"]),
            ("ERR_CONNECTION_RESET 0x80070005", vec!["err_connection_reset", "0x80070005"]),
            ("node.js v22.1.0, next", vec!["node.js", "v22.1.0", "next"]),
            ("It's John's. Don’t!", vec!["it", "john", "dont"]),
            ("1,234,567 and 1,2,3", vec!["1234567", "and", "1", "2", "3"]),
            ("U.A.E. u.k.", vec!["uae", "uk"]),
            ("the end.Next one", vec!["the", "end", "next", "one"]),
            ("__init__ #kuwait 1+1", vec!["init", "kuwait", "1", "1"]),
            ("東京 tower", vec!["東", "京", "tower"]),
            ("edit .gitignore... now", vec!["edit", ".gitignore", "now"]),
            ("Crème BRÛLÉE", vec!["creme", "brulee"]),
        ] {
            assert_eq!(exact(text), words, "{text}");
        }
    }

    #[test]
    fn parts_and_joined_forms_are_found_too() {
        let more = |text: &str| split(text).into_iter().flat_map(|w| w.more).collect::<Vec<_>>();
        assert_eq!(more("wi-fi"), ["wifi"]);
        assert_eq!(more("node.js"), ["node", "js"]);
        assert_eq!(more("ERR_CONNECTION_RESET"), ["err", "connection", "reset"]);
        assert_eq!(more("getElementById"), ["get", "element", "by", "id"]);
        assert_eq!(more("AT&T"), ["att"]);
        assert_eq!(more("McDonald's"), ["mcdonalds"]);
        assert_eq!(more(".NET"), ["net"]);
        assert_eq!(more("2024-05-01 3.5"), Vec::<String>::new());
    }

    #[test]
    fn english_endings_go_and_different_words_stay_apart() {
        same(&["install", "installs", "installed", "installing"]);
        same(&["make", "makes", "making"]);
        same(&["run", "runs", "running"]);
        same(&["update", "updates", "updated", "updating"]);
        same(&["create", "creating", "created"]);
        same(&["company", "companies"]);
        same(&["movie", "movies"]);
        same(&["study", "studies", "studied"]);
        same(&["class", "classes"]);
        same(&["virus", "viruses"]);
        same(&["box", "boxes"]);
        same(&["use", "uses", "used", "using"]);
        same(&["plan", "planned", "planning"]);
        for (a, b) in [("news", "new"), ("care", "car"), ("united", "unit"), ("hoping", "hopping"), ("evening", "even"), ("string", "str")] {
            apart(a, b);
        }
    }

    #[test]
    fn arabic_is_one_however_it_is_written() {
        assert_eq!(exact("الْكُوَيْت الـــكويت"), ["الكويت", "الكويت"]);
        assert_eq!(exact("إلى أحمد مدرسة مستشفى"), ["الي", "احمد", "مدرسه", "مستشفي"]);
        assert_eq!(exact("٢٠٢٦ و ۲۰۲۶ و ١٬٠٠٠"), ["2026", "و", "2026", "و", "1000"]);
        assert_eq!(exact("ﻛﺘﺎﺏ ﷲ ＡＢＣ"), ["كتاب", "الله", "abc"]);
        assert_eq!(exact("سعر الـiPhone 15 كوفيد19"), ["سعر", "ال", "iphone", "15", "كوفيد", "19"]);
        assert_eq!(exact("ڤيديو پيبسي"), ["فيديو", "بيبسي"]);
        same(&["سيارة", "السيارة", "سيارات", "والسيارات", "بالسيارات", "للسيارات"]);
        same(&["مطعم", "المطاعم", "مطاعم"]);
        same(&["كويتي", "كويتية", "الكويتية"]);
        same(&["مهندس", "المهندسين", "مهندسون"]);
        same(&["شركة", "شركتها", "الشركات"]);
        same(&["ألعاب", "لعبة", "الألعاب"]);
        same(&["جو", "الجو"]);
        for (a, b) in [("وزارة", "زيارة"), ("مدرسة", "مدرس"), ("لبنان", "لبن"), ("الله", "له"), ("جامعة", "جامع"), ("بالون", "لون")] {
            apart(a, b);
        }
        assert_eq!(split("الوزارة")[0].stem, split("وزارة")[0].stem, "a word may begin with و");
    }

    #[test]
    fn places_point_into_the_text() {
        let text = "Café — C++ في الْكُوَيْتِ!";
        let cut: Vec<&str> = split(text).iter().map(|w| &text[w.at.clone()]).collect();
        assert_eq!(cut, ["Café", "C++", "في", "الْكُوَيْتِ"]);
    }

    /// Whatever a page holds goes through here.
    #[test]
    fn no_text_can_break_it() {
        let parts = [
            "a", "Z", "9", ".", ",", "_", "-", "'", "’s", "+", "#", "&", " ", "ال", "\u{64b}", "\u{640}", "ﷺ", "ﷲ", "İ", "ß", "漢", "😀", "\u{200d}",
            "\u{300}", "ｱ", "\u{fdfa}", "\u{ffff}", "ا", "٣", "٫", "٬", "\0", "ไทย", "का",
        ];
        for a in parts {
            for b in parts {
                for c in parts {
                    let text = format!("{a}{b}{c}{a}");
                    for word in split(&text) {
                        assert!(!word.exact.is_empty() && !word.stem.is_empty(), "{text:?}");
                        assert!(text.get(word.at.clone()).is_some(), "{text:?} {word:?}");
                        assert!(!word.exact.contains(char::is_whitespace), "{text:?}");
                    }
                    fold(&text);
                }
            }
        }
        split(&"x".repeat(10_000));
        split(&"ا.".repeat(10_000));
    }

    #[test]
    fn a_stem_keeps_its_stem() {
        for word in ["became", "people", "built", "installing", "updates", "companies", "viruses", "السيارات", "الكويتية", "مطاعم", "شركتها"] {
            let once = split(word)[0].stem.clone();
            assert_eq!(stem(&once), once, "{word}");
        }
    }
}

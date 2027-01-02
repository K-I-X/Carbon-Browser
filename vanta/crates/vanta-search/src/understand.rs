//! What was typed, understood: words, operators, the place in it, and what the person wants.
use crate::{
    index::{language, site_and_path},
    places::{self, Place},
    time,
    words::{self, Word},
};
use std::ops::Range;
use vanta_core::api::{
    Millis,
    search::{Search, SearchKind},
};

/// Longer questions are cut: nobody types this much, and a pasted book must not hold up anything.
pub const LONGEST: usize = 1000;
const MOST_WORDS: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Field {
    #[default]
    Any,
    Title,
    Body,
    /// Title or body
    Page,
    Address,
}

/// Words that belong together: one word, or several that have to follow each other.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Part {
    pub words: Vec<Word>,
    /// Was in quotes or had a `+`, or all is meant as it was typed: only the exact form counts.
    pub exact: bool,
    /// Was in quotes, had a `+` or stood beside an `AND`: no result without it.
    pub must: bool,
    pub field: Field,
    /// Left out first when nothing has all words: `the`, `how to`, `best`.
    pub weak: bool,
}

/// Something the person wants besides the words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Want {
    /// A site itself, like its front page or where to sign in.
    Site,
    HowTo,
    /// Help with an error message.
    Error,
    Fact,
    Definition,
    /// Somewhere close: `Query::place` or the person's own town.
    Near,
    Fresh,
    Pictures,
    Videos,
    News,
    Buy,
    /// What others say.
    Talk,
    Weather,
    Time,
    Translate,
    Money,
    Download,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Query {
    /// What was typed without hidden signs. Every `Word::at` points into it.
    pub text: String,
    /// The words alone, as they were typed, with no operators: for a source that knows none, and to show.
    pub plain: String,
    /// Every one of these has to be there; of the parts in one, any is enough (`OR`).
    pub all: Vec<Vec<Part>>,
    /// None of these may be there.
    pub none: Vec<Part>,
    /// Site and the beginning of a path: `github.com` with `/rust-lang`. Any of them is enough.
    pub sites: Vec<(String, String)>,
    pub no_sites: Vec<(String, String)>,
    /// File types, like `pdf`.
    pub files: Vec<String>,
    pub no_files: Vec<String>,
    /// From an operator or from the filter.
    pub language: Option<String>,
    pub region: Option<String>,
    pub from: Option<Millis>,
    pub to: Option<Millis>,
    /// The language it was asked in, `ar` or `en`, from its letters.
    pub speaks: &'static str,
    /// The place it names, and where the words of it are in `exact_words`.
    pub place: Option<(&'static Place, Range<usize>)>,
    /// What is wanted and what said so, strongest first.
    pub wants: Vec<(Want, String)>,
    /// The country came from `loc:`, so only what is about it counts. Otherwise it only comes first.
    pub only_region: bool,
    /// Operators nobody knows, or with a value that makes no sense. They were taken as words, and the page says so.
    pub odd: Vec<String>,
    /// The first word that was too much. It and all after it aren't looked for.
    pub cut: Option<String>,
}

impl Query {
    pub fn wants(&self, want: Want) -> bool {
        self.wants.iter().any(|w| w.0 == want)
    }

    /// Every word that is looked for, in its exact form and in order, operators not counted.
    pub fn exact_words(&self) -> Vec<String> {
        self.parts().filter(|p| !matches!(p.field, Field::Address)).flat_map(|p| p.words.iter().map(|w| w.exact.clone())).collect()
    }

    pub fn parts(&self) -> impl Iterator<Item = &Part> {
        self.all.iter().flatten()
    }

    /// Nothing to look for and nothing to filter by.
    pub fn is_empty(&self) -> bool {
        self.all.is_empty() && self.sites.is_empty() && self.files.is_empty()
    }

    /// Where the person means: the place in the question, else their own town when they ask for what is near.
    pub fn town<'a>(&self, search: &'a Search) -> Option<&'a str>
    where
        Self: 'a,
    {
        match &self.place {
            Some((place, _)) if place.size != places::Size::Country => Some(place.name),
            _ => search.near.as_deref().filter(|n| !n.trim().is_empty()),
        }
    }
}

const QUOTES: &[char] = &['"', '“', '”', '„', '‟', '«', '»', '＂', '〝', '〞'];

/// One piece of what was typed.
#[derive(Default)]
struct Piece {
    /// Before a colon, in small letters: `site`.
    name: String,
    value: String,
    /// Where `value` begins in the text.
    at: usize,
    quoted: bool,
    sign: Option<char>,
    /// `(` or `)`, and no value.
    bracket: Option<char>,
}

fn pieces(text: &str) -> Vec<Piece> {
    let mut out = vec![];
    let mut rest = text.char_indices().peekable();
    let mut open = 0;
    while let Some(&(start, c)) = rest.peek() {
        if c.is_whitespace() {
            rest.next();
            continue;
        }
        if c == ')' && open > 0 {
            rest.next();
            open -= 1;
            out.push(Piece { bracket: Some(c), ..Piece::default() });
            continue;
        }
        let mut piece = Piece { at: start, ..Piece::default() };
        let after = text[start + c.len_utf8()..].chars().next().unwrap_or(' ');
        if matches!(c, '-' | '−' | '–' | '+') && !after.is_whitespace() && !matches!(after, '-' | '+') {
            piece.sign = Some(if c == '+' { '+' } else { '-' });
            rest.next();
        }
        // The name of an operator, when there is one and something follows it.
        let here = rest.peek().map_or(text.len(), |p| p.0);
        if let Some(colon) = text[here..].find(':').filter(|n| (1..=10).contains(n)) {
            let name = text[here..here + colon].to_lowercase();
            let next = text[here + colon + 1..].chars().next().unwrap_or(' ');
            if OPERATORS.contains(&name.as_str()) && !next.is_whitespace() {
                piece.name = name;
                while rest.peek().is_some_and(|p| p.0 <= here + colon) {
                    rest.next();
                }
            }
        }
        piece.at = rest.peek().map_or(text.len(), |p| p.0);
        if rest.next_if(|p| p.1 == '(').is_some() {
            open += 1;
            piece.bracket = Some('(');
            out.push(piece);
            continue;
        }
        if let Some(&(at, open)) = rest.peek()
            && QUOTES.contains(&open)
        {
            rest.next();
            piece.quoted = true;
            piece.at = at + open.len_utf8();
            // A quote that is never closed lasts to the end: that is what people see while they type.
            for (_, c) in rest.by_ref() {
                if QUOTES.contains(&c) {
                    break;
                }
                piece.value.push(c);
            }
        } else {
            while let Some(&(_, c)) = rest.peek() {
                if c.is_whitespace() || QUOTES.contains(&c) && !inch(&piece.value, c) || c == ')' && open > 0 {
                    break;
                }
                piece.value.push(c);
                rest.next();
            }
        }
        if !piece.value.is_empty() {
            out.push(piece);
        }
    }
    out
}

/// `27"` is a size, not the beginning of a quote.
fn inch(before: &str, quote: char) -> bool {
    matches!(quote, '"' | '”') && before.ends_with(|c: char| c.is_numeric()) && !before.contains(char::is_alphabetic)
}

const OPERATORS: &[&str] = &[
    "site", "filetype", "ext", "intitle", "inbody", "intext", "inpage", "inurl", "lang", "language", "loc", "location", "before", "after",
];

/// Operators of other search engines that VANTA has nothing for.
const FOREIGN: &[&str] = &[
    "contains", "inanchor", "ip", "prefer", "feed", "hasfeed", "url", "related", "cache", "info", "link", "allintitle", "allinurl", "allintext", "source",
    "define", "imagesize",
];

/// What is inside one pair of brackets, or all of it.
#[derive(Default)]
struct Level {
    all: Vec<Vec<Part>>,
    /// Where the last thing begins, which an `OR` after it means. None after a filter.
    last: Option<usize>,
    or: bool,
    and: bool,
    /// The next thing may not be there.
    not: bool,
    /// Nothing in these brackets may be there.
    none: bool,
    /// `intitle:(one two)` is meant for both.
    name: String,
}

impl Level {
    /// Adds a word, a phrase or what was in brackets.
    fn add(&mut self, mut unit: Vec<Vec<Part>>) {
        if unit.is_empty() {
            return;
        }
        if std::mem::take(&mut self.and) {
            demand(&mut unit);
        }
        let at = self.last.filter(|_| std::mem::take(&mut self.or));
        let Some(at) = at else {
            self.last = Some(self.all.len());
            return self.all.extend(unit);
        };
        // (a and b) or (c and d) is the same as (a or c) and (a or d) and (b or c) and (b or d).
        let before = self.all.split_off(at);
        let strong = |p: &Part| Part { weak: false, ..p.clone() };
        let either = |a: &[Part], b: &[Part]| a.iter().chain(b).map(strong).collect::<Vec<Part>>();
        if before.len() * unit.len() <= 24 {
            self.all.extend(before.iter().flat_map(|a| unit.iter().map(move |b| either(a, b))));
        } else {
            // shortcut: any of all these words is enough, needed only for long lists of long lists
            self.all.push(either(&before.concat(), &unit.concat()));
        }
    }
}

/// What stands on either side of an `AND` has to be there.
fn demand(unit: &mut [Vec<Part>]) {
    unit.iter_mut().flatten().for_each(|p| (p.must, p.weak) = (true, false));
}

/// The words of a phrase. A `*` alone in it stands for any one word.
fn phrase(value: &str) -> Vec<Word> {
    let mut words: Vec<Word> = vec![];
    let mut from = 0;
    let alone = |at: usize| !value[..at].ends_with(|c: char| !c.is_whitespace()) && !value[at + 1..].starts_with(|c: char| !c.is_whitespace());
    for at in value.match_indices('*').map(|m| m.0).filter(|at| alone(*at)).chain([value.len()]) {
        let inside = words::split(&value[from..at]);
        words.extend(inside.into_iter().map(|w| Word { at: w.at.start + from..w.at.end + from, ..w }));
        if at < value.len() && !words.is_empty() {
            words.push(Word { exact: ANY.into(), stem: ANY.into(), at: at..at + 1, more: vec![] });
        }
        from = (at + 1).min(value.len());
    }
    while words.last().is_some_and(|w| w.exact == ANY) {
        words.pop();
    }
    words
}

/// Any one word inside a phrase.
pub(crate) const ANY: &str = "*";

pub fn read(search: &Search) -> Query {
    let hidden = |c: &char| !matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}' | '\u{61c}');
    let text: String = crate::index::cut(search.text.trim(), LONGEST).chars().filter(hidden).collect();
    let mut query = Query {
        language: search.language.as_deref().map(language).filter(|l| !l.is_empty()),
        region: search.region.as_deref().and_then(places::country).map(String::from).or_else(|| {
            search.region.clone().filter(|r| r.len() == 2).map(|r| r.to_uppercase())
        }),
        from: search.from,
        to: search.to,
        speaks: if arabic(&text) { "ar" } else { "en" },
        ..Query::default()
    };
    let mut levels = vec![Level::default()];
    let mut plain: Vec<String> = vec![];
    let mut count = 0;
    for mut piece in pieces(&text) {
        let Some(level) = levels.last_mut() else { break };
        match piece.bracket {
            Some('(') => {
                let none = std::mem::take(&mut level.not) || piece.sign == Some('-');
                let name = if piece.name.is_empty() { level.name.clone() } else { piece.name };
                if levels.len() < 20 {
                    levels.push(Level { none, name, ..Level::default() });
                }
                continue;
            }
            Some(_) => {
                close(&mut levels, &mut query);
                continue;
            }
            None if piece.name.is_empty() => piece.name = level.name.clone(),
            None => {}
        }
        let bare = piece.name == level.name && !piece.quoted && piece.sign.is_none();
        if bare {
            match piece.value.as_str() {
                "OR" | "|" | "||" => {
                    level.or = level.last.is_some();
                    continue;
                }
                "AND" | "&&" => {
                    if let Some(last) = level.last {
                        demand(&mut level.all[last..]);
                        level.and = true;
                    }
                    continue;
                }
                "NOT" => {
                    level.not = true;
                    continue;
                }
                _ => {}
            }
        }
        let without = std::mem::take(&mut level.not) || piece.sign == Some('-');
        let (mut field, value) = (Field::Any, piece.value.as_str());
        // Filters take their piece away; a value that makes no sense leaves it as words.
        let filter = match piece.name.as_str() {
            "site" => {
                let site = site(value);
                let good = !site.0.is_empty();
                if good {
                    if without { &mut query.no_sites } else { &mut query.sites }.push(site);
                }
                Some(good)
            }
            "filetype" | "ext" => {
                let ending = value.trim_start_matches('.').to_lowercase();
                let good = (1..=8).contains(&ending.len()) && ending.bytes().all(|b| b.is_ascii_alphanumeric());
                if good {
                    if without { &mut query.no_files } else { &mut query.files }.push(ending);
                }
                Some(good)
            }
            "lang" | "language" => {
                let code = tongue(value);
                query.language = code.clone().or(query.language);
                Some(code.is_some())
            }
            "loc" | "location" => {
                let country = places::country(value);
                query.only_region |= country.is_some();
                query.region = country.map(String::from).or(query.region);
                // A town also has to be looked for by its name; a country is a filter.
                if let Some(place) = places::find(value).filter(|p| p.size != places::Size::Country) {
                    query.place = Some((place, 0..0));
                }
                Some(country.is_some())
            }
            "before" => {
                let day = time::date(value);
                query.to = day.or(query.to);
                Some(day.is_some())
            }
            "after" => {
                let day = time::date(value);
                query.from = day.or(query.from);
                Some(day.is_some())
            }
            _ => None,
        };
        match filter {
            Some(true) => {
                (level.last, level.or, level.and) = (None, false, false);
                continue;
            }
            Some(false) => query.odd.push(format!("{}:{value}", piece.name)),
            None => {}
        }
        if bare && value.strip_suffix(':').is_some_and(|name| OPERATORS.contains(&name)) {
            query.odd.push(value.into());
        }
        if let Some((name, _)) = value.split_once(':').filter(|(name, rest)| !piece.quoted && !rest.is_empty() && FOREIGN.contains(name)) {
            query.odd.push(format!("{name}:"));
        }
        match piece.name.as_str() {
            "intitle" => field = Field::Title,
            "inbody" | "intext" => field = Field::Body,
            "inpage" => field = Field::Page,
            "inurl" => field = Field::Address,
            _ => {}
        }
        let mut words = if piece.quoted { phrase(value) } else { words::split(value) };
        words.iter_mut().for_each(|w| w.at = w.at.start + piece.at..w.at.end + piece.at);
        if count + words.len() > MOST_WORDS {
            let more = words.split_off(MOST_WORDS.saturating_sub(count));
            query.cut = query.cut.or(more.into_iter().next().map(|w| w.exact));
        }
        count += words.len();
        if words.is_empty() {
            continue;
        }
        let exact = piece.quoted || piece.sign == Some('+');
        if without {
            query.none.push(Part { words, exact, field, ..Part::default() });
            continue;
        }
        plain.push(value.trim().to_string());
        // `wi-fi` or `"to be or not"` is one thing; `a/b` is two words.
        let together = exact || words.len() > 1 && words[..words.len() - 1].iter().all(|w| !w.more.is_empty());
        let parts: Vec<Part> = if together {
            vec![Part { words, exact, must: exact, field, weak: false }]
        } else {
            words.into_iter().map(|w| Part { weak: words::is_small(&w.exact), words: vec![w], exact, must: exact, field }).collect()
        };
        level.add(parts.into_iter().map(|p| vec![p]).collect());
    }
    // A bracket that is never closed lasts to the end.
    while levels.len() > 1 {
        close(&mut levels, &mut query);
    }
    query.all = levels.pop().map(|l| l.all).unwrap_or_default();
    if search.as_typed {
        query.all.iter_mut().flatten().for_each(|p| p.exact = true);
    }
    query.plain = plain.join(" ");
    query.text = text;
    look_for_place(&mut query);
    look_for_wants(&mut query, search.kind);
    // `TypeError: undefined is not a function`: what the value was at that moment, pages write `x` there.
    if query.exact_words().iter().any(|w| is_code(w)) {
        for part in query.all.iter_mut().flatten().filter(|p| !p.exact && p.words.iter().all(|w| matches!(w.exact.as_str(), "undefined" | "null"))) {
            part.weak = true;
        }
    }
    // `line by line`: the second time it says nothing new.
    for n in 1..query.all.len() {
        let [part] = query.all[n].as_slice() else { continue };
        let same = |c: &Vec<Part>| c.len() == 1 && !c[0].weak && c[0].field == part.field && c[0].words.iter().map(|w| &w.stem).eq(part.words.iter().map(|w| &w.stem));
        if !part.exact && query.all[..n].iter().any(same) {
            query.all[n][0].weak = true;
        }
    }
    // When every word is small they are what was asked for: `the who`.
    if query.all.iter().flatten().all(|p| p.weak) {
        query.all.iter_mut().flatten().for_each(|p| p.weak = false);
    }
    query
}

/// Ends the innermost bracket. The outermost level stays.
fn close(levels: &mut Vec<Level>, query: &mut Query) {
    let Some(inner) = levels.pop() else { return };
    match levels.last_mut() {
        Some(_) if inner.none => query.none.extend(inner.all.into_iter().flatten()),
        Some(outer) => outer.add(inner.all),
        None => levels.push(inner),
    }
}

fn arabic(text: &str) -> bool {
    let (mut arabic, mut other) = (0, 0);
    for c in text.chars().filter(|c| c.is_alphabetic()) {
        *if ('\u{600}'..='\u{6ff}').contains(&c) { &mut arabic } else { &mut other } += 1;
    }
    // `iPhone 15 سعر` is an Arabic question with a name in it.
    arabic * 3 > other
}

/// `https://www.Example.com/docs/` is `example.com` with `/docs`.
fn site(value: &str) -> (String, String) {
    let value = value.trim().trim_start_matches("*.").trim_start_matches('.');
    let value = value.split_once("://").map_or(value, |v| v.1);
    if value.contains('@') || value.is_empty() {
        return Default::default();
    }
    let (host, path) = site_and_path(&format!("https://{value}"));
    (host.trim_start_matches("https://").to_string(), path)
}

fn tongue(value: &str) -> Option<String> {
    let value = words::key(value);
    let code = match value.as_str() {
        "arabic" | "العربيه" | "عربي" => "ar",
        "english" | "الانجليزيه" | "انجليزي" => "en",
        "french" | "الفرنسيه" => "fr",
        "german" => "de",
        "spanish" => "es",
        "turkish" | "التركيه" => "tr",
        "hindi" => "hi",
        "urdu" => "ur",
        code if code.split(' ').next().is_some_and(|c| (2..=3).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_lowercase())) => {
            code.split(' ').next()?
        }
        _ => return None,
    };
    Some(code.into())
}

fn look_for_place(query: &mut Query) {
    // `kuwait OR bahrain` is about neither alone.
    let single: Vec<bool> = query.all.iter().flat_map(|c| c.iter().flat_map(|p| p.words.iter().map(|_| c.len() == 1))).collect();
    if let Some((place, words)) = places::within(&query.exact_words()).filter(|(_, at)| single.get(at.clone()).is_some_and(|s| s.iter().all(|s| *s))) {
        query.place = Some((place, words.clone()));
        // The name of a place weighs as much as any word, also when it has an `al` in it.
        let mut at = 0;
        for part in query.all.iter_mut().flatten() {
            if words.contains(&at) {
                part.weak = false;
            }
            at += part.words.len();
        }
    }
    if let Some((place, _)) = &query.place
        && query.region.is_none()
    {
        query.region = Some(place.country.into());
    }
}

/// What tells that something is wanted, in the plain form of `words`. Those with a `~` are about the wish alone: they aren't
/// looked for when nothing has all words.
const CUES: &[(Want, &str)] = &[
    (Want::HowTo, "~how to|~how do i|~how do you|~how can i|~steps to|tutorial|guide|~كيف|~كيفيه|~طريقه|~خطوات|~شلون|شرح"),
    (Want::Error, "error|exception|traceback|stack trace|not working|wont start|failed to|cannot|cant open|crash|crashes|fix|blue screen|خطا|مشكله|لا يعمل|ما يشتغل|حل مشكله|تعطل"),
    (Want::Definition, "~what is|~what are|~whats|~define|~meaning of|meaning|definition|~ما هو|~ما هي|~ماهو|~ماهي|~شنو|~معني|تعريف"),
    (Want::Fact, "~who is|~who was|~who|~when|~when is|~when did|~where is|~how many|~how much|~how old|~how tall|~how far|capital of|population|~من هو|~من هي|~متي|~كم|~اين|~وين|عاصمه|عدد سكان"),
    (Want::Near, "~near me|~nearby|~close to me|~around me|~near|~closest|~nearest|~قريب مني|~قريبه مني|~بالقرب مني|~القريبه|~اقرب|~جنبي|~حولي الان|restaurants in|hotels in|cafes in|open now|مفتوح الان|مطاعم|صيدليه مناوبه"),
    (Want::News, "news|breaking|headlines|اخبار|خبر عاجل|عاجل"),
    (Want::Fresh, "~latest|~today|~now|~this week|~this month|~this year|~newest|~recent|~currently|~tonight|~tomorrow|release date|score|live|election|elections|standings|fixtures|نتيجه|نتائج|انتخابات|الانتخابات|~اليوم|~الان|~احدث|~اخر|~جديد|~الليله|~غدا|~باجر"),
    (Want::Pictures, "~images of|~pictures of|~photos of|~pics of|images|photos|wallpaper|wallpapers|logo|~صور|خلفيات|شعار"),
    (Want::Videos, "video|videos|trailer|watch|فيديو|فيديوهات|مقطع|اعلان فيلم"),
    (Want::Buy, "~buy|price|prices|cheap|cheapest|deal|deals|discount|for sale|~شراء|سعر|اسعار|ارخص|عروض|للبيع|خصم"),
    (Want::Talk, "~vs|~versus|~ضد|reddit|forum|review|reviews|opinions|worth it|مراجعه|تقييم|تجربه|راي|منتدي"),
    (Want::Site, "~official site|~official website|~website|~homepage|~login|~log in|~sign in|~الموقع الرسمي|~موقع|~تسجيل الدخول|~تسجيل دخول"),
    (Want::Weather, "weather|forecast|temperature|rain|sunrise|sunset|طقس|الطقس|حاله الجو|درجه الحراره|الشروق|الغروب"),
    (Want::Time, "time in|~what time|time now|current time|time zone|الساعه|الوقت في|التوقيت"),
    (Want::Translate, "translate|translation|in arabic|in english|ترجمه|ترجم|بالانجليزي|بالعربي"),
    (Want::Money, "exchange rate|currency|stock|stock price|share price|bitcoin|btc|ethereum|سعر الصرف|صرف|دولار|الدولار|دينار|سهم|اسهم|بتكوين"),
    (Want::Download, "download|install|setup|تحميل|تنزيل|تثبيت"),
];

fn look_for_wants(query: &mut Query, kind: SearchKind) {
    let words = query.exact_words();
    let mut weak = vec![false; words.len()];
    for (want, cues) in CUES {
        let mut said = None;
        for cue in cues.split('|') {
            let (about_wish, cue) = cue.strip_prefix('~').map_or((false, cue), |c| (true, c));
            let parts: Vec<&str> = cue.split(' ').collect();
            let Some(at) = words.windows(parts.len()).position(|w| w == parts) else { continue };
            said.get_or_insert(cue);
            if about_wish {
                weak[at..at + parts.len()].fill(true);
            }
        }
        if let Some(cue) = said {
            query.wants.push((*want, format!("“{cue}”")));
        }
    }
    // An error message says it without any such word.
    if let Some(code) = words.iter().find(|w| is_code(w))
        && !query.wants(Want::Error)
    {
        query.wants.insert(0, (Want::Error, format!("“{code}”")));
    }
    let asked_by_kind = match kind {
        SearchKind::Images => Some(Want::Pictures),
        SearchKind::Videos => Some(Want::Videos),
        SearchKind::News => Some(Want::News),
        SearchKind::Maps => Some(Want::Near),
        SearchKind::Shopping => Some(Want::Buy),
        SearchKind::Discussions => Some(Want::Talk),
        SearchKind::Web => None,
    };
    if let Some(want) = asked_by_kind
        && !query.wants(want)
    {
        query.wants.push((want, String::new()));
    }
    let mut at = 0;
    for part in query.all.iter_mut().flatten() {
        if part.field != Field::Address {
            part.weak |= !part.exact && weak[at..at + part.words.len()].iter().all(|w| *w);
            at += part.words.len();
        }
    }
}

/// `err_connection_reset`, `0x80070005`, `e0277`, `ora-00942`
pub(crate) fn is_code(word: &str) -> bool {
    let bytes = word.as_bytes();
    let hex = word.strip_prefix("0x").is_some_and(|h| h.len() >= 4 && h.bytes().all(|b| b.is_ascii_hexdigit()));
    let digits = bytes.iter().filter(|b| b.is_ascii_digit()).count();
    let numbered = bytes.len() >= 4 && matches!(bytes[0], b'e' | b'c') && digits == bytes.len() - 1;
    hex || numbered || word.starts_with("err_") || word.starts_with("error_") || word.ends_with("exception") && bytes.len() > 9 || word.ends_with("error") && bytes.len() > 7
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(text: &str) -> Query {
        read(&Search { text: text.into(), ..Default::default() })
    }

    /// `{a|b} c` with quotes for exact parts and a `?` after weak ones.
    fn drawn(query: &Query) -> String {
        let part = |p: &Part| {
            let words = p.words.iter().map(|w| w.exact.as_str()).collect::<Vec<_>>().join(" ");
            let words = if p.exact { format!("\"{words}\"") } else if p.words.len() > 1 { format!("({words})") } else { words };
            let field = match p.field {
                Field::Any => "",
                Field::Title => "title:",
                Field::Body => "body:",
                Field::Page => "page:",
                Field::Address => "address:",
            };
            format!("{field}{words}{}{}", if p.weak { "?" } else { "" }, if p.must && !p.exact { "!" } else { "" })
        };
        let all = query.all.iter().map(|c| match c.as_slice() {
            [one] => part(one),
            many => format!("{{{}}}", many.iter().map(part).collect::<Vec<_>>().join("|")),
        });
        all.chain(query.none.iter().map(|p| format!("-{}", part(p)))).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn words_and_operators() {
        for (typed, is) in [
            ("rust ownership", "rust ownership"),
            ("\"to be or not\" hamlet", "\"to be or not\" hamlet"),
            ("“exact words” «اقتباس هنا» x", "\"exact words\" \"اقتباس هنا\" x"),
            ("jaguar -car −cat +speed", "jaguar \"speed\" -car -cat"),
            ("cats OR dogs food", "{cats|dogs} food"),
            ("a1 | b2 | c3", "{a1|b2|c3}"),
            ("a1 OR (b2 c3)", "{a1|b2} {a1|c3}"),
            ("(a1 b2) OR c3 d4", "{a1|c3} {b2|c3} d4"),
            ("x1 (a1 OR \"b2 c3\") -(d4 OR e5)", "x1 {a1|\"b2 c3\"} -d4 -e5"),
            ("((a1 OR b2) c3", "{a1|b2} c3"),
            ("foo(bar) :) (2024)", "foo bar 2024"),
            ("intitle:(red blue)", "title:red title:blue"),
            ("site:a.com OR b2", "b2"),
            ("x1 site:a.com OR b2", "x1 b2"),
            ("inpage:cats OR inpage:\"big dogs\"", "{page:cats|page:\"big dogs\"}"),
            ("\"the * of kuwait *\"", "\"the * of kuwait\""),
            ("\"* c* 5*\"", "\"c 5\""),
            ("tea AND milk NOT sugar", "tea! milk! -sugar"),
            ("a1 (b2 OR c3) AND d4 e5", "a1 {b2!|c3!} d4! e5"),
            ("AND x1 site:a.com AND b2", "x1 b2"),
            ("OR x", "x"),
            ("intitle:rust inbody:\"the book\" inpage:cargo", "title:rust body:\"the book\" page:cargo"),
            ("-intitle:old new1", "new1 -title:old"),
            ("inurl:docs intext:cargo", "address:docs body:cargo"),
            ("the best phone", "the? best? phone"),
            ("the who", "the who"),
            ("TypeError: undefined is not a function", "typeerror undefined? is? not? a? function"),
            ("read file line by line", "read file line by? line?"),
            ("wi-fi router", "(wi fi) router"),
            ("27\" monitor", "27 monitor"),
            ("c++ -- test", "c++ test"),
            ("site: kuwait", "site kuwait"),
            ("\"open quote", "\"open quote\""),
            ("foo:bar", "foo bar"),
            ("cafe near me", "cafe near? me?"),
        ] {
            assert_eq!(drawn(&ask(typed)), is, "{typed}");
        }
    }

    #[test]
    fn filters() {
        let q = ask("report site:https://www.MOI.gov.kw/main/ -site:x.com filetype:.PDF ext:doc lang:arabic loc:الكويت after:2024 before:2025-06-01");
        assert_eq!(q.plain, "report");
        assert_eq!(q.sites, [("moi.gov.kw".into(), "/main".into())]);
        assert_eq!(q.no_sites, [("x.com".into(), String::new())]);
        assert_eq!(q.files, ["pdf", "doc"]);
        assert_eq!((q.language.as_deref(), q.region.as_deref()), (Some("ar"), Some("KW")));
        assert_eq!((q.from, q.to), (time::date("2024"), time::date("2025-06-01")));
        assert_eq!(ask("x language:EN-gb").language.as_deref(), Some("en"));
        assert_eq!(ask("site:*.gov.kw visa").sites[0].0, "gov.kw");
        assert_eq!(ask("site:kw visa").sites[0].0, "kw");
        assert_eq!(ask("loc:salmiya coffee").place.unwrap().0.name, "Salmiya");
        assert!(ask("loc:zzz after:zzz lang:zzzzz site:@ x").sites.is_empty());
        assert_eq!(drawn(&ask("(cats OR dogs) food")), "{cats|dogs} food");
        assert_eq!(ask("site:(a.com OR b.org) x").sites.len(), 2);
        assert_eq!(ask("x NOT site:x.com").no_sites, [("x.com".into(), String::new())]);
        let both = ask("loc:gb AND lang:en x");
        assert_eq!((both.region.as_deref(), both.language.as_deref(), both.only_region), (Some("GB"), Some("en"), true));
        assert!(ask("hotels kuwait OR bahrain").place.is_none() && ask("hotels kuwait").place.is_some());
        let from_filters = read(&Search { text: "x".into(), language: Some("ar-KW".into()), region: Some("kw".into()), ..Default::default() });
        assert_eq!((from_filters.language.as_deref(), from_filters.region.as_deref()), (Some("ar"), Some("KW")));
    }

    #[test]
    fn what_is_wanted() {
        for (typed, want) in [
            ("how to install rust", Want::HowTo),
            ("كيف أجدد البطاقة المدنية", Want::HowTo),
            ("ERR_CONNECTION_RESET", Want::Error),
            ("error[E0277] trait bound", Want::Error),
            ("0x80070005 windows update", Want::Error),
            ("coffee near me", Want::Near),
            ("مطاعم قريبة مني", Want::Near),
            ("أخبار الكويت اليوم", Want::News),
            ("latest python version", Want::Fresh),
            ("who is the emir of kuwait", Want::Fact),
            ("ما هو الذكاء الاصطناعي", Want::Definition),
            ("طقس الكويت", Want::Weather),
            ("time in tokyo", Want::Time),
            ("سعر ايفون", Want::Buy),
            ("kfh login", Want::Site),
            ("صور قطط", Want::Pictures),
        ] {
            let q = ask(typed);
            assert!(q.wants(want), "{typed} {:?}", q.wants);
        }
        assert!(ask("otters").wants.is_empty());
    }

    #[test]
    fn places_regions_and_languages() {
        let q = ask("مطاعم في السالمية");
        assert_eq!((q.place.clone().unwrap().0.name, q.region.as_deref(), q.speaks), ("Salmiya", Some("KW"), "ar"));
        assert_eq!(ask("سعر iPhone 15 في الكويت").speaks, "ar");
        assert_eq!(ask("iPhone 15 سعر").speaks, "ar");
        assert_eq!(ask("weather").speaks, "en");
        let near = Search { near: Some("Jahra".into()), ..Default::default() };
        assert_eq!(ask("coffee near me").town(&near), Some("Jahra"));
        assert_eq!(ask("coffee in salmiya").town(&near), Some("Salmiya"));
    }

    #[test]
    fn what_makes_no_sense_is_words_and_said() {
        let q = ask("report lang:zzzzz before:soon contains:pdf filetype:???");
        assert_eq!(q.odd, ["lang:zzzzz", "before:soon", "contains:", "filetype:???"]);
        assert_eq!(ask("site: kuwait").odd, ["site:"]);
        assert_eq!(drawn(&q), "report zzzzz soon contains pdf");
        assert!(ask("http://a.b:80 10:30 foo:bar \"cache:x\"").odd.is_empty());
        assert!(ask("loc:kw visa").only_region && !ask("visa kuwait").only_region);
    }

    #[test]
    fn nothing_typed_can_break_it() {
        let parts = ["\"", "“", "-", "+", "site:", ":", "!", "OR", "NOT", " ", "ال", "a", "\u{200f}", "27\"", "filetype:", "/", "@", "\\", "😀", "(", ")", "before:", "«", "%", "*"];
        for a in parts {
            for b in parts {
                for c in parts {
                    for d in ["", " x", "\"", "-y"] {
                        let q = ask(&format!("{a}{b}{c}{d}"));
                        for w in q.parts().flat_map(|p| &p.words) {
                            assert!(q.text.get(w.at.clone()).is_some());
                        }
                    }
                }
            }
        }
        let long = ask(&(0..150).map(|n| format!("w{n} ")).collect::<String>());
        assert_eq!((long.exact_words().len(), long.cut.as_deref()), (MOST_WORDS, Some("w40")));
        ask(&"(a1 OR b2 ".repeat(90));
        ask(&"(a1 b2 c3 d4) OR ".repeat(50));
    }
}

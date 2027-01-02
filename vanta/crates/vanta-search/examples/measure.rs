//! How fast VANTA Search is on an index of made-up documents whose words are spread like in real language.
//!
//! `cargo run --release -p vanta-search --example measure -- <index.db> <documents>` makes the index when it isn't there and
//! then measures. Every line of the result is the median and the slowest of 40 runs.
use std::{
    path::Path,
    sync::{Arc, atomic::AtomicBool, mpsc},
    time::{Duration, Instant},
};
use vanta_core::api::{
    Id,
    search::{Safe, Search, SearchKind, Spot},
};
use vanta_search::{
    index::{Collection, Document, Writer},
    run::{Engine, You},
    source::{Fetch, Request},
};

/// A small generator with a fixed start, so every run makes the same documents.
struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn part(&mut self) -> f64 {
        self.next() as f64 / u64::MAX as f64
    }
}

const ENGLISH: &str = "the of and to in a is for on that with as by at from was are it be this have an or not you his they has one all were more \
their will who been but when what there out time year people city state first new school government company world life day work system \
program question water house area money story fact month lot study book eye job word business issue side kind head service friend father \
power hour game line end member law car community name president team minute idea body information back parent face others level office door \
health person art war history party result change morning reason research girl guy moment air teacher force education install windows python error \
rust code file update server network browser search index weather kuwait bank airline restaurant hospital pharmacy hotel visa passport salary price \
phone camera battery review best cheap download free video music film football match league goal player recipe rice chicken coffee tea sugar";
const ARABIC: &str = "في من على إلى عن مع هذا هذه التي الذي كان كانت وقد الكويت دولة مدينة مطعم مطاعم أفضل شركة بنك سعر أسعار وزارة جامعة مدرسة مستشفى \
صيدلية طبيب موعد جواز سفر تأشيرة سيارة هاتف كاميرا برنامج تحميل طريقة عمل وصفة أرز دجاج قهوة شاي سكر ماء بيت شارع منطقة السالمية حولي الجهراء \
الفروانية الأحمدي طقس اليوم غدا أخبار كرة القدم مباراة فريق لاعب هدف تاريخ علم كتاب قصة لغة عربية إنجليزية ترجمة معنى كلمة سؤال جواب مشكلة حل خطأ";

/// Common words first; after them made-up ones of syllables, rarer and rarer.
struct Vocabulary {
    words: Vec<String>,
    /// Zipf: the n-th word comes 1/n as often as the first.
    bounds: Vec<f64>,
}
impl Vocabulary {
    fn new(common: &str, syllables: &[&str], many: usize, dice: &mut Dice) -> Vocabulary {
        let mut words: Vec<String> = common.split_whitespace().map(String::from).collect();
        while words.len() < many {
            let long = 2 + dice.below(3);
            words.push((0..long).map(|_| syllables[dice.below(syllables.len())]).collect());
        }
        let mut sum = 0.0;
        let bounds = (1..=words.len()).map(|n| { sum += 1.0 / (n as f64 + 1.7); sum }).collect();
        Vocabulary { words, bounds }
    }
    fn word(&self, dice: &mut Dice) -> &str {
        let at = dice.part() * self.bounds.last().copied().unwrap_or(1.0);
        &self.words[self.bounds.partition_point(|b| *b < at).min(self.words.len() - 1)]
    }
    fn words(&self, count: usize, dice: &mut Dice) -> String {
        (0..count).map(|_| self.word(dice)).collect::<Vec<_>>().join(" ")
    }
}

fn build(path: &Path, many: usize) {
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
    let latin = ["ka", "lo", "mi", "ter", "son", "ve", "ra", "ni", "gal", "po", "stu", "der", "ing", "al", "en", "ic", "for", "ta", "be", "qui", "zan", "ro", "men", "ty"];
    let arabic = ["با", "مر", "سا", "لي", "نو", "كر", "حم", "دي", "طا", "فر", "عل", "شم", "قا", "زي", "هد", "خا", "رو", "تم"];
    let english = Vocabulary::new(ENGLISH, &latin, 200_000, &mut dice);
    let arab = Vocabulary::new(ARABIC, &arabic, 80_000, &mut dice);
    let start = Instant::now();
    let mut writer = Writer::open(path).expect("the index can be made");
    writer.collection(&Collection { id: "made-up".into(), name: "Made up".into(), ..Default::default() }).expect("a collection");
    for n in 0..many {
        let words = if n % 5 == 4 { &arab } else { &english };
        let mut text = String::new();
        for part in 0..3 + dice.below(5) {
            if part > 0 {
                text += &format!("# {}{}\n", if dice.below(4) == 0 { "How to " } else { "" }, words.words(3, &mut dice));
            }
            for _ in 0..1 + dice.below(4) {
                let long = 8 + dice.below(14);
                text += &words.words(long, &mut dice);
                text += ". ";
            }
            text.push('\n');
        }
        let kind = match n % 50 { 0..8 => SearchKind::Maps, 8..11 => SearchKind::News, 11..13 => SearchKind::Discussions, _ => SearchKind::Web };
        let long = 1 + dice.below(5);
        let document = Document {
            url: format!("https://site{}.example/{n}", dice.below(many / 12 + 1)),
            title: words.words(long, &mut dice),
            text,
            language: Some(if n % 5 == 4 { "ar" } else { "en" }.into()),
            date: (n % 3 == 0).then(|| 1_767_225_600_000.0 - dice.part() * 3e11),
            kind,
            collection: "made-up".into(),
            standing: dice.part().powi(3),
            adult: Some(false),
            place: (kind == SearchKind::Maps).then(|| Spot { latitude: 29.0 + dice.part(), longitude: 47.5 + dice.part(), kind: "shop".into(), ..Default::default() }),
            ..Default::default()
        };
        writer.add(&document).expect("a document");
        if n % 50_000 == 49_999 {
            println!("{:>7} documents after {:?}", n + 1, start.elapsed());
        }
    }
    writer.finish(1_767_225_600_000.0).expect("the index can be finished");
    println!("{many} documents written in {:?}", start.elapsed());
}

struct Nobody;
impl Fetch for Nobody {
    fn fetch(&self, _: &Id, _: &Request, _: &AtomicBool) -> Result<Vec<u8>, String> {
        Err("There is no network here.".into())
    }
}

/// `measure <index.db> <documents> <question>` asks only that.
const QUESTIONS: &[&str] = &[
    "kuwait", "kuwait bank", "best restaurant kuwait city", "how to install python on windows", "the", "the of and to in", "time", "time year people city state first new",
    "what is the price of a phone", "weather", "\"new school\"", "\"the government of the city\"", "people OR time -house", "site:site7.example water", "error install rust server",
    "what are the best places in the city to find a cheap hotel with a good restaurant and free coffee near the hospital", "kalomi", "zanroty menqui", "restaurnat kuwiat", "weathre tody",
    "مطاعم", "أفضل مطاعم الكويت", "الكويت", "في", "طريقة عمل الأرز بالدجاج", "بالكويت والسالمية", "كيف أحصل على جواز سفر في دولة الكويت", "مطعم السالميه قريب", "lang:ar bank", "intitle:kuwait",
    "filetype:pdf kuwait", "before:2020 football match", "news kuwait", "pharmacy near me", "a* b*", "best",
];
const TYPED: &[&str] = &["k", "ku", "kuw", "kuwait b", "how to", "the", "t", "best rest", "ال", "الك", "مطاعم", "مطاعم ال", "restaurnat", "how to install p", "zzzzzz", "ب"];

fn measure(what: &str, mut run: impl FnMut()) {
    let mut times: Vec<Duration> = (0..40).map(|_| { let start = Instant::now(); run(); start.elapsed() }).collect();
    let first = times[0];
    times.sort();
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    println!("{:>7.1} {:>7.1} {:>7.1}  {what}", ms(first), ms(times[20]), ms(times[39]));
}

fn main() {
    let mut given = std::env::args().skip(1);
    let (Some(path), many) = (given.next(), given.next().and_then(|n| n.parse().ok()).unwrap_or(300_000)) else {
        return println!("measure <index.db> <documents>");
    };
    let path = Path::new(&path);
    if !path.exists() {
        build(path, many);
    }
    println!("{} MB", std::fs::metadata(path).map_or(0, |m| m.len()) / 1_000_000);
    let start = Instant::now();
    let engine = Arc::new(Engine::new(Some(path), vec![], Arc::new(Nobody)));
    let ask = |text: &str, kind: SearchKind| {
        let search = Search { text: text.into(), kind, near: Some("29.3,48.0".into()), safe: Safe::Moderate, ..Default::default() };
        let (send, told) = mpsc::channel();
        let _running = engine.start(search, You::default(), move |r| _ = send.send(r));
        told.recv().map_or(0, |r| r.items.len())
    };
    ask("kuwait", SearchKind::Web);
    println!("opened and first answer in {:?}\n\n  first  median slowest  question, in milliseconds", start.elapsed());
    let only = given.next();
    for question in only.as_deref().map_or(QUESTIONS.to_vec(), |o| vec![o]) {
        let found = ask(question, SearchKind::Web);
        measure(&format!("{question}  ({found})"), || _ = ask(question, SearchKind::Web));
    }
    if only.is_some() {
        return;
    }
    for question in ["pharmacy", "restaurant kuwait", "صيدلية", "the"] {
        measure(&format!("places: {question}"), || _ = ask(question, SearchKind::Maps));
    }
    println!("\nwhile typing");
    for typed in TYPED {
        let found = engine.suggest(typed, &You::default()).len();
        measure(&format!("{typed}  ({found})"), || _ = engine.suggest(typed, &You::default()));
    }
}

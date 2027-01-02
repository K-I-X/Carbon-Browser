//! Answers worked out here: sums, units, the time somewhere, and a sentence or two taken word for word from a page that is
//! named. Nothing is put into other words, and where no page clearly answers there is no answer.
use crate::{
    index::{Reader, Trouble},
    look::Sought,
    rank::Item,
    run::OWN,
    show::{marked, sentences},
    time,
    understand::{Query, Want},
    weights::Factor,
    words,
};
use std::collections::HashSet;
use vanta_core::{
    address::show,
    api::{
        Millis,
        search::{About, Answer, Question, Words},
    },
    calc,
};

/// The longest answer, in letters. Who wants more opens the page.
const LONG: usize = 330;

/// A heading or a title that asks something.
pub fn is_question(text: &str) -> bool {
    let first = words::split(text).into_iter().next().map(|w| w.exact).unwrap_or_default();
    text.trim_end().ends_with(['?', '؟']) || matches!(first.as_str(), "how" | "why" | "كيف" | "لماذا" | "كيفيه")
}

/// What needs no page at all.
pub fn worked_out(query: &Query, now: Millis, arabic: bool) -> Vec<Answer> {
    let plain = |text: String| vec![Words { text, hit: false }];
    let mut out = vec![];
    let sum = calc::answer(&query.text).or_else(|| calc::answer(&in_english(&query.text)?));
    if let Some(sum) = sum {
        let units = sum.text.contains(char::is_alphabetic) || sum.text.contains('°');
        out.push(Answer { kind: if units { "units" } else { "sum" }.into(), asked: query.text.clone(), text: plain(sum.text), ..Answer::default() });
    }
    if query.wants(Want::Time)
        && let Some((place, _)) = query.place.as_ref().filter(|(p, _)| !p.zone.is_empty())
        && let Some(clock) = time::clock(place.zone, now)
    {
        const DAYS: [[&str; 7]; 2] = [
            ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"],
            ["الاثنين", "الثلاثاء", "الأربعاء", "الخميس", "الجمعة", "السبت", "الأحد"],
        ];
        let day = DAYS[usize::from(arabic)][clock.weekday.min(6)];
        let text = format!("{:02}:{:02} · {day} {}/{}/{} · UTC{}", clock.hour, clock.minute, clock.day, clock.month, clock.year, clock.ahead);
        let asked = if arabic { place.arabic } else { place.name }.to_string();
        out.push(Answer { kind: "time".into(), asked, text: plain(text), date: Some(now), ..Answer::default() });
    }
    out
}

/// `كم يساوي ٥ كيلو بالباوند` as `5 kg to lb`, which the calculator reads. `None` when a word of it isn't known.
fn in_english(text: &str) -> Option<String> {
    const UNITS: &[(&str, &str)] = &[
        ("كيلومتر", "km"), ("كيلو متر", "km"), ("متر", "m"), ("سم", "cm"), ("سنتيمتر", "cm"), ("سنتمتر", "cm"), ("ملم", "mm"), ("مليمتر", "mm"), ("ميل", "mi"),
        ("قدم", "ft"), ("بوصه", "in"), ("انش", "in"), ("ياردة", "yd"), ("كيلو", "kg"), ("كيلوغرام", "kg"), ("كيلوجرام", "kg"), ("كجم", "kg"), ("كغم", "kg"), ("كغ", "kg"),
        ("غرام", "g"), ("جرام", "g"), ("جم", "g"), ("غم", "g"), ("رطل", "lb"), ("باوند", "lb"), ("اونصه", "oz"), ("طن", "t"), ("لتر", "L"), ("مل", "ml"), ("جالون", "gal"),
        ("غالون", "gal"), ("مئويه", "c"), ("ميويه", "c"), ("سيليزيه", "c"), ("فهرنهايت", "f"), ("ساعه", "h"), ("ساعات", "h"), ("دقيقه", "min"), ("دقايق", "min"), ("ثانيه", "s"),
        ("ثواني", "s"), ("يوم", "days"), ("ايام", "days"), ("اسبوع", "weeks"), ("اسابيع", "weeks"), ("شهر", "months"), ("سنه", "years"), ("هكتار", "ha"), ("فدان", "acres"),
        ("ميغابايت", "MB"), ("ميجابايت", "MB"), ("غيغابايت", "GB"), ("جيجابايت", "GB"), ("تيرابايت", "TB"),
    ];
    let folded = words::fold(text);
    if !folded.contains(|c: char| c.is_ascii_digit()) || !folded.contains(words_arabic) {
        return None;
    }
    let unit = |word: &str| UNITS.iter().find(|(name, _)| words::fold(name) == word).map(|u| u.1);
    let mut out: Vec<String> = vec![];
    let mut number = false;
    for word in folded.trim_end_matches(['?', '؟', '=']).split_whitespace() {
        let was_number = std::mem::take(&mut number);
        if !word.contains(words_arabic) {
            number = word.ends_with(|c: char| c.is_ascii_digit());
            out.push(word.to_string());
            continue;
        }
        let known = match word {
            // After a number it is kilometres, elsewhere "how many".
            "كم" if was_number => Some("km"),
            "كم" if out.is_empty() => continue,
            "كم" | "الي" | "ل" | "ب" | "في" => Some("to"),
            "يساوي" | "تساوي" | "احسب" | "حول" | "تحويل" | "حاصل" | "ناتج" | "درجه" => continue,
            "زايد" => Some("+"),
            "ناقص" => Some("-"),
            "ضرب" => Some("*"),
            "تقسيم" => Some("/"),
            word => unit(word).or_else(|| unit(word.strip_prefix("ال")?)),
        };
        if let Some(known) = known {
            out.push(known.into());
            continue;
        }
        // `بالميل`, `للكيلو`
        let rest = ["بال", "لل", "ب", "ل"].iter().find_map(|l| unit(word.strip_prefix(l)?))?;
        out.push(format!("to {rest}"));
    }
    Some(out.join(" ").replace("to to", "to"))
}

fn words_arabic(c: char) -> bool {
    ('\u{600}'..='\u{6ff}').contains(&c)
}

/// What kind of sentence would answer.
#[derive(Clone, Copy, PartialEq)]
enum Asks {
    What,
    When,
    Where,
    Number,
    How,
}

fn asks(query: &Query) -> Option<Asks> {
    let text = format!(" {} ", query.exact_words().join(" "));
    let has = |cues: &str| cues.split('|').any(|c| text.contains(&format!(" {c} ")));
    if has("how many|how much|how old|how tall|how high|how long|how far|population|عدد سكان|كم عدد|كم عمر|كم طول|كم يبلغ|كم تبلغ|مساحه") {
        Some(Asks::Number)
    } else if has("when|what year|what date|متي|في اي سنه|في اي عام") {
        Some(Asks::When)
    } else if has("where is|where are|where|اين|وين|اين تقع|اين يقع") {
        Some(Asks::Where)
    } else if query.wants(Want::HowTo) && has("how to|how do i|how do you|how can i|how|كيف|كيفيه|طريقه|شلون") {
        Some(Asks::How)
    } else if has("what is|what are|whats|who is|who was|who|what|define|meaning of|ما هو|ما هي|ماهو|ماهي|من هو|من هي|شنو|معني|تعريف") || query.wants(Want::Definition) {
        Some(Asks::What)
    } else {
        query.text.trim_end().ends_with(['?', '؟']).then_some(Asks::What)
    }
}

/// A sentence or two from one of the best pages that really answer the question.
pub fn passage(query: &Query, sought: &Sought, top: &[&Item]) -> Option<Answer> {
    let asks = asks(query)?;
    let strong: Vec<usize> = sought.strong().map(|(n, _)| n).collect();
    let mut best: Option<(f64, String, &Item)> = None;
    let mut offer = |sure: f64, text: String, item| {
        if text.chars().count() >= 25 && best.as_ref().is_none_or(|b| sure > b.0) {
            best = Some((sure, text, item));
        }
    };
    for (place, item) in top.iter().copied().enumerate().filter(|(_, i)| i.covers > 0.75) {
        let behind = place as f64 * 0.07;
        let all_in = |text: &str| {
            let hits = sought.hits(&words::split(text));
            strong.iter().all(|n| hits.iter().any(|h| h.clause == *n))
        };
        // The page asks the same itself and answers below.
        for (head, below) in sections(&item.text) {
            if all_in(head) && (is_question(head) || asks == Asks::How) && others(head, sought) < strong.len().min(2) {
                offer(0.95 - behind, beginning(below), item);
            }
        }
        // The page is about exactly this, and its first sentence says what it is.
        let whole = part(item, Factor::Whole) > 0.9;
        let lines = sentences(&item.text);
        if whole && asks == Asks::What && item.is_it(sought) {
            let first = lines.iter().map(|r| &item.text[r.clone()]).find(|s| s.chars().count() > 30);
            if let Some(first) = first
                && sought.hits(&words::split(first)).iter().any(|h| h.at < 6 && strong.contains(&h.clause))
            {
                let from = first.as_ptr() as usize - item.text.as_ptr() as usize;
                offer(0.9 - behind, beginning(&item.text[from..]), item);
            }
        }
        if matches!(asks, Asks::When | Asks::Where | Asks::Number) {
            for (n, range) in lines.iter().enumerate().take(120) {
                let text = &item.text[range.clone()];
                if text.chars().count() > LONG || !answers(text, asks) {
                    continue;
                }
                // On a page about the thing itself a sentence may say "it".
                if all_in(text) || whole && strong.len() > 1 && near_all(text, sought, &strong) {
                    offer(0.8 - behind - n as f64 * 0.002, text.to_string(), item);
                }
            }
        }
    }
    let (_, text, item) = best.filter(|b| b.0 > 0.6)?;
    Some(Answer { asked: query.text.clone(), ..taken(item, &text, sought) })
}

/// How many words of a heading nobody asked for: `Kuwait history` is another question than `Kuwait`.
fn others(head: &str, sought: &Sought) -> usize {
    let split = words::split(head);
    let hits = sought.hits(&split);
    split.iter().enumerate().filter(|(n, w)| !words::is_small(&w.exact) && !hits.iter().any(|h| (h.at..h.at + h.long).contains(n))).count()
}

/// All but one of the things asked for.
fn near_all(text: &str, sought: &Sought, strong: &[usize]) -> bool {
    let hits = sought.hits(&words::split(text));
    strong.iter().filter(|n| hits.iter().any(|h| h.clause == **n)).count() + 1 >= strong.len()
}

fn answers(text: &str, asks: Asks) -> bool {
    let words = words::split(text);
    let has = |list: &[&str]| words.iter().any(|w| list.contains(&w.exact.as_str()));
    match asks {
        Asks::When => words.iter().any(|w| w.exact.len() == 4 && w.exact.parse::<u32>().is_ok_and(|y| (1000..2200).contains(&y))),
        Asks::Where => has(&["located", "lies", "situated", "capital", "coast", "north", "south", "east", "west", "city", "يقع", "تقع", "شمال", "جنوب", "شرق", "غرب", "ساحل", "مدينه", "عاصمه"]),
        Asks::Number => words.iter().any(|w| w.exact.starts_with(|c: char| c.is_ascii_digit())),
        _ => false,
    }
}

fn taken(item: &Item, text: &str, sought: &Sought) -> Answer {
    Answer {
        kind: "passage".into(),
        text: marked(text, sought),
        url: item.entry.url.clone(),
        shown: show(&item.entry.url),
        title: item.entry.title.clone(),
        source: OWN.into(),
        date: item.entry.date,
        ..Answer::default()
    }
}

fn part(item: &Item, factor: Factor) -> f64 {
    item.parts.iter().find(|p| p.0 == factor).map_or(0.0, |p| p.1 / factor.weight())
}

/// Every heading with the text below it.
fn sections(text: &str) -> Vec<(&str, &str)> {
    let mut out: Vec<(&str, &str)> = vec![];
    let mut at = 0;
    let mut head: Option<(&str, usize)> = None;
    for line in text.split_inclusive('\n') {
        if let Some(title) = line.strip_prefix("# ") {
            if let Some((old, from)) = head {
                out.push((old, text[from..at].trim()));
            }
            head = Some((title.trim(), at + line.len()));
        }
        at += line.len();
    }
    out.extend(head.map(|(old, from)| (old, text[from..].trim())));
    out
}

/// The first sentences that fit, without the next heading.
fn beginning(text: &str) -> String {
    let text = text.split("\n# ").next().unwrap_or_default();
    let mut end = 0;
    for range in sentences(text) {
        if end > 0 && text[..range.end].chars().count() > LONG {
            break;
        }
        end = range.end;
    }
    let whole = text[..end].split_whitespace().collect::<Vec<_>>().join(" ");
    // A first sentence without an end is no answer.
    if whole.chars().count() > 2 * LONG { String::new() } else { whole }
}

/// The card about the thing that was asked for, when the best page is the page of exactly that.
pub fn about(item: &Item) -> Option<About> {
    let entry = &item.entry;
    (!entry.short.is_empty() && part(item, Factor::Whole) > 0.95).then(|| About {
        title: entry.title.clone(),
        short: entry.short.clone(),
        text: beginning(&item.text),
        picture: entry.picture.clone(),
        facts: entry.facts.clone(),
        website: entry.website.clone(),
        place: entry.place.clone(),
        url: entry.url.clone(),
        source: OWN.into(),
    })
}

/// Questions that the pages found ask and answer themselves.
pub fn questions(sought: &Sought, items: &[Item]) -> Vec<Question> {
    let mut out: Vec<Question> = vec![];
    for item in items.iter().take(25) {
        let asked = sections(&item.text).into_iter().filter(|(head, _)| is_question(head) && head.chars().count() <= 120);
        let fits = asked.filter(|(head, _)| {
            let hits = sought.hits(&words::split(head));
            hits.iter().any(|h| sought.clauses.get(h.clause).is_some_and(|c| !c.weak))
        });
        for (head, below) in fits.take(2) {
            let (text, key) = (beginning(below), words::key(head));
            if text.chars().count() >= 25 && !out.iter().any(|q| words::key(&q.question) == key) {
                let answer = Answer { asked: head.into(), text: vec![Words { text: text.clone(), hit: false }], ..taken(item, &text, sought) };
                out.push(Question { question: head.into(), answer });
            }
        }
        if out.len() >= 6 {
            break;
        }
    }
    out.truncate(6);
    out
}

/// Searches close to this one: what begins like it, then short names of pages that were found further down.
pub fn related(reader: &Reader, query: &Query, sought: &Sought, items: &[Item]) -> Result<Vec<String>, Trouble> {
    let asked = words::key(&query.plain);
    if asked.is_empty() {
        return Ok(vec![]);
    }
    let begins = reader.hints(&asked, 12)?.into_iter().map(|h| h.0);
    let names = items.iter().skip(5).take(40).filter(|i| i.entry.standing >= 0.2).map(|i| crate::index::bare_title(&i.entry.title, &i.entry.site, &i.entry.host).to_string());
    let mut seen: HashSet<String> = [asked].into();
    let fits = |text: &String| {
        let split = words::split(text);
        let hits = sought.hits(&split);
        let strong = sought.strong().filter(|(n, _)| hits.iter().any(|h| h.clause == *n)).count();
        split.len() <= 7 && strong > 0 && strong * 2 >= sought.strong().count()
    };
    Ok(begins.chain(names).filter(fits).filter(|t| seen.insert(words::key(t))).take(8).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{index::Entry, rank::Scene, rules::Rules, understand};
    use vanta_core::api::search::{Search, SearchKind};

    fn worked(text: &str, arabic: bool) -> Vec<String> {
        let query = understand::read(&Search { text: text.into(), ..Default::default() });
        worked_out(&query, 1_704_067_200_000.0, arabic).into_iter().map(|a| format!("{}: {}", a.kind, a.text[0].text)).collect()
    }

    #[test]
    fn sums_units_and_time_in_both_languages() {
        for (asked, is) in [
            ("15% of 80", "sum: 12"),
            ("10 km to miles", "units: ≈ 6.21371192237 mi"),
            ("كم يساوي ٥ كيلو بالباوند", "units: ≈ 11.0231131092 lb"),
            ("100 كم كم ميل", "units: ≈ 62.1371192237 mi"),
            ("3 ساعات بالدقايق؟", "units: 180 min"),
            ("40 درجة مئوية الى فهرنهايت", "units: 104 °F"),
            ("٢٥ ضرب ٤", "sum: 100"),
            ("time in London", "time: 00:00 · Monday 1/1/2024 · UTC+00:00"),
            ("what time is it in kuwait", "time: 03:00 · Monday 1/1/2024 · UTC+03:00"),
        ] {
            assert_eq!(worked(asked, false), [is], "{asked}");
        }
        assert_eq!(worked("الساعة في الكويت", true), ["time: 03:00 · الاثنين 1/1/2024 · UTC+03:00"]);
        for none in ["otters", "مطاعم 2024", "time in russia", "time travel", "windows 11", "سعر ايفون 15", ""] {
            assert_eq!(worked(none, false), Vec::<String>::new(), "{none}");
        }
    }

    fn answer(asked: &str, title: &str, text: &str) -> Option<String> {
        let query = understand::read(&Search { text: asked.into(), ..Default::default() });
        let sought = Sought::new(&query, None);
        let entry = Entry { url: "https://a.org/x".into(), title: title.into(), ..Default::default() };
        let mut item = Item::new(entry, text.into(), OWN.into(), None);
        let rules = Rules::default();
        item.judge(&Scene { query: &query, sought: &sought, kind: SearchKind::Web, region: None, origin: None, now: 0.0, rules: &rules }, true);
        let answer = passage(&query, &sought, &[&item])?;
        assert_eq!((answer.kind.as_str(), answer.url.as_str()), ("passage", "https://a.org/x"));
        let said: String = answer.text.iter().map(|w| w.text.as_str()).collect();
        assert!(said.split(". ").all(|s| text.contains(s.trim_end_matches('.'))), "word for word: {said}");
        Some(said)
    }

    const KUWAIT: &str = "Kuwait is a country in Western Asia. It lies at the top of the Persian Gulf. It has many islands.\n# History\n\
        Kuwait became independent from Britain in 1961. The oil fields were found earlier.\n# Population\nThe population of Kuwait was 4,913,271 in 2023.\n\
        # How to renew a passport in Kuwait\nSign in to the Sahel app and choose renewal. Pay the fee.";

    #[test]
    fn a_sentence_answers_only_when_it_really_does() {
        for (asked, says) in [
            ("what is kuwait", Some("Kuwait is a country in Western Asia. It lies at the top of the Persian Gulf.")),
            ("when did kuwait become independent", Some("Kuwait became independent from Britain in 1961.")),
            ("population of kuwait", Some("The population of Kuwait was 4,913,271 in 2023.")),
            ("how to renew passport kuwait", Some("Sign in to the Sahel app and choose renewal.")),
            ("when did kuwait win the cup", None),
            ("what is oman", None),
            ("kuwait", None),
            ("why is the sea blue", None),
        ] {
            let said = answer(asked, "Kuwait", KUWAIT);
            assert_eq!(said.is_some(), says.is_some(), "{asked}: {said:?}");
            let said = said.unwrap_or_default();
            assert!(said.starts_with(says.unwrap_or_default()), "{asked}: {said}");
        }
        assert_eq!(answer("what is git", "git-am", "git-am applies a series of patches from a mailbox to the tree."), None);
        let arabic = "الكويت هي دولة عربية تقع في غرب آسيا. عاصمتها مدينة الكويت.";
        assert!(answer("ما هي الكويت", "الكويت", arabic).unwrap().starts_with("الكويت هي دولة"));
        assert!(answer("أين تقع الكويت", "الكويت", arabic).unwrap().contains("تقع في غرب آسيا"));
    }

    #[test]
    fn questions_come_from_headings_that_ask() {
        let query = understand::read(&Search { text: "kuwait passport".into(), ..Default::default() });
        let sought = Sought::new(&query, None);
        let item = Item::new(Entry { url: "https://a.org".into(), ..Default::default() }, KUWAIT.into(), OWN.into(), None);
        let found = questions(&sought, &[item]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].question, "How to renew a passport in Kuwait");
        assert!(found[0].answer.text[0].text.starts_with("Sign in"));
    }
}

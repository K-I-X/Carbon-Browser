//! Asks every source that may be on a few real questions, as the browser would. Samples can't show that a source has changed.
use super::{lock, now};
use std::{
    collections::HashMap,
    sync::{Mutex, atomic::AtomicBool},
    thread,
    time::{Duration, Instant},
};
use vanta_core::api::{
    Id,
    search::{Search, SearchKind},
};
use vanta_search::{
    run::converse,
    source::{Ask, Fetch, Reply, Request},
    sources::{self, CHANGED, net::Client},
    understand,
};

/// What an answer to a question must have.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Has {
    Results,
    /// A short answer.
    Answer,
    Card,
    /// What is told about one thing, with a picture whose author and licence are known.
    About,
}

const QUESTIONS: &[(&str, SearchKind, &str, Has)] = &[
    ("wikipedia", SearchKind::Web, "kuwait", Has::About),
    ("wikipedia", SearchKind::Web, "أبراج الكويت", Has::Results),
    ("wikidata", SearchKind::Web, "population of kuwait", Has::Answer),
    ("wikidata", SearchKind::Web, "عاصمة الكويت", Has::Answer),
    ("wikidata", SearchKind::Web, "japan", Has::Card),
    ("wiktionary", SearchKind::Web, "define serendipity", Has::Card),
    ("wiktionary", SearchKind::Web, "معنى كلمة قلم", Has::Card),
    ("commons", SearchKind::Images, "kuwait towers", Has::Results),
    ("commons", SearchKind::Videos, "falcon", Has::Results),
    ("globalvoices", SearchKind::News, "kuwait", Has::Results),
    ("globalvoices", SearchKind::News, "أخبار الكويت", Has::Results),
    ("hackernews", SearchKind::Discussions, "rust compiler", Has::Results),
    ("hackernews", SearchKind::Discussions, "kuwait", Has::Results),
    ("github", SearchKind::Web, "github pdf reader", Has::Results),
    ("github", SearchKind::Web, "github kuwait", Has::Results),
    ("npm", SearchKind::Web, "npm left pad", Has::Results),
    ("npm", SearchKind::Web, "npm kuwait", Has::Results),
    ("weather", SearchKind::Web, "weather kuwait", Has::Card),
    ("weather", SearchKind::Web, "weather in bergen", Has::Card),
    ("frankfurter", SearchKind::Web, "100 kwd to usd", Has::Card),
    ("frankfurter", SearchKind::Web, "سعر الدولار اليوم", Has::Card),
    ("exchange-api", SearchKind::Web, "bitcoin price", Has::Card),
    ("exchange-api", SearchKind::Web, "سعر الإيثيريوم", Has::Card),
];

/// Keeps what came last, so that a change can be seen in the log.
struct Seen {
    client: Client,
    last: Mutex<String>,
}

impl Fetch for Seen {
    fn fetch(&self, source: &Id, request: &Request, stop: &AtomicBool) -> Result<Vec<u8>, String> {
        lock(&self.last).clear();
        // Nobody waits for this check, so Wikimedia's servers may put it off when they are behind.
        let lag = if request.url.contains(".org/w/api.php?") { "&maxlag=5" } else { "" };
        let answer = self.client.fetch(source, &Request { url: format!("{}{lag}", request.url), ..request.clone() }, stop)?;
        *lock(&self.last) = String::from_utf8_lossy(&answer).chars().take(1500).collect();
        Ok(answer)
    }
}

#[derive(Debug, PartialEq)]
enum Verdict {
    /// What came, in a few words.
    Good(String),
    /// It is down, busy or doesn't want us. That passes.
    Down(String),
    /// It answers in another way than it is read here.
    Changed(String),
}

fn judge(came: Result<Reply, String>, wanted: Has) -> Verdict {
    let reply = match came {
        Ok(reply) => reply,
        // What the address or the question looks like has changed there.
        Err(why) if why == CHANGED || why.starts_with("It has nothing at") || ["(400)", "(405)", "(422)"].iter().any(|s| why.contains(s)) => return Verdict::Changed(why),
        Err(why) => return Verdict::Down(why),
    };
    let first = |text: Option<String>| text.unwrap_or_default().chars().take(90).collect::<String>();
    let good = match wanted {
        Has::Results if !reply.items.is_empty() => format!("{} results, first: {}", reply.items.len(), first(reply.items[0].title.first().map(|p| p.text.clone()))),
        Has::Answer if !reply.answers.is_empty() => format!("{}: {}", reply.answers[0].asked, first(reply.answers[0].text.first().map(|p| p.text.clone()))),
        Has::Card if !reply.cards.is_empty() => format!("{}, {}: {}", reply.cards[0].kind, reply.cards[0].title, first(Some(reply.cards[0].data.to_string()))),
        Has::About => match &reply.about {
            Some(about) if about.picture.as_ref().is_some_and(|p| !p.licence.is_empty()) && !about.text.is_empty() => format!("{}: {}", about.title, first(Some(about.text.clone()))),
            _ => return Verdict::Changed("What it tells about one thing, or the picture's licence, is missing.".into()),
        },
        _ => return Verdict::Changed("What was asked for isn't in its answer.".into()),
    };
    Verdict::Good(good)
}

/// An error when a source has changed. One that is down is only told.
pub fn run() -> Result<(), String> {
    let client = Seen { client: Client::new(), last: Mutex::default() };
    let sources: HashMap<String, _> = sources::all(&sources::Setup::default()).into_iter().filter(|s| s.about().needs.is_none()).map(|s| (s.about().id, s)).collect();
    let mut changed = 0;
    let mut tell = |id: &str, question: &str, ms: u128, verdict: Verdict| match verdict {
        // No line begins with words from outside: GitHub obeys lines that begin with `::`.
        Verdict::Good(came) => println!("{id:<13} {ms:>5} ms  {question} -> {}", came.replace(char::is_control, " ")),
        Verdict::Down(why) => println!("::warning title={id}::{question}: {why} ({ms} ms)"),
        Verdict::Changed(why) => {
            changed += 1;
            println!("::error title={id}::{question}: {why} ({ms} ms)");
            println!("{id:<13} sent: {}", lock(&client.last).replace(char::is_control, " "));
        }
    };
    for &(id, kind, text, wanted) in QUESTIONS {
        let source = sources.get(id).ok_or_else(|| format!("{id} isn't a source that is on."))?;
        let search = Search { text: text.into(), kind, region: Some("KW".into()), ..Default::default() };
        let query = understand::read(&search);
        let ask = Ask { search: &search, query: &query, goggles: &[], now: now() };
        let (id_, stop) = (id.to_string(), AtomicBool::new(false));
        let begun = Instant::now();
        let once = || {
            let first = source.ask(&ask, &[]);
            if first.is_empty() { Err(CHANGED.into()) } else { converse(source.as_ref(), &client, &ask, &id_, first, &stop) }
        };
        let mut came = once();
        // Global Voices wants ten seconds between two questions, which is longer than a search waits. And who is busy may be free soon.
        for _ in 0..3 {
            if !came.as_ref().is_err_and(|why| why.starts_with("It was asked often just now") || why == "It is too busy right now.") {
                break;
            }
            thread::sleep(Duration::from_secs(10));
            came = once();
        }
        tell(id, text, begun.elapsed().as_millis(), judge(came, wanted));
    }
    // What is being typed, for those who have switched that on.
    if let Some((source, request)) = sources.get("wikipedia").and_then(|s| Some((s, s.suggest("kuwa", None)?))) {
        let begun = Instant::now();
        let verdict = match client.fetch(&"wikipedia".to_string(), &request, &AtomicBool::new(false)).map(|a| source.suggestions(&a)) {
            Ok(list) if list.is_empty() => Verdict::Changed("It suggests nothing.".into()),
            Ok(list) => Verdict::Good(list.join("; ")),
            Err(why) => judge(Err(why), Has::Results),
        };
        tell("wikipedia", "kuwa…", begun.elapsed().as_millis(), verdict);
    }
    if changed > 0 { Err(format!("{changed} answers weren't as they are read here.")) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn down_passes_and_changed_does_not() {
        let bad = |why: &str| judge(Err(why.into()), Has::Results);
        for why in ["It took too long to answer.", "It didn't let us in.", "It answered with an error (503).", "It is asked too often right now."] {
            assert_eq!(bad(why), Verdict::Down(why.into()));
        }
        for why in [CHANGED, "It has nothing at this address any more.", "It answered with an error (400)."] {
            assert_eq!(bad(why), Verdict::Changed(why.into()));
        }
        // An empty list for a question that has answers is a change too: entries that can't be read are left out.
        for has in [Has::Results, Has::Answer, Has::Card, Has::About] {
            assert!(matches!(judge(Ok(Reply::default()), has), Verdict::Changed(_)), "{has:?}");
        }
        let card = vanta_core::api::search::Card { kind: "weather".into(), title: "Sample".into(), data: serde_json::json!({"now": 1}), ..Default::default() };
        assert_eq!(judge(Ok(Reply { cards: vec![card], ..Default::default() }), Has::Card), Verdict::Good("weather, Sample: {\"now\":1}".into()));
    }

    #[test]
    fn every_source_that_is_on_is_asked_twice() {
        for about in sources::all(&sources::Setup::default()).iter().map(|s| s.about()).filter(|a| a.needs.is_none()) {
            assert!(QUESTIONS.iter().filter(|q| q.0 == about.id).count() >= 2, "{}", about.id);
        }
        // And each has something to ask.
        for &(id, kind, text, _) in QUESTIONS {
            let search = Search { text: text.into(), kind, region: Some("KW".into()), ..Default::default() };
            let query = understand::read(&search);
            let source = sources::all(&sources::Setup::default()).into_iter().find(|s| s.about().id == id).unwrap();
            assert_eq!(source.ask(&Ask { search: &search, query: &query, goggles: &[], now: now() }, &[]).len(), 1, "{id}: {text}");
        }
    }
}

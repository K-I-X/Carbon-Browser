//! Builds and checks VANTA's index, and can serve it. How it works: `docs/SEARCH.md`.
mod build;
mod commons;
mod fetch;
mod git;
mod keep;
mod kept;
mod list;
mod marks;
mod osm;
mod overture;
mod serve;
mod visited;
mod wiki;
mod wikidata;

use std::{path::PathBuf, process::ExitCode, sync::atomic::AtomicBool, time::Instant};
use vanta_core::api::{
    Id,
    search::{Results, Search, SearchKind, Words},
};
use vanta_search::{
    index::Reader,
    run::{Engine, You},
    source::{Fetch, Request},
};

const HELP: &str = "vanta-index build [--work <folder>] [--out <file>] [--only <id,id>] [--again <id,id>] [--minutes <n>]
            renews the collections that are due and writes the index
vanta-index about <file>             what is in an index
vanta-index ask <file> <words>       what an index answers; `-` reads one question from each line of the input
vanta-index remove <address>         keeps an address out from the next build on, with everything below it
vanta-index serve                    the results page on this computer, or the service that keeps the keys
vanta-index live                     asks the outside sources a few real questions, and fails when one has changed";

fn main() -> ExitCode {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let (words, options) = options(&all);
    let option = |name: &str| options.iter().find(|(n, _)| n == name).map(|(_, v)| v.clone());
    let ids = |name: &str| option(name).map_or_else(Vec::new, |v| v.split(',').filter(|i| !i.is_empty()).map(str::to_string).collect());
    let done = match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["build"] => {
            let folder = PathBuf::from(option("work").unwrap_or_else(|| "index-work".into()));
            build::build(&build::Wish {
                out: option("out").map_or_else(|| folder.join("vanta-index.db"), PathBuf::from),
                folder,
                only: ids("only"),
                again: ids("again"),
                minutes: option("minutes").and_then(|m| m.parse().ok()).unwrap_or(40),
            })
        }
        ["about", file] => about(file),
        ["ask", file, ref question @ ..] if !question.is_empty() => ask(file, &question.join(" ")),
        ["remove", address] => remove(address),
        ["serve", ..] => serve::run(all.iter().skip(1).cloned()),
        ["live"] => serve::live::run(),
        _ => Err(HELP.into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// `--name value` anywhere, and the rest.
fn options(all: &[String]) -> (Vec<String>, Vec<(String, String)>) {
    let (mut words, mut options) = (vec![], vec![]);
    let mut all = all.iter();
    while let Some(word) = all.next() {
        match word.strip_prefix("--") {
            Some(name) if !name.is_empty() => options.push((name.to_string(), all.next().cloned().unwrap_or_default())),
            _ => words.push(word.clone()),
        }
    }
    (words, options)
}

fn about(file: &str) -> Result<(), String> {
    let holds = Reader::open(file.as_ref()).and_then(|r| r.holds()).map_err(|e| e.0)?;
    let day = |ms: f64| jiff::Timestamp::from_millisecond(ms as i64).map_or_else(|_| "?".into(), |t| t.strftime("%Y-%m-%d").to_string());
    let size = std::fs::metadata(file).map_err(|e| e.to_string())?.len() as f64 / 1e6;
    println!("{} documents from {} sites, {size:.1} MB, built {}, fetched between {} and {}", holds.documents, holds.sites, day(holds.built), day(holds.oldest), day(holds.newest));
    let languages: Vec<String> = holds.languages.iter().take(12).map(|(l, n)| format!("{} {n}", if l.is_empty() { "unknown" } else { l })).collect();
    println!("Languages: {}", languages.join(", "));
    for c in &holds.collections {
        println!("{:>8}  {} ({}; {})", c.documents, c.name, c.licence, c.credit);
    }
    Ok(())
}

/// Asks only this computer.
struct Nobody;
impl Fetch for Nobody {
    fn fetch(&self, _: &Id, _: &Request, _: &AtomicBool) -> Result<Vec<u8>, String> {
        Err("Nothing is sent from here.".into())
    }
}

fn ask(file: &str, question: &str) -> Result<(), String> {
    let engine = Engine::new(Some(file.as_ref()), vec![], std::sync::Arc::new(Nobody));
    engine.read(|_| ()).ok_or("There is no index.")??;
    let questions = if question == "-" { std::io::read_to_string(std::io::stdin()).map_err(|e| e.to_string())? } else { question.to_string() };
    for question in questions.lines().map(str::trim).filter(|q| !q.is_empty() && !q.starts_with('#')) {
        // `maps: pharmacy salmiya` asks another view than the web's.
        let kinds = [("images: ", SearchKind::Images), ("videos: ", SearchKind::Videos), ("maps: ", SearchKind::Maps)];
        let (kind, text) = kinds.iter().find_map(|(name, kind)| Some((*kind, question.strip_prefix(name)?))).unwrap_or((SearchKind::Web, question));
        let begun = Instant::now();
        let search = Search { text: text.into(), kind, region: Some("KW".into()), ..Default::default() };
        let results = engine.at_once(search, You::default());
        show(question, &results, begun.elapsed().as_millis());
    }
    Ok(())
}

fn show(question: &str, results: &Results, ms: u128) {
    let text = |words: &[Words]| words.iter().map(|w| w.text.as_str()).collect::<String>();
    let short = |text: String| text.chars().take(150).collect::<String>().replace('\n', " ");
    println!("\n? {question}   [{ms} ms]");
    if let Some(spelling) = &results.spelling {
        println!("  spelling: {spelling}{}", if results.corrected { " (used)" } else { "" });
    }
    for answer in results.answers.iter().take(2) {
        println!("  = {} <{}>", short(text(&answer.text)), answer.url);
    }
    if let Some(about) = &results.about {
        println!("  about: {} ({}) {}", about.title, about.short, about.website);
    }
    for (n, item) in results.items.iter().take(5).enumerate() {
        println!("  {}. {} <{}>", n + 1, short(text(&item.title)), item.url);
        println!("       {}", short(text(&item.snippet)));
    }
    for group in &results.groups {
        println!("  {:?}: {}", group.kind, group.items.iter().take(4).map(|i| text(&i.title)).collect::<Vec<_>>().join(" | "));
    }
    if results.items.is_empty() {
        println!("  nothing");
    }
}

/// Adds a line to the list that is part of the repository; the next build applies it.
fn remove(address: &str) -> Result<(), String> {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/removed.txt");
    let line = vanta_core::address::page_key(address.trim());
    if !line.split('/').next().unwrap_or_default().contains('.') || line.contains(char::is_whitespace) {
        return Err(format!("{address} is no address"));
    }
    let list = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    if keep::is_removed(&list, &format!("https://{line}")) {
        println!("It is out already.");
        return Ok(());
    }
    std::fs::write(file, format!("{}\n{line}\n", list.trim_end())).map_err(|e| format!("{file}: {e}"))?;
    println!("{line} stays out from the next build on. Commit removed.txt and start the workflow to renew the index.");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn options_can_stand_anywhere() {
        let all: Vec<String> = ["build", "--work", "w", "--only", "a,b"].map(String::from).to_vec();
        assert_eq!(super::options(&all), (vec!["build".to_string()], vec![("work".to_string(), "w".to_string()), ("only".into(), "a,b".into())]));
    }
}

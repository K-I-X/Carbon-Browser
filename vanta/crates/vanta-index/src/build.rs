//! Builds the index in steps. Each collection keeps what it found in a file of its own (`parts/<id>.jsonl`), so a run that was
//! cut off, or a source that doesn't answer, costs only that one step. Then the last index is brought up to date from the parts.
use crate::{
    commons, git, keep,
    list::{self, Collected, From, Last, Recipe, State, Work},
    osm, visited, wiki, wikidata,
};
use std::{
    collections::{BTreeMap, HashMap},
    io::{BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use vanta_core::{address::page_key, api::Millis};
use vanta_search::index::{Added, Collection, Document, Writer};

/// What an index may weigh when it is done.
const MOST_MEGABYTES: u64 = 250;
const DAY: f64 = 86_400_000.0;

pub struct Wish {
    pub folder: PathBuf,
    pub out: PathBuf,
    /// Only these collections are looked at; all others keep what they have.
    pub only: Vec<String>,
    /// Also when they aren't due.
    pub again: Vec<String>,
    pub minutes: u64,
}

pub fn build(wish: &Wish) -> Result<(), String> {
    let recipes = list::read()?;
    if let Some(name) = wish.only.iter().chain(&wish.again).find(|n| !recipes.iter().any(|r| r.id == **n)) {
        return Err(format!("There is no collection {name}"));
    }
    let parts = wish.folder.join("parts");
    std::fs::create_dir_all(&parts).map_err(|e| format!("{}: {e}", parts.display()))?;
    let state_file = wish.folder.join("state.json");
    let mut state: State = std::fs::read(&state_file).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default();
    let now = jiff::Timestamp::now().as_millisecond() as Millis;
    let work = Work { folder: wish.folder.clone(), now, until: Instant::now() + Duration::from_secs(wish.minutes * 60) };

    for recipe in recipes.iter().filter(|r| wish.only.is_empty() || wish.only.contains(&r.id)) {
        let part = parts.join(format!("{}.jsonl", recipe.id));
        let last = state.entry(recipe.id.clone()).or_default();
        let code = vanta_hash(&format!("{recipe:?}{}", recipe.from.code()));
        let changed = last.recipe != code || wish.again.contains(&recipe.id) || !part.exists();
        // Half a day less, or a weekly run that starts some minutes early would skip a week.
        if !changed && last.trouble.is_none() && now - last.at < (recipe.every - 0.5) * DAY {
            continue;
        }
        if work.is_over() {
            println!("{}: no time left, next run", recipe.id);
            last.trouble.get_or_insert_with(|| "no time was left".into());
            continue;
        }
        let begun = Instant::now();
        println!("{} …", recipe.id);
        let mark = if changed { "" } else { last.mark.as_str() };
        match collect(recipe, mark, &part, &work) {
            Ok(Some(Collected { documents, mark, left })) => {
                save(&part, &documents)?;
                println!("{}: {} documents in {} s{}", recipe.id, documents.len(), begun.elapsed().as_secs(), left.as_ref().map_or(String::new(), |l| format!("; {l}")));
                *last = Last { at: now, mark, recipe: code, documents: documents.len(), trouble: left };
            }
            Ok(None) => {
                println!("{}: nothing changed", recipe.id);
                last.at = now;
                last.trouble = None;
            }
            Err(e) => {
                println!("{}: {e}. What it had stays.", recipe.id);
                last.trouble = Some(e);
            }
        }
        // After every step, so that a run that is cut off goes on from here.
        let text = serde_json::to_vec_pretty(&state).map_err(|e| e.to_string())?;
        std::fs::write(&state_file, text).map_err(|e| format!("{}: {e}", state_file.display()))?;
    }
    write(&recipes, &state, &parts, &wish.out, now)
}

fn collect(recipe: &Recipe, mark: &str, part: &Path, work: &Work) -> Result<Option<Collected>, String> {
    match &recipe.from {
        From::Git(git) => git::collect(recipe, git, mark, work),
        From::Visited(visited) => visited::collect(recipe, visited, load(part)?, work).map(Some),
        From::Wiki(wiki) => wiki::collect(recipe, wiki, load(part)?, work).map(Some),
        From::Osm(osm) => osm::collect(recipe, osm, mark, work),
        From::Wikidata(wikidata) => wikidata::collect(recipe, wikidata, work).map(Some),
        From::Commons(commons) => {
            let mut articles = vec![];
            for id in &commons.of {
                articles.extend(load(&part.with_file_name(format!("{id}.jsonl")))?);
            }
            commons::collect(recipe, commons, load(part)?, &articles, work).map(Some)
        }
    }
}

/// A number for a text, the same in every run.
fn vanta_hash(text: &str) -> i64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)) as i64
}

fn save(part: &Path, documents: &[Document]) -> Result<(), String> {
    let new = part.with_extension("new");
    let wrong = |e: std::io::Error| format!("{}: {e}", part.display());
    let mut file = BufWriter::new(std::fs::File::create(&new).map_err(wrong)?);
    for document in documents {
        serde_json::to_writer(&mut file, document).map_err(|e| e.to_string())?;
        file.write_all(b"\n").map_err(wrong)?;
    }
    file.into_inner().map_err(|e| e.to_string())?.sync_all().map_err(wrong)?;
    std::fs::rename(&new, part).map_err(wrong)
}

fn load(part: &Path) -> Result<Vec<Document>, String> {
    let Ok(file) = std::fs::File::open(part) else { return Ok(vec![]) };
    BufReader::new(file).lines().map(|line| serde_json::from_str(&line.map_err(|e| e.to_string())?).map_err(|e| format!("{}: {e}", part.display()))).collect()
}

/// Front pages that several collections know become one document: the first one's title and text, everybody's names, the
/// highest standing.
fn join(into: &mut Document, other: Document) {
    into.standing = into.standing.max(other.standing);
    into.names.extend([other.title].into_iter().filter(|t| t.chars().count() < 60));
    into.names.extend(other.names);
    let mut had = std::collections::HashSet::new();
    into.names.retain(|n| had.insert(vanta_search::words::key(n)));
    if !other.text.is_empty() && !into.text.contains(&other.text) {
        into.text = format!("{}\n{}", into.text, other.text).trim().to_string();
    }
    for (a, b) in [(&mut into.short, other.short), (&mut into.site, other.site)] {
        if a.is_empty() {
            *a = b;
        }
    }
    into.region = into.region.take().or(other.region);
    into.picture = into.picture.take().or(other.picture);
    into.place = into.place.take().or(other.place);
    if into.facts.is_empty() {
        into.facts = other.facts;
    }
}

fn write(recipes: &[Recipe], state: &State, parts: &Path, out: &Path, now: Millis) -> Result<(), String> {
    let begun = Instant::now();
    let new = out.with_extension("new");
    _ = std::fs::remove_file(&new);
    // Going on with the last index saves the work for everything that stayed the same.
    if out.exists() {
        std::fs::copy(out, &new).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    let mut index = match Writer::open(&new) {
        Ok(index) => index,
        Err(e) => {
            println!("A new index is begun: {e}");
            _ = std::fs::remove_file(&new);
            Writer::open(&new).map_err(|e| e.0)?
        }
    };
    let mut refused: BTreeMap<(String, &str), usize> = BTreeMap::new();
    let mut fronts: Vec<Document> = vec![];
    let mut front_at: HashMap<String, usize> = HashMap::new();
    let mut add = |index: &mut Writer, mut document: Document| -> Result<(), String> {
        let why = match keep::refuse(&mut document) {
            Some(why) => why,
            None => {
                // `seen` is when it was fetched; what is checked below is whether this run still had it.
                match index.add(&document).map_err(|e| e.0)? {
                    Added::New => "+ new",
                    Added::Changed => "+ changed",
                    Added::Same => "+ the same",
                    Added::CopyOf(_) => "a copy of another page",
                    Added::InsteadOf(_) => "+ in place of a copy",
                    Added::Refused(why) => why,
                }
            }
        };
        *refused.entry((document.collection, why)).or_default() += 1;
        Ok(())
    };
    // An article only has the name of its picture's file. Author and licence come from the collection of pictures.
    let mut pictures = HashMap::new();
    for recipe in recipes.iter().filter(|r| matches!(&r.from, From::Commons(c) if !c.of.is_empty())) {
        for document in load(&parts.join(format!("{}.jsonl", recipe.id)))? {
            pictures.extend(Some((wiki::title_of(&document.url).unwrap_or_default(), document.picture)).filter(|p| p.1.is_some()));
        }
    }
    let mut here: std::collections::HashSet<String> = std::collections::HashSet::new();
    for recipe in recipes {
        let documents = load(&parts.join(format!("{}.jsonl", recipe.id)))?;
        if documents.is_empty() {
            continue;
        }
        index.collection(&about(recipe)).map_err(|e| e.0)?;
        for mut document in documents {
            if matches!(recipe.from, From::Wiki(_)) {
                document.picture = document.picture.and_then(|p| pictures.get(&format!("File:{}", p.full.replace('_', " "))).cloned().flatten());
            }
            here.insert(page_key(&document.url));
            if !document.official {
                add(&mut index, document)?;
                continue;
            }
            match front_at.get(&page_key(&document.url)) {
                Some(at) => join(&mut fronts[*at], document),
                None => {
                    front_at.insert(page_key(&document.url), fronts.len());
                    fronts.push(document);
                }
            }
        }
    }
    // Last, so a front page stands above an article with the same address.
    for front in fronts {
        add(&mut index, front)?;
    }
    drop(add);
    // What no collection has any more goes.
    let mut gone = 0;
    for collection in state.keys() {
        for url in index.not_seen_since(collection, f64::INFINITY).map_err(|e| e.0)? {
            if !here.contains(&page_key(&url)) || keep::is_removed(keep::REMOVED, &url) {
                gone += usize::from(index.remove(&url).map_err(|e| e.0)?);
            }
        }
    }
    for ((collection, what), count) in &refused {
        println!("  {collection}: {count} {what}");
    }
    println!("  {gone} are gone. Packing …");
    index.finish(now).map_err(|e| e.0)?;
    let megabytes = std::fs::metadata(&new).map_err(|e| e.to_string())?.len() >> 20;
    if megabytes > MOST_MEGABYTES {
        return Err(format!("The index would have {megabytes} MB, {MOST_MEGABYTES} are allowed. The last one stays."));
    }
    std::fs::rename(&new, out).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("{}: {megabytes} MB, written in {} s", out.display(), begun.elapsed().as_secs());
    Ok(())
}

fn about(recipe: &Recipe) -> Collection {
    Collection {
        id: recipe.id.clone(),
        name: recipe.name.clone(),
        licence: recipe.licence.clone(),
        credit: recipe.credit.clone(),
        link: recipe.link.clone(),
        documents: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vanta_search::index::Reader;

    fn page(url: &str, collection: &str, title: &str) -> Document {
        Document { url: url.into(), title: title.into(), collection: collection.into(), text: format!("{title} has a text of its own."), standing: 0.5, seen: 1.0, ..Default::default() }
    }

    #[test]
    fn the_last_index_is_brought_up_to_date_and_what_disappeared_goes() {
        let folder = std::env::temp_dir().join(format!("vanta-index-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let out = folder.join("index.db");
        let recipes: Vec<Recipe> = list::read().unwrap().into_iter().filter(|r| r.id == "mdn" || r.id == "visited").collect();
        let state: State = recipes.iter().map(|r| (r.id.clone(), Last::default())).collect();
        let front = |names: &[&str]| Document { official: true, names: names.iter().map(|n| n.to_string()).collect(), ..page("https://www.kfh.com/", "visited", "KFH bank") };
        save(&folder.join("mdn.jsonl"), &[page("https://a.example/1", "mdn", "One"), page("https://a.example/2", "mdn", "Two")]).unwrap();
        save(&folder.join("visited.jsonl"), &[front(&["kfh"]), Document { standing: 0.9, ..front(&["بيتك"]) }]).unwrap();
        write(&recipes, &state, &folder, &out, 5.0).unwrap();
        save(&folder.join("mdn.jsonl"), &[page("https://a.example/2", "mdn", "Two")]).unwrap();
        write(&recipes, &state, &folder, &out, 6.0).unwrap();
        let index = Reader::open(&out).unwrap();
        let holds = index.holds().unwrap();
        assert_eq!((holds.documents, holds.built), (2, 6.0));
        assert!(index.by_url("https://a.example/1").unwrap().is_none() && index.by_url("https://a.example/2").unwrap().is_some());
        let front = index.by_url("https://kfh.com/").unwrap().unwrap();
        assert_eq!((front.names, front.standing), (vec!["kfh".to_string(), "KFH bank".into(), "بيتك".into()], 0.9));
        drop(index);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}

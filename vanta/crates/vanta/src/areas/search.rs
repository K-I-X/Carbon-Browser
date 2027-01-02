//! What the page `vanta://search/` can ask for. It is the only page with commands, and these are all it has.
use super::{address, bookmarks};
use crate::{
    app::{app, now},
    exec,
    pages::Page,
    search::{self, is_web, query_of, tell},
    window::Window,
};
use anyhow::{Context, Error, Result, ensure};
use serde_json::{Value, json, to_value};
use std::{rc::Rc, sync::atomic::AtomicBool};
use vanta_core::{
    address::VANTA,
    api::{
        Request,
        bookmarks::{Bookmark, BookmarksCmd},
        search::{Saved, SearchCmd},
        tabs::{Split, TabsCmd},
    },
    settings,
    store::bookmarks as store,
};
use vanta_search::{
    mine::{LONGEST_LENS, read_lens},
    page,
    source::Request as Ask,
};

const KEEPS_NOTHING: &str = "A Ghost window keeps nothing. Do this in an ordinary window.";

pub async fn run(page: &Rc<Page>, request: Request) -> Result<Value> {
    ensure!(request.area == "search", "The search page can't do that.");
    let window = page.window().context("The page is closed")?;
    let cmd = serde_json::from_value(request.args).context("The search page asked for something this version doesn't know")?;
    let desk = app().search.desk(window.ghost);
    let live = || page.live.borrow().clone();
    Ok(match cmd {
        SearchCmd::Run { search } => to_value(search::run(page, &window, search).await?)?,
        SearchCmd::Stop => {
            if let Some(live) = live() {
                live.running.stop();
            }
            Value::Null
        }
        SearchCmd::Suggest { text, .. } => {
            // Whatever the address bar searches with, this field is VANTA Search's.
            let settings = desk.settings(&window).over(&[(settings::search::ENGINE.name.to_string(), json!(VANTA))].into());
            let to = page.clone();
            address::suggest(&window, text, true, settings, move |more| tell(&to, "address.suggestions", more)).await?
        }
        SearchCmd::Sources => {
            let (engine, you) = (desk.engine(), desk.you(&desk.settings(&window), &Default::default()));
            to_value(exec::thread(move || engine.sources(&you)).await?)?
        }
        SearchCmd::Why { url } => to_value(live().map(|live| live.running.why(&url)).unwrap_or_default())?,
        SearchCmd::TryLens { text } => {
            let lens = read_lens(&text).map_err(Error::msg)?;
            let Some(live) = live() else { return Ok(json!([])) };
            let running = live.running.clone();
            to_value(exec::thread(move || running.with_lens(&lens)).await?)?
        }
        SearchCmd::FetchLens { url } => {
            ensure!(url.starts_with("https://"), "The address of a lens begins with https://.");
            let (client, ask) = (desk.client(), Ask { most: LONGEST_LENS, ..Ask::get(&url) });
            let bytes = exec::thread(move || client.fetch(&"lens".into(), &ask, &AtomicBool::new(false))).await?.map_err(Error::msg)?;
            let text = String::from_utf8(bytes).context("There is no text at that address.")?;
            to_value(desk.change(|mine| mine.keep_fetched(&url, &text))?.map_err(Error::msg)?)?
        }
        SearchCmd::Save { search, space } => {
            ensure!(!window.ghost, KEEPS_NOTHING);
            ensure!(app().book.borrow().spaces().iter().any(|s| s.id == space), "That Space isn't there any more.");
            // The address is the whole search.
            let url = page.view.source();
            let bookmark = Bookmark { title: search.text, url: Some(url), space: Some(space), ..Bookmark::default() };
            bookmarks::run(&window, BookmarksCmd::Save { bookmark }).await?["id"].take()
        }
        SearchCmd::Unsave { id } => {
            ensure!(saved(&window).await?.iter().any(|s| s.id == id), "That search isn't saved any more.");
            bookmarks::run(&window, BookmarksCmd::Remove { ids: vec![id] }).await?;
            Value::Null
        }
        SearchCmd::Saved => to_value(saved(&window).await?)?,
        SearchCmd::Compare { urls, keep_results } => compare(page, &window, urls, keep_results)?,
        SearchCmd::Bookmark { url, title, mark: true } => {
            ensure!(!window.ghost, KEEPS_NOTHING);
            ensure!(is_web(&url), "Only websites can be bookmarked here.");
            let bookmark = Bookmark { title, url: Some(url.clone()), ..Bookmark::default() };
            let kept = bookmarks::run(&window, BookmarksCmd::Save { bookmark }).await?;
            desk.marked.borrow_mut().insert(url, kept["id"].as_str().unwrap_or_default().into());
            Value::Null
        }
        SearchCmd::Bookmark { url, .. } => {
            let id = desk.marked.borrow_mut().remove(&url).context("That bookmark is already gone.")?;
            bookmarks::run(&window, BookmarksCmd::Remove { ids: vec![id] }).await?;
            Value::Null
        }
        SearchCmd::Show { tab } => {
            let there = app().window_of(&tab).filter(|there| there.ghost == window.ghost).context("That tab is already closed.")?;
            app().tabs(&there.id, &TabsCmd::Activate { tab })?;
            there.bring_forward();
            Value::Null
        }
        SearchCmd::Set { key, value } => {
            desk.set(&window, &key, &value)?;
            Value::Null
        }
        other => desk.change(|mine| mine.change(other))?.context("The search page can't do that.")?.map_err(Error::msg)?,
    })
}

/// Saved searches are bookmarks with the address of their results page, so they are in the lists of bookmarks too.
async fn saved(window: &Window) -> Result<Vec<Saved>> {
    if window.ghost {
        return Ok(vec![]);
    }
    let usual = search::usual(&app().settings.borrow());
    let one = |b: Bookmark| {
        let url = b.url.filter(|url| url.starts_with(crate::pages::SEARCH))?;
        Some(Saved { id: b.id, space: b.space.unwrap_or_default(), search: page::read(query_of(&url), &usual, now()), at: b.added })
    };
    Ok(app().stored(store::all).await?.into_iter().filter_map(one).collect())
}

/// Opens results side by side, with the results page or without it.
fn compare(page: &Page, window: &Window, urls: Vec<String>, keep_results: bool) -> Result<Value> {
    let mut tabs = if keep_results { vec![page.tab.clone()] } else { vec![] };
    ensure!(urls.iter().all(|url| is_web(url)) && (2..=4).contains(&(tabs.len() + urls.len())), "Choose two to four websites.");
    for url in urls {
        let opened = app().tabs(&window.id, &TabsCmd::Open { url: Some(url), background: true, place: None })?;
        tabs.push(opened.as_str().unwrap_or_default().into());
    }
    app().tabs(&window.id, &TabsCmd::Split { split: Split { tabs, ..Split::default() } })
}

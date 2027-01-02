//! What the page `vanta://search/` can ask for. It is the only page with commands, and these are all it has.
use super::address;
use crate::pages::Page;
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use vanta_core::api::{Request, search::SearchCmd};

pub async fn run(page: &Page, request: Request) -> Result<Value> {
    ensure!(request.area == "search", "The search page can't do that.");
    let window = page.window().context("The page is closed")?;
    match serde_json::from_value(request.args).context("The search page asked for something this version doesn't know")? {
        SearchCmd::Suggest { text, .. } => address::suggest(&window, text, true).await,
        // shortcut: nothing else is answered until `vanta_search::run::Engine` runs in the program
        _ => bail!("VANTA Search isn't connected to its index yet."),
    }
}

//! What the interface can ask for. One file per area; a new area is a line in `run`.
use crate::window::Window;
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::rc::Rc;
use vanta_core::api::Request;

pub mod address;
mod bookmarks;
mod downloads;
mod find;
mod history;
mod keys;
pub mod search;
mod settings;
mod spaces;
mod tabs;
mod tools;
mod window;

pub async fn run(from: &Rc<Window>, request: Request) -> Result<Value> {
    let args = request.args;
    fn read<T: serde::de::DeserializeOwned>(args: Value) -> Result<T> {
        serde_json::from_value(args).context("VANTA's interface asked for something this version doesn't know")
    }
    match request.area.as_str() {
        "window" => window::run(from, read(args)?).await,
        "tabs" => tabs::run(from, read(args)?).await,
        "spaces" => spaces::run(from, read(args)?).await,
        "settings" => settings::run(from, read(args)?).await,
        "keys" => keys::run(from, read(args)?).await,
        "history" => history::run(from, read(args)?).await,
        "bookmarks" => bookmarks::run(from, read(args)?).await,
        "downloads" => downloads::run(from, read(args)?).await,
        "find" => find::run(from, read(args)?).await,
        "tools" => tools::run(from, read(args)?).await,
        "address" => address::run(from, read(args)?).await,
        other => bail!("There is no area called {other}"),
    }
}

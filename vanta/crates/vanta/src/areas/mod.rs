//! What the interface can ask for. One file per area; a new area is a line in `run`.
use crate::window::Window;
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::rc::Rc;
use vanta_core::api::Request;

mod window;

pub async fn run(from: &Rc<Window>, request: Request) -> Result<Value> {
    let args = request.args;
    fn read<T: serde::de::DeserializeOwned>(args: Value) -> Result<T> {
        serde_json::from_value(args).context("VANTA's interface asked for something this version doesn't know")
    }
    match request.area.as_str() {
        "window" => window::run(from, read(args)?).await,
        other => bail!("There is no area called {other}"),
    }
}

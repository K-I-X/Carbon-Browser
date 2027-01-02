use crate::{app::app, window::Window};
use anyhow::{Context, Result};
use serde_json::Value;
use std::rc::Rc;
use vanta_core::api::find::FindCmd;

pub async fn run(_: &Rc<Window>, cmd: FindCmd) -> Result<Value> {
    let page = |tab: &str| app().page(tab).context("There is no website in that tab to look through.");
    match &cmd {
        FindCmd::Start { tab, text, match_case, whole_word } => page(tab)?.find(text, *match_case, *whole_word).await?,
        FindCmd::Next { tab } => page(tab)?.find_on(true)?,
        FindCmd::Previous { tab } => page(tab)?.find_on(false)?,
        // A page that is gone has no marks left.
        FindCmd::Stop { tab } => app().page(tab).map_or(Ok(()), |page| page.stop_finding())?,
    }
    Ok(Value::Null)
}

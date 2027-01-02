use crate::{app::app, window::Window};
use anyhow::Result;
use serde_json::Value;
use std::rc::Rc;
use vanta_core::api::downloads::DownloadsCmd;

pub async fn run(window: &Rc<Window>, cmd: DownloadsCmd) -> Result<Value> {
    let downloads = &app().downloads;
    match cmd {
        DownloadsCmd::List => return Ok(serde_json::to_value(downloads.all(window).await?)?),
        DownloadsCmd::Pause { id } => downloads.pause(&id, window)?,
        DownloadsCmd::Resume { id } => downloads.resume(&id, window)?,
        DownloadsCmd::Cancel { id } => downloads.cancel(&id, window)?,
        DownloadsCmd::Open { id } => downloads.open(&id, window).await?,
        DownloadsCmd::Show { id } => downloads.show(&id, window).await?,
        DownloadsCmd::Remove { ids } => downloads.remove(ids, window).await?,
    }
    Ok(Value::Null)
}

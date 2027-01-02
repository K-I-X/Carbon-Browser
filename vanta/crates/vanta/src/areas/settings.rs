use crate::{
    app::app,
    downloads,
    pick::{Pick, pick},
    wallpaper,
    window::Window,
};
use anyhow::{Error, Result};
use serde_json::{Value, json};
use std::rc::Rc;
use vanta_core::{api::settings::SettingsCmd, settings};

pub async fn run(window: &Rc<Window>, cmd: SettingsCmd) -> Result<Value> {
    let mut reply = Value::Null;
    let changed = match &cmd {
        SettingsCmd::List => return Ok(serde_json::to_value(settings::defs())?),
        SettingsCmd::Set { key, value } => app().settings.borrow_mut().set(key, value),
        SettingsCmd::Reset { keys } => app().settings.borrow_mut().reset(keys),
        SettingsCmd::PickFolder { key } => {
            // The only setting of this kind is where downloads go.
            let Some(folder) = pick(Some(window), Pick::Folder, downloads::folder().ok().as_deref()).await? else { return Ok(Value::Null) };
            reply = json!(folder);
            app().settings.borrow_mut().set(key, &reply)
        }
        SettingsCmd::SetKey { service, key } => return app().search.set_key(service, key).map(|()| Value::Null),
        SettingsCmd::PickWallpaper { video } => return wallpaper::choose(window, *video).await,
    };
    app().take_settings(changed.map_err(Error::msg)?);
    Ok(reply)
}

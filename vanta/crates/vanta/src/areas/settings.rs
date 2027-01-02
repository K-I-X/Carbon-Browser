use crate::{app::app, window::Window};
use anyhow::{Error, Result};
use serde_json::Value;
use std::rc::Rc;
use vanta_core::{api::settings::SettingsCmd, settings};

pub async fn run(_: &Rc<Window>, cmd: SettingsCmd) -> Result<Value> {
    let changed = match &cmd {
        SettingsCmd::List => return Ok(serde_json::to_value(settings::defs())?),
        SettingsCmd::Set { key, value } => app().settings.borrow_mut().set(key, value),
        SettingsCmd::Reset { keys } => app().settings.borrow_mut().reset(keys),
    };
    app().take_settings(changed.map_err(Error::msg)?);
    Ok(Value::Null)
}

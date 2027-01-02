use crate::{app::app, window::Window};
use anyhow::{Error, Result};
use serde_json::Value;
use std::rc::Rc;
use vanta_core::{api::keys::KeysCmd, keys};

pub async fn run(_: &Rc<Window>, cmd: KeysCmd) -> Result<Value> {
    if matches!(cmd, KeysCmd::List) {
        return Ok(serde_json::to_value(keys::list(&app().settings.borrow()))?);
    }
    let changed = keys::apply(&cmd, &mut app().settings.borrow_mut());
    app().take_settings(changed.map_err(Error::msg)?);
    Ok(Value::Null)
}

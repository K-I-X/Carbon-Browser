use crate::{app::app, keys::act, window::Window};
use anyhow::{Error, Result, ensure};
use serde_json::Value;
use std::rc::Rc;
use vanta_core::{api::keys::KeysCmd, keys};

pub async fn run(window: &Rc<Window>, cmd: KeysCmd) -> Result<Value> {
    match &cmd {
        KeysCmd::List => return Ok(serde_json::to_value(keys::list(&app().settings.borrow()))?),
        KeysCmd::Record { on } => {
            window.record(*on);
            return Ok(Value::Null);
        }
        KeysCmd::Run { command } => {
            ensure!(act(window, command).await?, "{command} is for the interface to do.");
            return Ok(Value::Null);
        }
        KeysCmd::Set { .. } | KeysCmd::Reset { .. } => {}
    }
    let changed = keys::apply(&cmd, &mut app().settings.borrow_mut());
    app().take_settings(changed.map_err(Error::msg)?);
    Ok(Value::Null)
}

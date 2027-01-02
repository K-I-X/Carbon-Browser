use crate::{app::app, window::Window};
use anyhow::{Error, Result};
use serde_json::Value;
use std::rc::Rc;
use vanta_core::{api::spaces::SpacesCmd, tabs::Ask};

pub async fn run(window: &Rc<Window>, cmd: SpacesCmd) -> Result<Value> {
    let app = app();
    let done = {
        let settings = app.settings.borrow();
        let ask = Ask { window: &window.id, now: crate::app::now(), settings: &settings };
        app.book.borrow_mut().apply_spaces(&cmd, &ask)
    };
    let done = done.map_err(Error::msg)?;
    app.apply(done.changes);
    Ok(done.reply)
}

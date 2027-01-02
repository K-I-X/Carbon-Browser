use crate::{
    app::app,
    window::{Look, Window},
};
use anyhow::{Context, Result};
use serde_json::Value;
use std::rc::Rc;
use vanta_core::api::window::WindowCmd;

pub async fn run(window: &Rc<Window>, cmd: WindowCmd) -> Result<Value> {
    match cmd {
        WindowCmd::Ready => return Ok(serde_json::to_value(app().boot(window))?),
        WindowCmd::Layout { report } => {
            app().first_interface();
            window.take_layout(report)?;
        }
        WindowCmd::New { ghost, url } => app().open_window(ghost, url)?,
        WindowCmd::Minimize => window.minimize(),
        WindowCmd::ToggleMaximize => window.toggle_maximize(),
        WindowCmd::Close => app().close_window(window),
        WindowCmd::ToggleFullscreen => window.toggle_fullscreen()?,
        WindowCmd::FocusPage => window.focus_page()?,
        WindowCmd::Dress { dark, page } => {
            let page = page.strip_prefix('#').filter(|p| p.len() == 6).and_then(|p| u32::from_str_radix(p, 16).ok());
            window.wear(Look { dark, page: page.context("A theme's page colour looks like #09090b.")? });
        }
    }
    Ok(Value::Null)
}

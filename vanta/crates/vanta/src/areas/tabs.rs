use crate::{app::app, window::Window};
use anyhow::Result;
use serde_json::Value;
use std::rc::Rc;
use vanta_core::api::tabs::TabsCmd;

pub async fn run(window: &Rc<Window>, cmd: TabsCmd) -> Result<Value> {
    match &cmd {
        // A page may have something unsaved, and asks first.
        TabsCmd::Close { tabs } => {
            app().close_tabs(tabs.clone()).await;
            return Ok(Value::Null);
        }
        TabsCmd::Sleep { tabs } => {
            for tab in tabs {
                app().learn(tab).await;
            }
        }
        TabsCmd::Detach { x: Some(x), y: Some(y), .. } => app().next_window_at(window, *x, *y),
        _ => {}
    }
    let reply = app().tabs(&window.id, &cmd)?;
    // The person is done with the toolbar and goes on in the page.
    if matches!(cmd, TabsCmd::Navigate { .. } | TabsCmd::Back { .. } | TabsCmd::Forward { .. } | TabsCmd::Reload { .. }) {
        window.focus_page()?;
    }
    Ok(reply)
}

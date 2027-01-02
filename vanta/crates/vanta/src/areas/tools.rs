use crate::{page_menu, tools::{self, extensions, picture, processes}, window::Window};
use anyhow::Result;
use serde_json::{Value, to_value};
use std::rc::Rc;
use vanta_core::api::tools::{Tool, ToolsCmd};

pub async fn run(window: &Rc<Window>, cmd: ToolsCmd) -> Result<Value> {
    Ok(match cmd {
        // The engine allows no extensions in a Ghost window.
        ToolsCmd::Can => to_value(tools::ALL.into_iter().filter(|t| !window.ghost || *t != Tool::Extensions).collect::<Vec<_>>())?,
        ToolsCmd::Picture { tab, of, copy } => to_value(picture::take(window, &tab, of, copy).await?)?,
        ToolsCmd::Pdf { tab } => to_value(picture::pdf(&tab).await?)?,
        ToolsCmd::Permissions { tab } => to_value(tools::permissions(&tab).await?)?,
        ToolsCmd::SetPermission { tab, kind, state } => to_value(tools::set_permission(&tab, kind, state).await?)?,
        ToolsCmd::Clear { what, from } => to_value(tools::clear(window, &what, from).await?)?,
        ToolsCmd::Article { tab } => to_value(tools::article(&tab).await?)?,
        ToolsCmd::Media { tab } => to_value(tools::media(window, tab).await?)?,
        ToolsCmd::MediaDo { tab, what } => to_value(tools::media_do(window, &tab, what).await?)?,
        ToolsCmd::Processes => to_value(processes::all().await?)?,
        ToolsCmd::EndProcess { pid } => to_value(processes::end(pid).await?)?,
        ToolsCmd::Extensions => to_value(extensions::list(window).await?)?,
        ToolsCmd::AddExtension => to_value(extensions::add(window).await?)?,
        ToolsCmd::SetExtension { id, on } => to_value(extensions::set(window, &id, on).await?)?,
        ToolsCmd::RemoveExtension { id } => to_value(extensions::remove(window, &id).await?)?,
        ToolsCmd::Menu { id, pick } => to_value(page_menu::answered(&id, pick))?,
    })
}

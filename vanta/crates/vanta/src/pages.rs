use crate::{app::app, input, view::*, window};
use anyhow::{Context, Result};
use std::rc::Rc;
use vanta_core::api::Id;
use crate::route::Target;

pub struct Page {
    pub tab: Id,
    pub view: Rc<View>,
}

pub async fn open(tab: &str, window: &Rc<window::Window>, url: &str) -> Result<Rc<Page>> {
    let engine = app().engine().context("The browser engine isn't running")?;
    let profile = Profile { name: "Default".into(), private: false };
    let view = Rc::new(View::new(&engine, window.handle, &profile, false).await?);
    view.scale(window.scale())?;
    let handle = window.handle;
    input::follow(&view, Target::Page(tab.into()), move || window::find(handle))?;
    crate::on!(view.events, view.core, add_WindowCloseRequested, remove_WindowCloseRequested, WindowCloseRequestedEventHandler, |_| app().note("close requested".into()));
    view.navigate(url)?;
    Ok(Rc::new(Page { tab: tab.into(), view }))
}

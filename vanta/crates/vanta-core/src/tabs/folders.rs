//! Folders, which nest.
use super::{Ask, Book, Closed, book::short};
use crate::{
    api::{
        Id, Millis,
        tabs::{ClosedKind, Folder, Place},
    },
    new_id,
};
use serde_json::Value;

const GONE: &str = "That folder is already gone.";

impl Book {
    pub(super) fn folder(&self, id: &str) -> Option<&Folder> {
        self.state.folders.iter().find(|f| f.id == id)
    }

    /// A folder and the ones it is in, outermost first. Empty for no folder.
    pub(super) fn path(&self, folder: Option<&str>) -> Vec<Id> {
        let mut path: Vec<Id> = vec![];
        let mut next = folder;
        while let Some(f) = next.and_then(|id| self.folder(id)).filter(|f| !path.contains(&f.id)) {
            path.push(f.id.clone());
            next = f.parent.as_deref();
        }
        path.reverse();
        path
    }

    /// The folder and everything that is in it, at any depth.
    fn inside(&self, folder: &str) -> (Vec<Id>, Vec<Id>) {
        let has = |f: Option<&str>| self.path(f).iter().any(|p| p == folder);
        let folders = self.state.folders.iter().filter(|f| has(Some(&f.id))).map(|f| f.id.clone()).collect();
        let order = self.state.windows.iter().flat_map(|w| &w.tabs).filter_map(|id| self.tab(id));
        (folders, order.filter(|t| has(t.folder.as_deref())).map(|t| t.id.clone()).collect())
    }

    pub(super) fn save_folder(&mut self, folder: &Folder, ask: &Ask) -> Result<Value, String> {
        let old = if folder.id.is_empty() { None } else { Some(self.folder(&folder.id).ok_or(GONE)?.clone()) };
        let place = Place {
            window: Some(folder.window.clone()).filter(|w| !w.is_empty()),
            space: Some(folder.space.clone()).filter(|s| !s.is_empty()),
            folder: folder.parent.clone(),
            ..Place::default()
        };
        let id = match &old {
            Some(old) => old.id.clone(),
            None => {
                let window = self.window(place.window.as_deref().unwrap_or(ask.window)).ok_or("That window is already closed.")?;
                let space = window.space.clone();
                let new = Folder { id: new_id(), window: window.id.clone(), space, ..Folder::default() };
                self.state.folders.push(new);
                self.state.folders[self.state.folders.len() - 1].id.clone()
            }
        };
        let moved = match &old {
            Some(old) => old.parent != folder.parent || place.space.as_ref().is_some_and(|s| *s != old.space),
            None => place.space.is_some() || place.folder.is_some(),
        };
        if moved {
            self.move_folder(&id, &place)?;
        }
        if let Some(f) = self.state.folders.iter_mut().find(|f| f.id == id) {
            f.name = short(Some(&folder.name)).unwrap_or_else(|| "New folder".into());
            f.color = short(folder.color.as_deref());
            f.icon = short(folder.icon.as_deref());
            f.collapsed = folder.collapsed;
        }
        Ok(id.into())
    }

    pub(super) fn remove_folder(&mut self, folder: &str, close_tabs: bool, now: Millis) -> Result<Value, String> {
        let parent = self.folder(folder).ok_or(GONE)?.parent.clone();
        if close_tabs {
            let (folders, tabs) = self.inside(folder);
            let mut kept: Vec<Folder> = self.state.folders.iter().filter(|f| folders.contains(&f.id)).cloned().collect();
            // The one that was closed comes first: its name is the name of the whole.
            kept.sort_by_key(|f| f.id != folder);
            let closed = self.remember(&tabs, ClosedKind::Folder, now);
            self.choose_next(&tabs);
            self.remove(&tabs);
            self.state.folders.retain(|f| !folders.contains(&f.id));
            self.push_closed(Closed { folders: kept, ..closed });
        } else {
            for f in self.state.folders.iter_mut().filter(|f| f.parent.as_deref() == Some(folder)) {
                f.parent = parent.clone();
            }
            for t in self.state.tabs.values_mut().filter(|t| t.folder.as_deref() == Some(folder)) {
                t.folder = parent.clone();
            }
            self.state.folders.retain(|f| f.id != folder);
        }
        Ok(Value::Null)
    }

    pub(super) fn move_folder(&mut self, id: &str, place: &Place) -> Result<Value, String> {
        let this = self.folder(id).ok_or(GONE)?.clone();
        let (folders, tabs) = self.inside(id);
        let parent = place.folder.as_ref().map(|p| self.folder(p).cloned().ok_or(GONE)).transpose()?;
        if parent.as_ref().is_some_and(|p| folders.contains(&p.id)) {
            return Err("A folder can't go inside itself.".into());
        }
        let window = parent.as_ref().map(|p| p.window.clone()).or(place.window.clone()).unwrap_or_else(|| this.window.clone());
        let target = self.window(&window).ok_or("That window is already closed.")?;
        let own = if window == this.window { this.space.clone() } else { target.space.clone() };
        let space = parent.as_ref().map(|p| p.space.clone()).or(place.space.clone()).unwrap_or(own);
        // An empty folder has no tabs to check the place with.
        if tabs.is_empty() && (self.is_ghost(&window) != self.is_ghost(&this.window) || self.state.spaces.iter().all(|s| s.id != space) && space != this.space) {
            return Err("That folder can't go there.".into());
        }
        if !tabs.is_empty() {
            self.relocate(&tabs, &window, &space, place.before.as_ref())?;
        }
        for f in self.state.folders.iter_mut().filter(|f| folders.contains(&f.id)) {
            (f.window, f.space) = (window.clone(), space.clone());
            if f.id == id {
                f.parent = place.folder.clone();
            }
        }
        // Folders without tabs stand in the order of this list, so a moved one goes last.
        let moved: Vec<Folder> = self.state.folders.extract_if(.., |f| f.id == id).collect();
        self.state.folders.extend(moved);
        Ok(Value::Null)
    }
}

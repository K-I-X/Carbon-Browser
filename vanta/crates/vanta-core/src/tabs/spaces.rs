//! The commands on Spaces.
use super::{Ask, Book, Closed, Done, book::short};
use crate::{
    api::{
        Id,
        spaces::{Space, SpacesCmd},
        tabs::ClosedKind,
    },
    new_id,
    settings::{check_all, is_color},
};
use serde_json::{Value, json};

const GONE: &str = "That Space is already gone.";
const MOST: usize = 50;

impl Book {
    /// Does a command of the area `spaces`. An `Err` is a sentence for the person, and then nothing changed.
    pub fn apply_spaces(&mut self, cmd: &SpacesCmd, ask: &Ask) -> Result<Done, String> {
        self.change(ask.now, |b| match cmd {
            SpacesCmd::List => Ok(json!(b.state.spaces)),
            SpacesCmd::Save { space } => b.save_space(space),
            SpacesCmd::Remove { space } => b.remove_space(space, ask),
            SpacesCmd::Order { spaces } => {
                let place = |id: &Id| spaces.iter().position(|s| s == id);
                if spaces.len() != b.state.spaces.len() || b.state.spaces.iter().any(|s| place(&s.id).is_none()) {
                    return Err("The Spaces changed in the meantime. Try again.".into());
                }
                b.state.spaces.sort_by_key(|s| place(&s.id));
                Ok(Value::Null)
            }
            SpacesCmd::Switch { space } => {
                if b.is_ghost(ask.window) {
                    return Err("A Ghost window has no Spaces.".into());
                }
                b.space(space)?;
                let window = b.state.windows.iter_mut().find(|w| w.id == ask.window).ok_or("That window is already closed.")?;
                window.space = space.clone();
                Ok(Value::Null)
            }
        })
    }

    fn space(&self, id: &str) -> Result<&Space, String> {
        self.state.spaces.iter().find(|s| s.id == id).ok_or_else(|| GONE.into())
    }

    fn save_space(&mut self, space: &Space) -> Result<Value, String> {
        let name = short(Some(&space.name)).ok_or("Give the Space a name.")?;
        if space.color.as_deref().is_some_and(|c| !is_color(c)) {
            return Err("A colour looks like #c0c4cc.".into());
        }
        let clean = Space { name, icon: short(space.icon.as_deref()), values: check_all(&space.values)?, ..space.clone() };
        if space.id.is_empty() {
            if self.state.spaces.len() >= MOST {
                return Err(format!("{MOST} Spaces is the most."));
            }
            let id = new_id();
            self.state.spaces.push(Space { id: id.clone(), ..clean });
            return Ok(id.into());
        }
        // Its pages are in one engine profile or the other, and can't be moved.
        if self.space(&space.id)?.isolated != space.isolated {
            return Err("A Space is signed in separately from the start or not at all.".into());
        }
        if let Some(old) = self.state.spaces.iter_mut().find(|s| s.id == space.id) {
            *old = clean;
        }
        Ok(space.id.clone().into())
    }

    fn remove_space(&mut self, id: &str, ask: &Ask) -> Result<Value, String> {
        let space = self.space(id)?.clone();
        if self.state.spaces.len() == 1 {
            return Err("This is your only Space. Make another one first.".into());
        }
        let at = self.state.spaces.iter().position(|s| s.id == id).unwrap_or_default();
        let tabs: Vec<Id> = self.state.windows.iter().flat_map(|w| &w.tabs).filter(|t| self.tab(t).is_some_and(|t| t.space == id)).cloned().collect();
        let folders = self.state.folders.iter().filter(|f| f.space == id).cloned().collect();
        let active = self.state.windows.iter().find_map(|w| w.active.get(id)).cloned();
        let shown_in = self.state.windows.iter().filter(|w| w.space == id).map(|w| w.id.clone()).collect();
        let closed = Closed { active, space_at: Some(at), shown_in, ..self.remember(&tabs, ClosedKind::Space, ask.now) };
        self.remove(&tabs);
        self.state.folders.retain(|f| f.space != id);
        self.state.spaces.remove(at);
        let beside = self.state.spaces[at.min(self.state.spaces.len() - 1)].id.clone();
        for w in self.state.windows.iter_mut().filter(|w| w.space == id) {
            w.space = beside.clone();
        }
        self.push_closed(Closed { space: Some(space), folders, ..closed });
        Ok(Value::Null)
    }
}

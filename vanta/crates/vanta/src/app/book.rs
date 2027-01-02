//! Commands on the tab book, and what follows from them.
use super::*;

impl App {
    /// Does a tab command and everything that follows from it.
    pub fn tabs(&'static self, window: &str, cmd: &TabsCmd) -> Result<serde_json::Value> {
        let led = search::led(window, cmd);
        let cmd = led.as_ref().unwrap_or(cmd);
        let done = {
            let settings = self.settings.borrow();
            let ask = Ask { window, now: now(), settings: &settings };
            self.book.borrow_mut().apply(cmd, &ask)
        };
        let done = done.map_err(anyhow::Error::msg)?;
        match cmd {
            TabsCmd::Navigate { tab, .. } => _ = self.arrivals.borrow_mut().insert(tab.clone(), true),
            TabsCmd::Open { .. } => _ = self.arrivals.borrow_mut().insert(done.reply.as_str().unwrap_or_default().into(), false),
            _ => {}
        }
        self.apply(done.changes);
        Ok(done.reply)
    }

    /// Something inside a tab changed.
    pub fn update(&'static self, tab: &str, set: impl FnOnce(&mut Tab)) {
        let changes = self.book.borrow_mut().update(tab, now(), set);
        self.apply(changes);
    }

    pub fn new_tab(&'static self, window: &str) {
        if let Err(error) = self.tabs(window, &TabsCmd::Open { url: None, background: false, place: None }) {
            log::error("opening a new tab", &error);
        }
    }

    /// Carries out what the book decided: windows first, then pages, then what the interfaces have to know.
    pub fn apply(&'static self, changes: Changes) {
        for id in &changes.windows_opened {
            self.show_window(id);
        }
        for id in &changes.closed {
            self.pictures.borrow_mut().remove(id);
            self.places.borrow_mut().remove(id);
            self.ways.borrow_mut().remove(id);
            self.arrivals.borrow_mut().remove(id);
            self.drop_page(id);
        }
        for (tab, step) in changes.pages {
            self.step(&tab, step);
        }
        for tab in &changes.guessed {
            if let Some(page) = self.page(tab) {
                page.guessed.set(true);
            }
        }
        for id in &changes.layout {
            self.settle_pages(id);
            if let Some(window) = window::by_id(id) {
                let state = self.book.borrow().state(id);
                window.send("tabs.state", &state);
            }
        }
        for id in &changes.tabs {
            let tab = self.book.borrow().tab(id).cloned();
            if let Some(tab) = tab
                && let Some(window) = window::by_id(&tab.window)
            {
                window.send("tabs.tab", &tab);
                if self.active_tab(&tab.window).as_ref() == Some(id) {
                    self.name_window(&window);
                }
            }
        }
        if changes.spaces {
            let spaces = self.book.borrow().spaces().to_vec();
            self.tell_all("spaces.changed", &spaces);
        }
        for (id, _) in &changes.active {
            if let Some(window) = window::by_id(id) {
                self.name_window(&window);
                window.follow_active();
            }
        }
        for window in window::all() {
            window.follow_full_page();
        }
        for id in &changes.windows_closed {
            self.take_away(id);
        }
        for empty in changes.empty {
            let close = empty.all && self.settings.borrow().get(&settings::tabs::LAST_TAB) == "close";
            match window::by_id(&empty.window) {
                // What is still being downloaded would end without a word.
                Some(window) if close && self.ends_downloads(&window) == 0 => self.end_window(&window),
                Some(_) => self.new_tab(&empty.window),
                None => {}
            }
        }
        self.save_soon();
    }

    /// Tells every window's interface.
    pub fn tell_all(&self, name: &str, data: &impl serde::Serialize) {
        for window in window::all() {
            window.send(name, data);
        }
    }

    pub fn active_tab(&self, window: &str) -> Option<Id> {
        self.book.borrow().window(window)?.shown().cloned()
    }

    pub fn life(&self, tab: &str) -> Option<Life> {
        self.book.borrow().tab(tab).map(|t| t.life)
    }

    pub fn window_of(&self, tab: &str) -> Option<Rc<Window>> {
        let window = self.book.borrow().tab(tab)?.window.clone();
        window::by_id(&window)
    }

    pub(super) fn name_window(&self, window: &Window) {
        // The taskbar and Alt+Tab keep quiet about what is open in a Ghost window.
        let title = match self.active_tab(&window.id).filter(|_| !window.ghost) {
            Some(tab) => self.book.borrow().tab(&tab).map(|t| t.name.clone().unwrap_or_else(|| t.title.clone())),
            None => None,
        };
        let title = wide(title.map_or("VANTA".into(), |t| format!("{t} - VANTA")));
        unsafe { _ = SetWindowTextW(window.handle, title.ptr()) };
    }
}

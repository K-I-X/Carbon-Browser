//! Opening and closing windows.
use super::*;

impl App {
    pub(super) fn show_window(&'static self, id: &str) {
        let Some((ghost, place)) = self.book.borrow().window(id).map(|w| (w.ghost, w.place.clone())) else { return };
        let spot = self.next_spot.take().or_else(|| serde_json::from_value(place).ok());
        match Window::open(id.into(), ghost, spot) {
            Ok(window) => {
                self.name_window(&window);
                self.open_interface(&window);
            }
            Err(error) => log::error("opening a window", &error),
        }
    }

    /// A window with nothing in it yet.
    pub fn empty_window(&'static self, ghost: bool) -> Id {
        let front = self.front.borrow().clone();
        let mut book = self.book.borrow_mut();
        let space = book.space_of(&front).map(|s| s.id.clone());
        let (id, changes) = book.open_window(ghost, space.as_deref(), now());
        drop(book);
        self.apply(changes);
        id
    }

    pub(super) fn new_window(&'static self, ghost: bool) -> Rc<Window> {
        // `show_window` only fails when Windows is out of windows, and then there is nothing left to do here.
        let id = self.empty_window(ghost);
        #[allow(clippy::expect_used)]
        window::by_id(&id).expect("Windows opened the window")
    }

    /// The command: a window, with a page or the new tab page in it.
    pub fn open_window(&'static self, ghost: bool, url: Option<String>) -> Result<()> {
        let id = self.empty_window(ghost);
        self.tabs(&id, &TabsCmd::Open { url, background: false, place: None })?;
        if let Some(window) = window::by_id(&id) {
            window.bring_forward();
        }
        Ok(())
    }

    /// The next window opens with its title bar under the mouse, where the person let go of a tab.
    pub fn next_window_at(&self, from: &Window, x: f64, y: f64) {
        let mut spot = from.spot();
        let scale = from.scale();
        (spot.x, spot.y, spot.maximized) = ((x - 120.0 * scale) as i32, (y - 20.0 * scale) as i32, false);
        self.next_spot.set(Some(spot));
    }

    /// Closes tabs the way a person does: each page may ask first whether it should really be left.
    pub async fn close_tabs(&'static self, tabs: Vec<Id>) {
        let (agreed, asking) = self.ask_to_close(&tabs).await;
        self.close_now(agreed);
        // The question is on the page, so the page has to be on the screen.
        if let Some(tab) = asking.first()
            && let Some(window) = self.window_of(tab)
            && self.active_tab(&window.id).as_ref() != Some(tab)
        {
            _ = self.tabs(&window.id, &TabsCmd::Activate { tab: tab.clone() });
        }
    }

    /// The tabs whose pages agree, and those that are still asking the person.
    async fn ask_to_close(&self, tabs: &[Id]) -> (Vec<Id>, Vec<Id>) {
        let waiting: Vec<_> = tabs
            .iter()
            .map(|tab| {
                let (sender, answer) = exec::answer();
                let page = self.page(tab);
                exec::spawn(PROGRAM, async move {
                    sender.send(match page {
                        Some(page) => page.may_close().await,
                        None => true,
                    });
                });
                (tab.clone(), answer)
            })
            .collect();
        let (mut agreed, mut asking) = (vec![], vec![]);
        for (tab, answer) in waiting {
            if answer.await.unwrap_or(true) { agreed.push(tab) } else { asking.push(tab) }
        }
        (agreed, asking)
    }

    /// Closes tabs without asking anyone.
    pub fn close_now(&'static self, tabs: Vec<Id>) {
        let Some(window) = tabs.iter().find_map(|t| self.book.borrow().tab(t).map(|t| t.window.clone())) else { return };
        if let Err(error) = self.tabs(&window, &TabsCmd::Close { tabs }) {
            log::error("closing tabs", &error);
        }
    }

    /// The person closes a window.
    pub fn close_window(&'static self, window: &Rc<Window>) {
        if self.quitting.get() {
            return;
        }
        let window = window.clone();
        exec::spawn(PROGRAM, async move {
            let tabs = self.book.borrow().window(&window.id).map(|w| w.tabs.clone()).unwrap_or_default();
            let confirm = self.settings.borrow().get(&settings::general::CONFIRM_CLOSE);
            if confirm && tabs.len() > 1 && !window::ask(Some(window.handle), &format!("Close this window and its {} tabs?", tabs.len())) {
                return;
            }
            let (_, asking) = self.ask_to_close(&tabs).await;
            if let Some(tab) = asking.first() {
                _ = self.tabs(&window.id, &TabsCmd::Activate { tab: tab.clone() });
                return;
            }
            let files = match self.ends_downloads(&window) {
                0 => String::new(),
                1 => "A file is still being downloaded, and that ends with this window.".into(),
                n => format!("{n} files are still being downloaded, and that ends with this window."),
            };
            if !files.is_empty() && !window::ask(Some(window.handle), &format!("{files}\n\nClose it anyway?")) {
                return;
            }
            self.end_window(&window);
        });
    }

    /// How many downloads would end with this window: all with the last one, and those of Ghost windows with the last of those.
    pub(super) fn ends_downloads(&self, window: &Window) -> usize {
        let others: Vec<_> = window::all().into_iter().filter(|w| w.id != window.id).collect();
        match window.ghost {
            _ if others.is_empty() => self.downloads.going(false),
            true if !others.iter().any(|w| w.ghost) => self.downloads.going(true),
            _ => 0,
        }
    }

    pub(super) fn end_window(&'static self, window: &Rc<Window>) {
        if self.quitting.get() {
            return;
        }
        let others = window::all().into_iter().filter(|w| w.id != window.id);
        let (ghosts, ordinary): (Vec<_>, Vec<_>) = others.partition(|w| w.ghost);
        if ghosts.is_empty() && ordinary.is_empty() {
            return self.quit();
        }
        if !window.ghost && ordinary.is_empty() {
            // The last ordinary window isn't closed but put away: it is what the next start continues with.
            let tabs = self.book.borrow().window(&window.id).map(|w| w.tabs.clone()).unwrap_or_default();
            for tab in tabs {
                self.drop_page(&tab);
                self.update(&tab, |t| t.life = Life::Unloaded);
            }
            return self.take_away(&window.id);
        }
        let changes = self.book.borrow_mut().close_window(&window.id, now());
        self.apply(changes);
    }

    pub(super) fn take_away(&'static self, id: &str) {
        if let Some(window) = window::by_id(id) {
            exec::spawn(PROGRAM, async move {
                window.destroy();
                if !window::all().iter().any(|w| w.ghost) {
                    self.forget_ghost();
                }
            });
        }
    }

    /// The last Ghost window is gone, and so is everything its pages left behind.
    fn forget_ghost(&self) {
        self.downloads.forget_ghost();
        self.search.forget_ghost();
        self.ghost.take();
        // Icons of ordinary tabs are in the store too.
        self.icons.borrow_mut().clear();
        if let Some(Err(error)) = self.ghost_data.take().map(|data| unsafe { data.Delete() }) {
            log::error("deleting the data of Ghost windows", &error.into());
        }
    }

    pub fn keep_ghost(&self, data: ICoreWebView2Profile8) {
        *self.ghost_data.borrow_mut() = Some(data);
    }

    pub fn window_activated(&'static self, window: &Rc<Window>) {
        if window.focused() {
            *self.front.borrow_mut() = window.id.clone();
        }
    }

    pub fn window_moved(&'static self, window: &Window) {
        if window.minimized() || self.quitting.get() {
            return;
        }
        if let Ok(place) = serde_json::to_value(window.spot()) {
            self.book.borrow_mut().set_place(&window.id, place);
            self.save_soon();
        }
    }

    /// The keyboard went somewhere. In a split the page that has it is the active tab.
    pub fn focus_moved(&'static self, window: &Window, to: &vanta_core::route::Target) {
        if let vanta_core::route::Target::Page(tab) = to
            && self.active_tab(&window.id).as_ref() != Some(tab)
            // The page of the tab just left may still have the keyboard for a moment.
            && self.book.borrow().on_screen().contains(tab)
        {
            _ = self.tabs(&window.id, &TabsCmd::Activate { tab: tab.clone() });
        }
    }

    pub fn boot(&self, window: &Window) -> Boot {
        window.ready.set(true);
        if self.crashed.take() {
            window.send("session.crashed", &());
        }
        let book = self.book.borrow();
        Boot {
            version: env!("CARGO_PKG_VERSION").into(),
            engine: self.engine().map(|e| e.version()).unwrap_or_default(),
            first_run: self.first,
            window: window.state(),
            tabs: book.state(&window.id),
            spaces: book.spaces().to_vec(),
            settings: self.settings.borrow().all(),
        }
    }

    /// The first layout was measured, so the interface is drawn.
    pub fn first_interface(&self) {
        if self.first_interface.get().is_none() {
            self.first_interface.set(start::age());
            log::phase("the interface is drawn");
        }
    }

    pub fn first_page(&self) {
        if self.first_page.get().is_none() {
            self.first_page.set(start::age());
        }
    }
}

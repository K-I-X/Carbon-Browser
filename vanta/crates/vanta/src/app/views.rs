//! Which tabs have a page, and where it is.
use super::*;
use crate::view::View;

impl App {
    pub fn engine(&self) -> Option<Engine> {
        self.engine.borrow().clone()
    }

    pub fn page(&self, tab: &str) -> Option<Rc<Page>> {
        self.pages.borrow().get(tab).cloned()
    }

    pub fn all_pages(&self) -> Vec<Rc<Page>> {
        self.pages.borrow().values().cloned().collect()
    }

    /// The view of any page with these cookies and settings.
    pub fn view_with(&self, profile: &Profile) -> Option<Rc<View>> {
        self.pages.borrow().values().find(|page| page.profile == *profile).map(|page| page.view.clone())
    }

    pub fn active_page(&self, window: &Window) -> Option<Rc<Page>> {
        self.page(&self.active_tab(&window.id)?)
    }

    /// Whose cookies a tab's page uses: everyone's, its Space's own, or a Ghost window's.
    pub fn profile_of(&self, tab: &str) -> Option<Profile> {
        let book = self.book.borrow();
        let tab = book.tab(tab)?;
        if tab.space == GHOST {
            let mut ghost = self.ghost.borrow_mut();
            // A name of its own each time: the last one may still be on its way out.
            return Some(ghost.get_or_insert_with(|| Profile { name: format!("Ghost-{}", vanta_core::new_id()), private: true }).clone());
        }
        let apart = book.spaces().iter().any(|s| s.id == tab.space && s.isolated);
        Some(Profile { name: if apart { format!("Space-{}", tab.space) } else { "Default".into() }, private: false })
    }

    /// The cookies and settings that belong to what this window shows: of all Spaces, or of the Ghost windows.
    pub fn profiles(&self, window: &Window) -> Vec<Profile> {
        if window.ghost {
            return self.active_tab(&window.id).and_then(|tab| self.profile_of(&tab)).into_iter().collect();
        }
        let book = self.book.borrow();
        let apart = book.spaces().iter().filter(|s| s.isolated).map(|s| format!("Space-{}", s.id));
        std::iter::once("Default".to_owned()).chain(apart).map(|name| Profile { name, private: false }).collect()
    }

    /// A tab that was only opened for a file has nothing to show. The last one of its window shows a new tab instead.
    pub fn close_spent(&'static self, tab: &str) {
        let (window, others) = {
            let book = self.book.borrow();
            let Some(own) = book.tab(tab) else { return };
            (own.window.clone(), book.tabs().any(|t| t.id != own.id && t.window == own.window && t.space == own.space && t.snoozed_until.is_none()))
        };
        let tab = tab.to_owned();
        let cmd = match others {
            true => TabsCmd::Close { tabs: vec![tab] },
            false => TabsCmd::Navigate { tab, url: "vanta://newtab".into() },
        };
        if let Err(error) = self.tabs(&window, &cmd) {
            log::error("closing a tab that became a download", &error);
        }
    }

    pub(super) fn step(&'static self, tab: &str, step: PageDo) {
        let here = match &step {
            PageDo::Load(url) => return self.make_page(tab, url.clone(), None),
            PageDo::Unload => {
                if let Some(page) = self.page(tab) {
                    self.places.borrow_mut().insert(tab.into(), (page.view.source(), page.scrolled.get()));
                    self.ways.borrow_mut().insert(tab.into(), page.trail.seen.take());
                }
                return self.drop_page(tab);
            }
            PageDo::Go(url) if is_drawn(url) => return self.drop_page(tab),
            _ => self.page(tab),
        };
        if let Some(page) = here {
            if let Err(error) = page.perform(step) {
                log::error("doing something to a page", &error);
            }
        } else if let Some((_, waiting)) = self.making.borrow_mut().get_mut(tab) {
            waiting.push(step);
        } else if let PageDo::Go(url) = step {
            self.make_page(tab, url, None);
        }
    }

    pub(super) fn make_page(&'static self, tab: &str, url: String, by: Option<NewWindow>) {
        if self.engine.borrow().is_none() {
            // `make_missing_pages` comes by once the engine runs.
            return;
        }
        let (Some(profile), Some(window)) = (self.profile_of(tab), self.window_of(tab)) else { return };
        let (muted, zoom) = self.book.borrow().tab(tab).map_or((false, 1.0), |t| (t.muted, t.zoom));
        let attempt = exec::new_scope();
        self.making.borrow_mut().insert(tab.into(), (attempt, vec![]));
        let tab = tab.to_string();
        exec::spawn(PROGRAM, async move {
            let made = pages::open(&tab, window.handle, profile, &url, by).await;
            let steps = {
                let mut making = self.making.borrow_mut();
                match making.get(&tab) {
                    Some((current, _)) if *current == attempt => making.remove(&tab).map(|(_, steps)| steps),
                    // The tab was closed or unloaded meanwhile.
                    _ => None,
                }
            };
            let Some(steps) = steps else { return };
            match made {
                Ok(page) => {
                    if muted {
                        _ = page.perform(PageDo::Mute(true));
                    }
                    if zoom != 1.0 {
                        _ = page.perform(PageDo::Zoom(zoom));
                    }
                    self.pages.borrow_mut().insert(tab.clone(), page.clone());
                    for step in steps {
                        if let Err(error) = page.perform(step) {
                            log::error("doing something to a page", &error);
                        }
                    }
                    // The tab may be in another window by now.
                    let window = self.book.borrow().tab(&tab).map(|t| t.window.clone());
                    self.settle_pages(&window.unwrap_or_default());
                }
                Err(error) => {
                    log::error("opening a page", &error);
                    self.update(&tab, |t| (t.loading, t.trouble) = (false, Some(Trouble::Crashed)));
                }
            }
        });
    }

    pub(super) fn drop_page(&self, tab: &str) {
        self.making.borrow_mut().remove(tab);
        let page = self.pages.borrow_mut().remove(tab);
        if let Some(page) = page {
            // One that still downloads is kept by its download.
            let downloading = page.downloading();
            if downloading {
                _ = page.view.show(false);
            }
            // It leaves the screen first: a closed page can't be hidden or drawn any more.
            self.arrange_around(tab);
            if !downloading {
                page.view.close();
            }
        }
    }

    pub(super) fn arrange_around(&self, tab: &str) {
        for window in window::all().into_iter().filter(|w| w.reports(tab)) {
            if let Err(error) = window.arrange() {
                log::error("placing pages", &error);
            }
        }
    }

    /// After tabs moved: their pages follow them to this window, and start anew in a Space that is signed in separately.
    pub(super) fn settle_pages(&'static self, window: &str) {
        let Some(window) = window::by_id(window) else { return };
        let tabs = self.book.borrow().window(&window.id).map(|w| w.tabs.clone()).unwrap_or_default();
        for tab in tabs {
            let Some(page) = self.page(&tab) else { continue };
            if self.profile_of(&tab).as_ref() != Some(&page.profile) {
                let url = page.view.source();
                self.drop_page(&tab);
                self.make_page(&tab, url, None);
            } else if let Err(error) = page.move_to(&window) {
                log::error("moving a page to another window", &error);
            }
        }
        if let Err(error) = window.arrange() {
            log::error("placing pages", &error);
        }
    }

    /// A page opens a link elsewhere. A pop-up with a size gets a window of that size, everything else a tab.
    pub fn page_opens(&'static self, opener: &str, size: Option<(f64, f64)>, new: NewWindow) {
        let Some(from) = self.window_of(opener) else { return };
        let background = size.is_none() && from.input.wants_background();
        let place = size.map(|(w, h)| {
            let (scale, at) = (from.scale(), from.spot());
            // What a page asks for is the page; around it comes the window.
            let (w, h) = ((w * from.screen_scale() + 16.0 * scale) as i32, (h * from.screen_scale() + 90.0 * scale) as i32);
            self.next_spot.set(Some(Spot { x: at.x + (at.w - w) / 2, y: at.y + (at.h - h) / 2, w, h, maximized: false, ..at }));
            let space = self.book.borrow().tab(opener).map(|t| t.space.clone());
            let (id, changes) = self.book.borrow_mut().open_window(from.ghost, space.as_deref(), now());
            self.apply(changes);
            Place { window: Some(id), ..Default::default() }
        });
        // The page that opened it may write into it until the engine has really arrived somewhere, so it can't have the
        // address that was only asked for.
        let what = Open { url: "about:blank".into(), opener: Some(opener.into()), background, place };
        let done = {
            let settings = self.settings.borrow();
            self.book.borrow_mut().open(&what, &Ask { window: &from.id, now: now(), settings: &settings })
        };
        self.opened(done, new);
    }

    /// Opens a finished address from a page, as a link does.
    pub fn open_page(&'static self, window: &str, what: Open) -> Result<()> {
        let done = {
            let settings = self.settings.borrow();
            self.book.borrow_mut().open(&what, &Ask { window, now: now(), settings: &settings })
        };
        let done = done.map_err(anyhow::Error::msg)?;
        self.arrivals.borrow_mut().insert(done.reply.as_str().unwrap_or_default().into(), false);
        self.apply(done.changes);
        Ok(())
    }

    pub(super) fn opened(&'static self, done: Result<vanta_core::tabs::Done, String>, new: NewWindow) {
        match done {
            Ok(mut done) => {
                let tab = done.reply.as_str().unwrap_or_default().to_string();
                self.arrivals.borrow_mut().insert(tab.clone(), false);
                // Its page belongs to the page that opened it, so it isn't loaded here.
                done.changes.pages.retain(|(id, step)| !(*id == tab && matches!(step, PageDo::Load(_))));
                self.make_page(&tab, String::new(), Some(new));
                self.apply(done.changes);
            }
            Err(why) => log::line(&format!("a page couldn't open a tab: {why}")),
        }
    }

    /// An icon as the address the interface loads it from. A Ghost window's never reaches the disk.
    pub fn keep_icon(&self, page: &Page, bytes: Vec<u8>) -> String {
        let hash = store::favicons::hash(&bytes);
        let bytes: Rc<[u8]> = bytes.into();
        let known = self.icons.borrow_mut().insert(hash.clone(), bytes.clone()).is_some();
        if !known && !page.profile.private {
            let (name, bytes) = (hash.clone(), bytes.to_vec());
            self.keep("keeping a site's icon", move |db| store::favicons::save(db, &name, &bytes));
        }
        format!("/favicon/{hash}")
    }

    pub async fn icon(&self, hash: &str) -> Option<Rc<[u8]>> {
        if let Some(bytes) = self.icons.borrow().get(hash).cloned() {
            return Some(bytes);
        }
        let name = hash.to_string();
        let bytes: Rc<[u8]> = self.stored(move |db| store::favicons::get(db, &name)).await.ok()??.into();
        self.icons.borrow_mut().insert(hash.into(), bytes.clone());
        Some(bytes)
    }

    /// What the page looks like now, for the tab's card.
    pub async fn keep_picture(&self, page: &Page) {
        match thumbs::take(&page.view).await {
            Ok(picture) if self.page(&page.tab).is_some() => {
                self.pictures.borrow_mut().insert(page.tab.clone(), picture.into());
            }
            Ok(_) => {}
            // A page that hasn't drawn anything yet has none. The card then shows the tab's icon.
            Err(error) => log::error("taking a tab's picture", &error),
        }
    }

    pub fn picture(&self, tab: &str) -> Option<Rc<[u8]>> {
        self.pictures.borrow().get(tab).cloned()
    }

    /// The page shows another address. Ghost windows leave no trace, and a tab that was only loaded again is no visit.
    pub fn visited(&self, page: &Page, url: String, typed: bool) {
        if !page.profile.private {
            self.keep("keeping a visit", move |db| store::history::record(db, &url, "", typed, now()).map(|_| ()));
        }
    }

    /// Work on the database nobody waits for.
    pub fn keep(&self, doing: &'static str, work: impl FnOnce(&mut store::Db) -> Result<(), store::Error> + Send + 'static) {
        self.store.run(work, move |done| {
            if let Err(error) = done {
                log::line(&format!("{doing}: {error}"));
            }
        });
    }

    /// Work on the database, awaited here.
    pub async fn stored<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut store::Db) -> Result<T, store::Error> + Send + 'static,
    ) -> Result<T> {
        let (sender, receiver) = exec::answer();
        self.store.run(work, move |result| sender.send(result));
        Ok(receiver.await??)
    }
}

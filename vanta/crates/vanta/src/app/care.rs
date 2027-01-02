//! When something breaks, when tabs rest, when it ends.
use super::*;

impl App {
    pub fn process_failed(&'static self, kind: COREWEBVIEW2_PROCESS_FAILED_KIND, tab: Option<&str>) {
        if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
            return self.engine_gone();
        }
        let Some((tab, trouble)) = tab.zip(pages::trouble(kind)) else {
            // The engine starts its helpers again by itself.
            return log::line(&format!("a part of the browser engine ended (kind {})", kind.0));
        };
        log::line(&format!("a page's process: {trouble:?}"));
        if trouble == Trouble::Crashed
            && let Some(page) = self.page(tab)
        {
            page.full.set(false);
        }
        self.update(tab, |t| (t.trouble, t.loading) = (Some(trouble), false));
        if trouble == Trouble::Frozen
            && let Some(page) = self.page(tab)
        {
            exec::spawn(PROGRAM, async move {
                // It answers again once it is done with whatever it was doing.
                if page.view.eval("0").await.is_ok() {
                    self.update(&page.tab, |t| t.trouble = t.trouble.filter(|t| *t != Trouble::Frozen));
                }
            });
        }
    }

    /// The whole engine ended, and every view with it. Tabs are VANTA's own, so nothing is lost but what was typed.
    pub(super) fn engine_gone(&'static self) {
        // Every view says so.
        if self.engine.take().is_none() || self.quitting.get() {
            return;
        }
        log::line("the browser engine ended");
        exec::spawn(PROGRAM, async move {
            for window in window::all() {
                window.forget_interface();
            }
            self.making.borrow_mut().clear();
            let pages: Vec<_> = self.pages.borrow_mut().drain().map(|(_, page)| page).collect();
            let shown: Vec<Id> = self.book.borrow().on_screen().into_iter().cloned().collect();
            for page in &pages {
                let on = shown.contains(&page.tab);
                self.update(&page.tab, |t| {
                    t.life = if on { Life::Awake } else { Life::Unloaded };
                    (t.loading, t.can_back, t.can_forward, t.audible, t.camera, t.microphone) = Default::default();
                });
            }
            pages.iter().for_each(|page| page.view.close());
            let recent = {
                let mut all = self.breakdowns.borrow_mut();
                all.retain(|at| at.elapsed() < Duration::from_secs(60));
                all.push(Instant::now());
                all.len()
            };
            if recent > 3 {
                window::alert(None, "The browser engine keeps stopping, so VANTA closes. Your tabs are saved. Restart Windows or repair “Microsoft Edge WebView2 Runtime” in Windows' settings.");
                return self.quit();
            }
            self.start_engine().await;
        });
    }

    pub fn save_soon(&'static self) {
        if self.saving.replace(true) {
            return;
        }
        exec::spawn(PROGRAM, async move {
            exec::sleep(SAVE).await;
            self.saving.set(false);
            let Some(unsaved) = self.book.borrow_mut().unsaved() else { return };
            let rows = unsaved.clone();
            if let Err(error) = self.stored(move |db| store::session::save(db, &rows)).await {
                log::error("saving the open tabs", &error);
                // With the next change they are tried again.
                self.book.borrow_mut().keep_unsaved(&unsaved);
            }
        });
    }

    /// Writes what isn't written yet and waits for it: Windows or VANTA is about to end.
    pub fn save_now(&self) {
        let Some(unsaved) = self.book.borrow_mut().unsaved() else { return };
        let rows = unsaved.clone();
        if let Err(error) = self.store.wait(move |db| store::session::save(db, &rows)) {
            log::line(&format!("saving the open tabs: {error}"));
            self.book.borrow_mut().keep_unsaved(&unsaved);
        }
    }

    /// Windows ends the session: everything is written, and this was no crash.
    pub fn windows_ends(&self) {
        self.save_now();
        self.store.close();
    }

    pub(super) async fn look_after_tabs(&'static self) {
        loop {
            let wake = self.book.borrow().next_wake();
            let until = wake.map_or(LOOK, |at| Duration::from_millis((at - now()).clamp(0.0, LOOK.as_millis() as f64) as u64));
            let before = now();
            exec::sleep(until.max(Duration::from_millis(50))).await;
            // The clock went on and VANTA didn't: the computer was asleep.
            if now() - before > until.as_millis() as f64 + 60_000.0 {
                self.woke.set(now());
            }
            let changes = self.book.borrow_mut().wake_due(now());
            self.apply(changes);
            self.rest().await;
        }
    }

    /// Puts unused tabs to sleep, and unloads what has slept for long.
    pub(super) async fn rest(&'static self) {
        let mut policy = Policy::from(&self.settings.borrow());
        (policy.pressure, policy.woke) = (short_of_memory(), self.woke.get());
        let tired = self.book.borrow().tired(&policy, now());
        for tab in tired {
            self.learn(&tab).await;
        }
        let changes = self.book.borrow_mut().rest(&policy, now());
        self.apply(changes);
    }

    /// Asks a page what it is doing right now.
    pub async fn learn(&self, tab: &str) {
        if let Some(page) = self.page(tab) {
            let facts = page.facts().await;
            self.book.borrow_mut().know(tab, facts, now());
        }
    }

    pub fn quit(&'static self) {
        if self.quitting.replace(true) {
            return;
        }
        exec::spawn(PROGRAM, async move {
            for window in window::all() {
                unsafe { _ = ShowWindow(window.handle, SW_HIDE) };
            }
            self.save_now();
            self.downloads.end();
            let engine = self.engine.take();
            let gone = engine.as_ref().map(Engine::ended);
            self.making.borrow_mut().clear();
            let pages: Vec<_> = self.pages.borrow_mut().drain().map(|(_, page)| page).collect();
            pages.iter().for_each(|page| page.view.close());
            for window in window::all() {
                window.destroy();
            }
            // A start right after this one is quicker when the engine has ended, but sometimes that takes seconds, and the
            // engine writes its last files without VANTA too.
            if let Some(Ok(gone)) = gone {
                _ = exec::within(Duration::from_secs(1), gone).await;
            }
            self.store.close();
            unsafe { PostQuitMessage(0) };
        });
    }

    /// Settings changed: every interface hears of it and the store keeps it.
    pub fn take_settings(&self, change: settings::Change) {
        if change.values.is_empty() {
            return;
        }
        *self.keymap.borrow_mut() = Keymap::from(&self.settings.borrow());
        self.tell_all("settings.changed", &change.values);
        self.search.settings_changed(&change.values);
        if [settings::appearance::MATERIAL.name, settings::accessibility::TEXT_SIZE.name].iter().any(|key| change.values.contains_key(*key)) {
            for window in window::all() {
                if let Err(error) = window.follow_settings() {
                    log::error("changing how the window looks", &error);
                }
            }
        }
        if change.values.contains_key(settings::downloads::FOLDER.name) {
            let interfaces = window::all().into_iter().filter_map(|w| w.interface.borrow().clone());
            for view in self.pages.borrow().values().map(|page| page.view.clone()).chain(interfaces) {
                if let Err(error) = downloads::follow_folder(&view) {
                    log::error("changing where downloads go", &error);
                }
            }
        }
        if [settings::privacy::PASSWORDS.name, settings::privacy::FORMS.name].iter().any(|key| change.values.contains_key(*key)) {
            for page in self.pages.borrow().values() {
                if let Err(error) = page.follow_forms() {
                    log::error("changing what the engine remembers of forms", &error);
                }
            }
        }
        let rows = change.rows;
        self.keep("saving a setting", move |db| store::settings::save(db, &rows));
    }

    #[cfg(feature = "qa")]
    pub fn report(&self) -> serde_json::Value {
        let window = |w: Rc<Window>| {
            let size = w.size();
            serde_json::json!({
                "id": w.id, "handle": w.handle.0 as isize, "scale": w.scale(), "size": [size.w, size.h], "ready": w.ready.get(),
                "state": w.state(), "tabs": self.book.borrow().state(&w.id), "panes": w.on_screen(), "focus": format!("{:?}", w.input.focus()),
                "layout": format!("{:?}", w.layout.borrow()),
            })
        };
        serde_json::json!({
            "windows": window::all().into_iter().map(window).collect::<Vec<_>>(),
            "pages": self.pages.borrow().keys().collect::<Vec<_>>(),
            "engine": self.engine().map(|e| e.processes()),
            "phases": log::PHASES.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone(),
            "firstInterface": self.first_interface.get(), "firstPage": self.first_page.get(),
        })
    }

    /// Goes through the tabs as if they had been unused for that long.
    #[cfg(feature = "qa")]
    pub async fn rest_as_if(&'static self, minutes: f64, pressure: bool) {
        let mut policy = Policy::from(&self.settings.borrow());
        policy.pressure = pressure;
        let later = now() + minutes * 60_000.0;
        let tired = self.book.borrow().tired(&policy, later);
        for tab in tired {
            if let Some(page) = self.page(&tab) {
                let facts = page.facts().await;
                self.book.borrow_mut().know(&tab, facts, later);
            }
        }
        let changes = self.book.borrow_mut().rest(&policy, later);
        self.apply(changes);
    }
}

/// Nine tenths of the computer's memory are in use, where Windows starts to slow down.
fn short_of_memory() -> bool {
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe { GlobalMemoryStatusEx(&mut status) }.is_ok() && status.dwMemoryLoad >= 90
}

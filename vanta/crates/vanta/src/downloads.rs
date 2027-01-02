//! Files on their way to the disk, and the list of them. The engine fetches and checks them; this only asks where they go,
//! watches them and tells the interface.
use crate::{
    app::{app, now},
    com::{flag, text, wide},
    exec::{self, PROGRAM},
    log, notify,
    pages::Page,
    pick::{Pick, pick},
    view::View,
    window::{self, Window},
};
use anyhow::{Context, Result, ensure};
use std::{
    cell::{Cell, RefCell},
    path::{Path, PathBuf},
    rc::Rc,
    time::{Duration, Instant},
};
use vanta_core::{
    api::{
        Id,
        downloads::{Download, DownloadState},
    },
    settings,
    store::downloads as store,
};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::{
    System::Com::*,
    UI::{Shell::*, WindowsAndMessaging::SW_SHOWNORMAL},
};

/// How often one that is going is looked at, and one that waits.
const LOOK: Duration = Duration::from_millis(250);
const WAIT: Duration = Duration::from_secs(1);

/// What this run of VANTA downloads. What is over is in the store, except for Ghost windows.
#[derive(Default)]
pub struct Downloads {
    list: RefCell<Vec<Rc<One>>>,
    /// Files a Ghost window made itself. Elsewhere they are in the store.
    made: RefCell<Vec<Download>>,
    /// The interface has asked for the list, so it can show one. Until then the engine shows its own.
    shown: Cell<bool>,
}

struct One {
    private: bool,
    tab: Id,
    operation: ICoreWebView2DownloadOperation,
    /// The engine ends a download with the page it came from, so the page stays until it is done, even without its tab.
    page: RefCell<Option<Rc<Page>>>,
    now: RefCell<Download>,
}

impl Downloads {
    /// Something from this page is still on its way.
    pub fn from(&self, page: &Page) -> bool {
        self.list.borrow().iter().any(|one| one.page.borrow().as_ref().is_some_and(|p| std::ptr::eq(&**p, page)))
    }

    /// How many are still on their way, all of them or only those of Ghost windows.
    pub fn going(&self, private: bool) -> usize {
        self.list.borrow().iter().filter(|one| (one.private || !private) && one.goes()).count()
    }

    fn one(&self, id: &str, window: &Window) -> Option<Rc<One>> {
        self.list.borrow().iter().find(|one| one.private == window.ghost && one.now.borrow().id == id).cloned()
    }

    fn drop_one(&self, one: &Rc<One>) {
        let gone = self.list.borrow_mut().extract_if(.., |o| Rc::ptr_eq(o, one)).next();
        drop(gone);
    }

    /// The last Ghost window is gone, and what it was downloading ends with it.
    pub fn forget_ghost(&self) {
        let gone: Vec<_> = self.list.borrow_mut().extract_if(.., |one| one.private).collect();
        gone.iter().for_each(|one| one.stop());
        self.made.take();
    }

    /// VANTA ends. What had arrived of them is deleted; the list says so the next time.
    pub fn end(&self) {
        let all = self.list.take();
        all.iter().for_each(|one| one.stop());
    }

    pub async fn all(&self, window: &Window) -> Result<Vec<Download>> {
        self.shown.set(true);
        let mine = |one: &&Rc<One>| one.private == window.ghost;
        let mut all: Vec<Download> = self.list.borrow().iter().filter(mine).map(|one| one.now.borrow().clone()).collect();
        // The person is still being asked where it goes.
        all.retain(|d| !d.name.is_empty());
        if window.ghost {
            all.extend(self.made.borrow().iter().cloned());
        } else {
            let kept = app().stored(store::all).await?;
            let new: Vec<_> = kept.into_iter().filter(|kept| all.iter().all(|d| d.id != kept.id)).collect();
            all.extend(new);
        }
        all.sort_by(|a, b| b.started.total_cmp(&a.started));
        // A folder on a computer that is switched off takes its time to say so.
        exec::thread(move || {
            all.iter_mut().filter(|d| d.state == DownloadState::Done).for_each(|d| d.missing = !Path::new(&d.path).exists());
            all
        })
        .await
    }

    async fn file(&self, id: &str, window: &Window) -> Result<PathBuf> {
        let done = self.all(window).await?.into_iter().find(|d| d.id == id).context("That download isn't on the list any more.")?;
        ensure!(done.state == DownloadState::Done, "{} isn't there yet.", done.name);
        ensure!(!done.missing, "{} was moved or deleted.", done.name);
        Ok(done.path.into())
    }

    /// Opens the file as Windows would, with the warnings Windows has for what comes from the web.
    pub async fn open(&self, id: &str, window: &Window) -> Result<()> {
        let path = wide(self.file(id, window).await?);
        shell(move || unsafe {
            let done = ShellExecuteW(None, None, path.ptr(), None, None, SW_SHOWNORMAL).0 as isize;
            ensure!(done > 32, "Windows couldn't open it ({done}).");
            Ok(())
        })
        .await
    }

    /// Shows the file in its folder.
    pub async fn show(&self, id: &str, window: &Window) -> Result<()> {
        show(self.file(id, window).await?).await
    }

    pub fn pause(&self, id: &str, window: &Window) -> Result<()> {
        let one = self.one(id, window).filter(|one| one.goes()).context("It isn't on its way.")?;
        unsafe { one.operation.Pause()? };
        one.look(0.0);
        Ok(())
    }

    pub fn resume(&self, id: &str, window: &Window) -> Result<()> {
        const OVER: &str = "It can't go on. Download it again from its page.";
        let one = self.one(id, window).context(OVER)?;
        let waits = one.goes();
        if unsafe { one.operation.Resume() }.is_err() {
            one.now.borrow_mut().can_resume = false;
            one.tell();
            anyhow::bail!(OVER);
        }
        if !waits {
            *one.page.borrow_mut() = app().page(&one.tab);
            one.now.borrow_mut().ended = None;
            exec::spawn(PROGRAM, watch(one.clone()));
        }
        one.look(0.0);
        Ok(())
    }

    pub fn cancel(&self, id: &str, window: &Window) -> Result<()> {
        let one = self.one(id, window).context("It isn't on its way any more.")?;
        unsafe { one.operation.Cancel()? };
        one.end(DownloadState::Cancelled, None);
        Ok(())
    }

    /// Puts a file VANTA made from a page on the list, such as a picture of it.
    pub fn made(&self, page: &Page, path: &Path, size: f64) -> Download {
        let url = page.view.source();
        let file = Download {
            id: vanta_core::new_id(),
            page: url.clone(),
            url,
            name: path.file_name().unwrap_or_default().to_string_lossy().into(),
            path: path.to_string_lossy().into(),
            state: DownloadState::Done,
            received: size,
            total: Some(size),
            started: now(),
            ended: Some(now()),
            ..Default::default()
        };
        if page.profile.private {
            self.made.borrow_mut().push(file.clone());
        } else {
            let kept = file.clone();
            app().keep("keeping a file on the list", move |db| store::save(db, &kept));
        }
        tell("downloads.changed", &file, page.profile.private);
        file
    }

    /// Takes them off the list, except those still on their way.
    pub async fn remove(&self, mut ids: Vec<Id>, window: &Window) -> Result<()> {
        ids.retain(|id| !self.one(id, window).is_some_and(|one| one.goes()));
        let gone: Vec<_> = self.list.borrow_mut().extract_if(.., |one| one.private == window.ghost && ids.contains(&one.now.borrow().id)).collect();
        drop(gone);
        if window.ghost {
            self.made.borrow_mut().retain(|d| !ids.contains(&d.id));
        } else {
            let ids = ids.clone();
            app().stored(move |db| store::remove(db, &ids)).await?;
        }
        tell("downloads.removed", &ids, window.ghost);
        Ok(())
    }
}

fn tell(event: &str, data: &impl serde::Serialize, private: bool) {
    for window in window::all().into_iter().filter(|w| w.ghost == private) {
        window.send(event, data);
    }
}

async fn show(file: PathBuf) -> Result<()> {
    shell(move || unsafe {
        let item = ILCreateFromPathW(wide(file).ptr());
        let done = SHOpenFolderAndSelectItems(item, None, 0);
        ILFree(Some(item));
        Ok(done?)
    })
    .await
}

/// Windows' shell may take its time and may ask things, so it gets a thread of its own.
async fn shell(work: impl FnOnce() -> Result<()> + Send + 'static) -> Result<()> {
    exec::thread(move || {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
        let done = work();
        unsafe { CoUninitialize() };
        done
    })
    .await?
}

/// Where downloads go: the folder the person chose, or Windows' own.
pub fn folder() -> Result<PathBuf> {
    let chosen = app().settings.borrow().get(&settings::downloads::FOLDER);
    if !chosen.is_empty() {
        return Ok(chosen.into());
    }
    unsafe {
        let name = SHGetKnownFolderPath(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None)?;
        let path = name.to_string();
        CoTaskMemFree(Some(name.0 as _));
        Ok(path?.into())
    }
}

/// Tells the view's profile where files go. It names them, and makes the folder when it is gone.
pub fn follow_folder(view: &View) -> Result<()> {
    let folder = wide(folder()?);
    unsafe { view.core.Profile()?.SetDefaultDownloadFolderPath(folder.ptr())? };
    Ok(())
}

/// A page sends a file, or the interface does when there is none: then it was made here and has no address to go back to.
pub fn starting(page: Option<Rc<Page>>, private: bool, args: ICoreWebView2DownloadStartingEventArgs) -> Result<()> {
    let list = &app().downloads;
    let operation = unsafe { args.DownloadOperation()? };
    if list.shown.get() {
        unsafe { args.SetHandled(true)? };
    }
    let path = PathBuf::from(text(|t| unsafe { args.ResultFilePath(t) }));
    let one = Rc::new(One {
        private,
        tab: page.as_ref().map(|page| page.tab.clone()).unwrap_or_default(),
        now: RefCell::new(Download {
            id: vanta_core::new_id(),
            // An address can carry the whole file in itself.
            url: page.as_ref().map(|_| text(|t| unsafe { operation.Uri(t) }).chars().take(2000).collect()).unwrap_or_default(),
            page: page.as_ref().map(|page| page.view.source()).unwrap_or_default(),
            state: DownloadState::Going,
            started: now(),
            ..Default::default()
        }),
        operation,
        page: RefCell::new(page),
    });
    list.list.borrow_mut().push(one.clone());
    // "Save page as" has already asked: what it saves lies elsewhere than the engine would put it.
    // shortcut: a page saved into the very folder for downloads is asked about twice, until the engine tells the two apart
    let asks = app().settings.borrow().get(&settings::downloads::ASK) && path.parent().map(Path::to_path_buf) == folder().ok();
    if !asks {
        return one.begin(&path);
    }
    let deferral = unsafe { args.GetDeferral()? };
    exec::spawn(PROGRAM, async move {
        let window = window::all().into_iter().find(|w| w.focused());
        let name = Path::new(path.file_name().unwrap_or_default());
        let done = match pick(window.as_deref(), Pick::Save(name.into()), path.parent()).await {
            Ok(Some(path)) => unsafe { args.SetResultFilePath(wide(&path).ptr()) }.map_err(Into::into).and_then(|()| one.begin(&path)),
            Ok(None) => {
                app().downloads.drop_one(&one);
                unsafe { args.SetCancel(true) }.map_err(Into::into)
            }
            Err(error) => {
                log::error("asking where to save a file", &error);
                one.begin(&path)
            }
        };
        if let Err(error) = done {
            log::error("starting a download", &error);
        }
        _ = unsafe { deferral.Complete() };
    });
    Ok(())
}

/// What the engine's words mean, and why it failed as a sentence. What the engine's own check refuses stays refused.
fn meaning(state: COREWEBVIEW2_DOWNLOAD_STATE, why: COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON) -> (DownloadState, Option<&'static str>) {
    use DownloadState::*;
    if state == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
        return (Done, None);
    }
    if state == COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS {
        return (Going, None);
    }
    let problem = match why {
        // A pause is reported as an interruption too.
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED => return (Paused, None),
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED => return (Cancelled, None),
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_MALICIOUS | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_SECURITY_CHECK_FAILED => {
            "The security check found it dangerous, so it wasn't kept."
        }
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_BLOCKED_BY_POLICY => "This computer's rules don't allow this file.",
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_NO_SPACE => "There is no room left on the disk.",
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_ACCESS_DENIED => "VANTA isn't allowed to write in that folder.",
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_NAME_TOO_LONG => "The file's name is too long for Windows.",
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_TOO_LARGE => "The file is too large for that disk.",
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_NETWORK_FAILED
        | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_NETWORK_TIMEOUT
        | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_NETWORK_DISCONNECTED
        | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_SERVER_CONTENT_LENGTH_MISMATCH
        | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_NETWORK_SERVER_DOWN => "The connection broke off.",
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_SERVER_UNAUTHORIZED | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_SERVER_FORBIDDEN => {
            "The website doesn't let you have it. You may have to sign in first."
        }
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_SERVER_CERTIFICATE_PROBLEM => "The website's connection isn't safe, so it was stopped.",
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_SERVER_FAILED
        | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_SERVER_BAD_CONTENT
        | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_SERVER_UNEXPECTED_RESPONSE => "The website didn't send the file.",
        _ => "It couldn't be downloaded.",
    };
    (Failed, Some(problem))
}

impl One {
    /// It is on its way or waits for the person.
    fn goes(&self) -> bool {
        matches!(self.now.borrow().state, DownloadState::Going | DownloadState::Paused)
    }

    fn begin(self: &Rc<Self>, path: &Path) -> Result<()> {
        {
            let mut now = self.now.borrow_mut();
            now.name = path.file_name().unwrap_or_default().to_string_lossy().into();
            now.path = path.to_string_lossy().into();
        }
        self.look(0.0);
        exec::spawn(PROGRAM, watch(self.clone()));
        Ok(())
    }

    /// Ends it together with its window. In the store it stays as one that was cut off.
    fn stop(&self) {
        if self.goes() {
            self.now.borrow_mut().state = DownloadState::Failed;
            _ = unsafe { self.operation.Cancel() };
        }
    }

    fn tell(&self) {
        tell("downloads.changed", &*self.now.borrow(), self.private);
    }

    /// Takes over what the engine says. `seconds` since the last look give the speed.
    fn look(self: &Rc<Self>, seconds: f64) {
        let (mut state, mut why) = Default::default();
        let (mut received, mut total) = (0, 0);
        let asked = unsafe {
            self.operation
                .State(&mut state)
                .and_then(|()| self.operation.InterruptReason(&mut why))
                .and_then(|()| self.operation.BytesReceived(&mut received))
                .and_then(|()| self.operation.TotalBytesToReceive(&mut total))
        };
        if asked.is_err() {
            return self.end(DownloadState::Failed, Some("The browser engine stopped."));
        }
        let (state, problem) = meaning(state, why);
        let before = self.now.borrow().clone();
        {
            let mut now = self.now.borrow_mut();
            now.state = state;
            now.total = (total > 0).then_some(total as f64);
            now.can_resume = state == DownloadState::Paused;
            let arrived = (received as f64 - now.received).max(0.0);
            now.received = received as f64;
            now.speed = match state {
                // A little of the speed before, or the number would jump about.
                DownloadState::Going if seconds > 0.0 => 0.6 * now.speed + 0.4 * arrived / seconds,
                DownloadState::Going => now.speed,
                _ => 0.0,
            };
            if now.speed < 1.0 {
                now.speed = 0.0;
            }
        }
        if !self.goes() {
            return self.end(state, problem);
        }
        if *self.now.borrow() != before {
            self.tell();
        }
        if before.state != state || before.received == 0.0 {
            self.keep();
        }
    }

    fn keep(&self) {
        if !self.private {
            let now = self.now.borrow().clone();
            app().keep("keeping a download", move |db| store::save(db, &now));
        }
    }

    fn end(self: &Rc<Self>, state: DownloadState, problem: Option<&str>) {
        // One that broke off can go on for as long as the page it came from is open.
        let open = app().page(&self.tab).is_some();
        let can_resume = state == DownloadState::Failed && open && flag(|f| unsafe { self.operation.CanResume(f) });
        {
            let mut now = self.now.borrow_mut();
            (now.state, now.problem, now.can_resume) = (state, problem.map(Into::into), can_resume);
            (now.speed, now.ended) = (0.0, Some(crate::app::now()));
        }
        self.tell();
        self.keep();
        if !self.private && !can_resume {
            app().downloads.drop_one(self);
        }
        // The page may go now, when its tab has.
        drop(self.page.take());
        if state == DownloadState::Done && app().settings.borrow().get(&settings::downloads::NOTIFY) && !window::all().iter().any(|w| w.focused()) {
            let (name, path) = (self.now.borrow().name.clone(), self.now.borrow().path.clone());
            notify::show("Download finished", if self.private { "" } else { &name }, move || {
                let path = path.clone();
                exec::spawn(PROGRAM, async move {
                    if let Err(error) = show(path.into()).await {
                        log::error("showing a downloaded file", &error);
                    }
                });
            });
        }
    }
}

async fn watch(one: Rc<One>) {
    let mut last = Instant::now();
    while one.goes() {
        let waits = one.now.borrow().state == DownloadState::Paused;
        exec::sleep(if waits { WAIT } else { LOOK }).await;
        if one.goes() {
            one.look(last.elapsed().as_secs_f64());
        }
        last = Instant::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pause_is_no_failure_and_danger_is_said() {
        let interrupted = |why| meaning(COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED, why);
        assert_eq!(interrupted(COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED), (DownloadState::Paused, None));
        assert_eq!(interrupted(COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED), (DownloadState::Cancelled, None));
        let (state, problem) = interrupted(COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_MALICIOUS);
        assert!(state == DownloadState::Failed && problem.is_some_and(|p| p.contains("dangerous")));
        assert!(interrupted(COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_SERVER_NO_RANGE).1.is_some());
    }
}

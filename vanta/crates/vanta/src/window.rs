//! One browser window: a borderless native window with the interface and the pages drawn in it.
use crate::{
    access,
    app::app,
    com::wide,
    drop::DropTarget,
    exec::{self, Scope},
    input::Input,
    log,
    pages::Page,
    place::{self, Size},
    scene::{self, Edges, Scene},
    view::View,
};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    sync::Once,
    time::{Duration, Instant},
};
use vanta_core::api::{
    Id, Rect,
    window::{LayoutReport, WindowState},
};
use webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC;
use vanta_core::{
    route::Target,
    settings::{accessibility, appearance},
};
use windows::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::{
        Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
        LibraryLoader::GetModuleHandleW,
        Ole::{RegisterDragDrop, RevokeDragDrop},
    },
    UI::{
        Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
        Controls::MARGINS,
        HiDpi::*,
        Shell::*,
        WindowsAndMessaging::*,
    },
};
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("VantaWindow");
/// The smallest window, in CSS pixels.
const SMALLEST: (f64, f64) = (420.0, 320.0);

/// Where a window was, for the next start. In screen pixels, as if it weren't maximized.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub maximized: bool,
    #[serde(default)]
    pub look: Look,
}

/// What Windows needs to know of the theme the interface wears.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub dark: bool,
    /// The colour behind everything, as 0xRRGGBB.
    pub page: u32,
}

impl Default for Look {
    /// Obsidian, the theme VANTA comes with.
    fn default() -> Self {
        Self { dark: true, page: 0x09090b }
    }
}

pub struct Window {
    pub handle: HWND,
    pub id: Id,
    pub ghost: bool,
    /// Its tasks. They end with it.
    pub scope: Scope,
    pub scene: Scene,
    pub input: Input,
    pub interface: RefCell<Option<Rc<View>>>,
    /// Windows' menu for a window: move, size, close.
    menu: HMENU,
    pub look: Cell<Look>,
    /// The interface hasn't drawn anything yet, so the window is painted in the colour it will have.
    bare: Cell<bool>,
    /// How much larger than usual the interface is drawn, as the person chose it.
    interface_size: Cell<f64>,
    /// Since when keys are left to the interface, which records a shortcut.
    recording: Cell<Option<Instant>>,
    /// The interface has asked for its `Boot`, so it can hear events.
    pub ready: Cell<bool>,
    pub layout: RefCell<LayoutReport>,
    /// The pages on screen, in the order of the report.
    pub showing: RefCell<Vec<Rc<Page>>>,
    /// The pages drawn small, as live previews.
    small: RefCell<Vec<Rc<Page>>>,
    backdrop: Cell<bool>,
    /// What to go back to when full screen ends.
    before_fullscreen: Cell<Option<WINDOWPLACEMENT>>,
    pub fullscreen: Cell<bool>,
    page_fullscreen: Cell<bool>,
    /// The page it has the whole screen for.
    full_page: RefCell<Weak<Page>>,
    last_state: RefCell<Option<WindowState>>,
}

thread_local! {
    static OPEN: RefCell<Vec<Rc<Window>>> = RefCell::default();
}

pub fn all() -> Vec<Rc<Window>> {
    OPEN.with_borrow(Clone::clone)
}

pub fn find(handle: HWND) -> Option<Rc<Window>> {
    OPEN.with_borrow(|o| o.iter().find(|w| w.handle == handle).cloned())
}

pub fn by_id(id: &str) -> Option<Rc<Window>> {
    OPEN.with_borrow(|o| o.iter().find(|w| w.id == id).cloned())
}

fn pixels(css: f64, dpi: u32) -> i32 {
    (css * dpi as f64 / 96.0).round() as i32
}

fn attribute<T>(window: HWND, which: DWMWINDOWATTRIBUTE, value: T) -> bool {
    unsafe { DwmSetWindowAttribute(window, which, (&raw const value).cast(), size_of::<T>() as u32) }.is_ok()
}

fn monitor_of(handle: HWND) -> MONITORINFO {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { _ = GetMonitorInfoW(MonitorFromWindow(handle, MONITOR_DEFAULTTONEAREST), &mut info) };
    info
}

/// `spot`, moved onto a screen that is there now; or a comfortable window on the screen with the mouse.
fn starting_place(spot: Option<Spot>) -> Spot {
    unsafe {
        let mut mouse = POINT::default();
        _ = GetCursorPos(&mut mouse);
        let monitor = match spot {
            Some(s) => {
                let at = RECT { left: s.x, top: s.y, right: s.x + s.w, bottom: s.y + s.h };
                MonitorFromRect(&at, MONITOR_DEFAULTTONEAREST)
            }
            None => MonitorFromPoint(mouse, MONITOR_DEFAULTTOPRIMARY),
        };
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        _ = GetMonitorInfoW(monitor, &mut info);
        let (mut dpi, mut same) = (96, 96);
        _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same);
        let work = info.rcWork;
        let (width, height) = (work.right - work.left, work.bottom - work.top);
        let mut spot = spot.unwrap_or_else(|| {
            let (w, h) = (pixels(1280.0, dpi).min(width * 9 / 10), pixels(820.0, dpi).min(height * 9 / 10));
            let look = all().first().map(|w| w.look.get()).unwrap_or_default();
            Spot { x: work.left + (width - w) / 2, y: work.top + (height - h) / 2, w, h, maximized: false, look }
        });
        spot.w = spot.w.clamp(pixels(SMALLEST.0, dpi), width.max(pixels(SMALLEST.0, dpi)));
        spot.h = spot.h.clamp(pixels(SMALLEST.1, dpi), height.max(pixels(SMALLEST.1, dpi)));
        // Enough of the title bar stays on the screen to take hold of.
        spot.x = spot.x.clamp(work.left - spot.w / 2, work.right - spot.w / 2);
        spot.y = spot.y.clamp(work.top, (work.bottom - spot.h / 2).max(work.top));
        spot
    }
}

impl Window {
    pub fn open(id: Id, ghost: bool, spot: Option<Spot>) -> Result<Rc<Self>> {
        static REGISTER: Once = Once::new();
        unsafe {
            let program = GetModuleHandleW(None)?;
            REGISTER.call_once(|| {
                let class = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    style: CS_DBLCLKS,
                    lpfnWndProc: Some(procedure),
                    hInstance: program.into(),
                    hIcon: LoadIconW(Some(program.into()), PCWSTR(1 as _)).unwrap_or_default(),
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: CLASS,
                    ..Default::default()
                };
                RegisterClassExW(&class);
            });
            let spot = starting_place(spot);
            let handle = CreateWindowExW(
                // Nothing is drawn by the window itself, so Windows' own material shows wherever the interface is see-through.
                WS_EX_NOREDIRECTIONBITMAP,
                CLASS,
                w!("VANTA"),
                WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
                spot.x,
                spot.y,
                spot.w,
                spot.h,
                None,
                None,
                Some(program.into()),
                None,
            )
            .context("Windows couldn't open a window")?;
            // With a system menu of its own the compositor draws Windows' three buttons too, and they show through the
            // interface wherever it is see-through. So the menu is taken out first, and `system_menu` shows it.
            let menu = GetSystemMenu(handle, false);
            SetWindowLongW(handle, GWL_STYLE, (GetWindowLongW(handle, GWL_STYLE) as u32 & !WS_SYSMENU.0) as i32);
            let window = Rc::new(Self {
                menu,
                handle,
                id,
                ghost,
                scope: exec::new_scope(),
                scene: Scene::new(handle)?,
                input: Input::default(),
                interface: RefCell::default(),
                look: Cell::new(spot.look),
                bare: Cell::new(true),
                interface_size: Cell::new(1.0),
                recording: Cell::default(),
                ready: Cell::default(),
                layout: RefCell::default(),
                showing: RefCell::default(),
                small: RefCell::default(),
                backdrop: Cell::default(),
                before_fullscreen: Cell::default(),
                fullscreen: Cell::default(),
                page_fullscreen: Cell::default(),
                full_page: RefCell::default(),
                last_state: RefCell::default(),
            });
            OPEN.with_borrow_mut(|o| o.push(window.clone()));
            window.dress();
            let target: windows::Win32::System::Ole::IDropTarget = DropTarget::new(handle).into();
            RegisterDragDrop(handle, &target).context("Nothing can be dropped on the window")?;
            // The frame was measured before the window was known here.
            SetWindowPos(handle, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE)?;
            _ = ShowWindow(handle, if spot.maximized { SW_SHOWMAXIMIZED } else { SW_SHOW });
            Ok(window)
        }
    }

    pub fn spawn(self: &Rc<Self>, doing: &'static str, work: impl Future<Output = Result<()>> + 'static) {
        exec::spawn(self.scope, async move {
            if let Err(error) = work.await {
                log::error(doing, &error);
            }
        });
    }

    pub fn dpi(&self) -> u32 {
        unsafe { GetDpiForWindow(self.handle) }.max(96)
    }

    /// How many pixels one of the interface's own is.
    pub fn scale(&self) -> f64 {
        self.screen_scale() * self.interface_size.get()
    }

    /// The same for a web page, which has its own zoom.
    pub fn screen_scale(&self) -> f64 {
        self.dpi() as f64 / 96.0
    }

    /// The interface wears another theme.
    pub fn wear(&self, look: Look) {
        if self.look.replace(look) != look {
            self.dress();
            app().window_moved(self);
        }
    }

    /// The settings that change the window itself may have changed.
    pub fn follow_settings(self: &Rc<Self>) -> Result<()> {
        self.dress();
        self.tell();
        let interface = self.interface.borrow().clone();
        if let Some(view) = interface {
            view.scale(self.scale())?;
        }
        self.arrange()
    }

    /// Leaves every key to the interface, for half a minute at most.
    pub fn record(&self, on: bool) {
        self.recording.set(on.then(Instant::now));
    }

    pub fn recording(&self) -> bool {
        self.recording.get().is_some_and(|since| since.elapsed() < Duration::from_secs(30))
    }

    pub fn maximized(&self) -> bool {
        unsafe { IsZoomed(self.handle) }.as_bool()
    }

    pub fn minimized(&self) -> bool {
        unsafe { IsIconic(self.handle) }.as_bool()
    }

    pub fn focused(&self) -> bool {
        unsafe { GetForegroundWindow() == self.handle }
    }

    pub fn covers_screen(&self) -> bool {
        self.fullscreen.get() || self.page_fullscreen.get()
    }

    /// Rounded corners, and what is behind the interface: Windows' material, or a plain colour until there is an interface.
    fn dress(&self) {
        let (size, wish) = {
            let settings = app().settings.borrow();
            (settings.get(&accessibility::TEXT_SIZE), settings.get(&appearance::MATERIAL))
        };
        self.interface_size.set(size / 100.0);
        let Look { dark, page } = self.look.get();
        unsafe {
            attribute(self.handle, DWMWA_USE_IMMERSIVE_DARK_MODE, windows::core::BOOL(dark.into()));
            // Windows counts colours the other way round.
            let paint = if self.bare.get() { page.swap_bytes() >> 8 } else { DWMWA_COLOR_DEFAULT };
            attribute(self.handle, DWMWA_CAPTION_COLOR, paint);
            let contrast = high_contrast();
            // Square when it covers the screen, or the corners would show what is behind.
            let corners = if self.covers_screen() { DWMWCP_DONOTROUND } else { DWMWCP_ROUND };
            attribute(self.handle, DWMWA_WINDOW_CORNER_PREFERENCE, corners);
            let plain = contrast || wish == "none";
            let material = match wish.as_str() {
                _ if plain || self.bare.get() => DWMSBT_NONE,
                "acrylic" => DWMSBT_TRANSIENTWINDOW,
                _ => DWMSBT_MAINWINDOW,
            };
            let set = attribute(self.handle, DWMWA_SYSTEMBACKDROP_TYPE, material);
            self.backdrop.set(set && !plain);
            // The material reaches under the whole window, not only the title bar.
            let all = MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 };
            _ = DwmExtendFrameIntoClientArea(self.handle, &all);
        }
    }

    pub fn state(&self) -> WindowState {
        WindowState {
            id: self.id.clone(),
            ghost: self.ghost,
            focused: self.focused(),
            maximized: self.maximized(),
            fullscreen: self.fullscreen.get(),
            page_fullscreen: self.page_fullscreen.get(),
            backdrop: self.backdrop.get(),
            reduced_motion: !animations(),
            high_contrast: high_contrast(),
        }
    }

    /// Tells the interface when something about the window itself changed.
    pub fn tell(&self) {
        let state = self.state();
        if self.last_state.borrow().as_ref() == Some(&state) {
            return;
        }
        self.send("window.state", &state);
        *self.last_state.borrow_mut() = Some(state);
    }

    /// An event for this window's interface.
    pub fn send(&self, name: &str, data: &impl Serialize) {
        let interface = self.interface.borrow().clone();
        let Some(view) = interface.filter(|_| self.ready.get()) else { return };
        let sent = serde_json::to_value(data)
            .map_err(anyhow::Error::from)
            .and_then(|data| Ok(serde_json::to_string(&vanta_core::api::Outgoing::Event { ev: name, data })?))
            .and_then(|json| view.post(&json));
        if let Err(error) = sent {
            log::error("sending an event to the interface", &error);
        }
    }

    pub fn size(&self) -> Size {
        let mut r = RECT::default();
        unsafe { _ = GetClientRect(self.handle, &mut r) };
        let scale = self.scale();
        Size { w: r.right as f64 / scale, h: r.bottom as f64 / scale }
    }

    pub fn edges(&self, r: &Rect) -> Edges {
        let s = self.scale();
        let at = |v: f64| (v * s).round() as i32;
        Edges { left: at(r.x), top: at(r.y), right: at(r.x + r.w), bottom: at(r.y + r.h) }
    }

    /// The interface says where things are.
    pub fn take_layout(self: &Rc<Self>, report: LayoutReport) -> Result<()> {
        *self.layout.borrow_mut() = report;
        if self.bare.replace(false) {
            self.dress();
        }
        self.arrange()
    }

    /// Puts every view where it belongs: after a new report, a new size, or a page that came or went.
    pub fn arrange(self: &Rc<Self>) -> Result<()> {
        if self.minimized() {
            return Ok(());
        }
        let size = self.size();
        let interface = self.interface.borrow().clone();
        if let Some(view) = &interface {
            view.place(self.edges(&Rect { x: 0.0, y: 0.0, w: size.w, h: size.h }), 0.0, 1.0)?;
        }
        let panes = {
            let report = self.layout.borrow();
            place::stretch(&report.panes, Size { w: report.width, h: report.height }, size)
        };
        let mut showing = Vec::new();
        for pane in &panes {
            // A tab that moved to another window is still in this one's last report.
            let Some(page) = app().page(&pane.tab).filter(|p| p.is_in(self)) else { continue };
            page.view.scale(self.screen_scale())?;
            page.view.place(self.edges(&pane.rect), (pane.radius * self.scale()) as f32, pane.opacity as f32)?;
            showing.push(page);
        }
        let has = |list: &[Rc<Page>], page: &Rc<Page>| list.iter().any(|p| Rc::ptr_eq(p, page));
        let previews = self.layout.borrow().previews.clone();
        let usual = panes.first().map(|p| self.edges(&p.rect)).unwrap_or_default();
        let mut small = Vec::new();
        for pane in &previews {
            // A page can't be on the screen twice, so one that is there already has no live preview.
            let page = app().page(&pane.tab).filter(|p| p.is_in(self) && !has(&showing, p) && !has(&small, p));
            let Some(page) = page else { continue };
            let radius = (pane.radius * self.scale()) as f32;
            page.view.scale(self.screen_scale())?;
            page.view.place_small(self.edges(&pane.rect), usual, radius, pane.opacity as f32)?;
            small.push(page);
        }
        let before = self.showing.replace(showing.clone());
        let small_before = self.small.replace(small.clone());
        let equal = |a: &[Rc<Page>], b: &[Rc<Page>]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| Rc::ptr_eq(a, b));
        let same = equal(&before, &showing);
        if !same || !equal(&small_before, &small) {
            self.scene.show_pages(showing.iter().map(|p| &p.view.layer), small.iter().map(|p| &p.view.layer))?;
            for page in before.iter().filter(|p| !has(&showing, p) && !has(&small, p)) {
                self.hide_soon(page.clone(), true);
            }
            for page in small_before.into_iter().filter(|p| !has(&showing, p) && !has(&small, p)) {
                self.hide_soon(page, false);
            }
            for page in showing.iter().chain(&small) {
                page.view.show(true)?;
            }
        }
        scene::commit()?;
        if !same {
            self.input.pages_changed(self);
            // The tab in use came on the screen: the keyboard goes along.
            let active = app().active_page(self);
            if let Some(page) = active
                && showing.iter().any(|p| Rc::ptr_eq(p, &page))
                && !before.iter().any(|p| Rc::ptr_eq(p, &page))
            {
                self.input.give(self, Target::Page(page.tab.clone()))?;
            }
        }
        Ok(())
    }

    /// Another tab is in use. Its page gets the keyboard once it is on the screen; VANTA's own pages are the interface's.
    pub fn follow_active(self: &Rc<Self>) {
        if app().active_page(self).is_none()
            && let Err(error) = self.input.give(self, Target::Interface)
        {
            log::error("moving the keyboard", &error);
        }
    }

    /// Takes a last picture of it, or waits a little: the next card may want the same page again right away, and stopping
    /// and starting it costs more than waiting.
    fn hide_soon(&self, page: Rc<Page>, picture: bool) {
        exec::spawn(exec::PROGRAM, async move {
            if page.view.is_closed() {
                return;
            }
            if picture {
                app().keep_picture(&page).await;
            } else {
                exec::sleep(Duration::from_millis(300)).await;
            }
            // It may be on screen again by now, perhaps in another window.
            let used = |list: &RefCell<Vec<Rc<Page>>>| list.borrow().iter().any(|p| Rc::ptr_eq(p, &page));
            if page.view.is_closed() || all().iter().any(|w| used(&w.showing) || used(&w.small)) {
                return;
            }
            if let Err(error) = page.view.show(false) {
                log::error("hiding a page", &error);
            }
        });
    }

    /// The last report shows this tab.
    pub fn reports(&self, tab: &str) -> bool {
        let layout = self.layout.borrow();
        layout.panes.iter().chain(&layout.previews).any(|p| p.tab == tab)
    }

    /// The interface's view broke down. Another one can take its place.
    pub fn forget_interface(&self) {
        self.ready.set(false);
        *self.layout.borrow_mut() = LayoutReport::default();
        self.showing.take();
        self.small.take();
        self.input.forget();
        self.close_interface();
    }

    fn close_interface(&self) {
        if let Some(view) = self.interface.take() {
            view.close();
        }
    }

    pub fn toggle_fullscreen(self: &Rc<Self>) -> Result<()> {
        if self.page_fullscreen.get() {
            // F11 gets a person out of any full screen, also out of that of a page that hangs.
            self.end_full_page();
            return Ok(());
        }
        self.set_fullscreen(Some(!self.fullscreen.get()), None)
    }

    /// A page wants the whole screen, or has given it back. Only the one in front may have it.
    pub async fn full_screen_of(self: &Rc<Self>, page: &Rc<Page>) -> Result<()> {
        if !page.full.get() {
            self.follow_full_page();
            return Ok(());
        }
        if !self.has_in_front(page) {
            return page.leave_full_screen().await;
        }
        *self.full_page.borrow_mut() = Rc::downgrade(page);
        self.set_fullscreen(None, Some(true))
    }

    fn has_in_front(&self, page: &Rc<Page>) -> bool {
        page.is_in(self) && app().active_page(self).is_some_and(|front| Rc::ptr_eq(&front, page))
    }

    /// A page that closes, sleeps, moves, breaks down or goes behind another one must not leave its full screen to the next,
    /// which would stand there without an address.
    pub fn follow_full_page(self: &Rc<Self>) {
        let page = self.full_page.borrow().upgrade();
        if self.page_fullscreen.get() && !page.is_some_and(|p| p.full.get() && self.has_in_front(&p)) {
            self.end_full_page();
        }
    }

    fn end_full_page(self: &Rc<Self>) {
        let (window, page) = (self.clone(), self.full_page.take().upgrade());
        // Often in the middle of an event of the engine, which would come back in here.
        self.spawn("ending a page's full screen", async move {
            window.set_fullscreen(None, Some(false))?;
            match page {
                Some(page) => page.leave_full_screen().await,
                None => Ok(()),
            }
        });
    }

    /// Where the pages on the screen are, as the tests count it.
    #[cfg(feature = "qa")]
    pub fn on_screen(&self) -> serde_json::Value {
        let scale = self.scale();
        let css = |v: i32| v as f64 / scale;
        let pane = |p: &Rc<Page>| {
            let at = p.view.at();
            let rect = serde_json::json!({ "x": css(at.left), "y": css(at.top), "w": css(at.right - at.left), "h": css(at.bottom - at.top) });
            serde_json::json!({ "tab": p.tab, "rect": rect })
        };
        self.showing.borrow().iter().map(pane).collect()
    }

    /// The keyboard goes to the page in use, if there is one.
    pub fn focus_page(&self) -> Result<()> {
        let page = app().active_page(self);
        if let Some(page) = page {
            page.view.focus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC)?;
        }
        Ok(())
    }

    pub fn focus_interface(&self) -> Result<()> {
        let interface = self.interface.borrow().clone();
        if let Some(view) = interface {
            view.focus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC)?;
        }
        Ok(())
    }

    pub fn minimize(&self) {
        unsafe { _ = ShowWindow(self.handle, SW_MINIMIZE) };
    }

    pub fn toggle_maximize(&self) {
        let way = if self.maximized() { SW_RESTORE } else { SW_MAXIMIZE };
        unsafe { _ = ShowWindow(self.handle, way) };
    }

    /// Alt+Space: the menu every window has, which also moves and sizes it by keyboard.
    pub fn system_menu(&self) {
        let (large, fixed) = (self.maximized(), self.maximized() || self.covers_screen());
        unsafe {
            for (item, off) in [(SC_RESTORE, !large), (SC_MAXIMIZE, fixed), (SC_MOVE, fixed), (SC_SIZE, fixed)] {
                _ = EnableMenuItem(self.menu, item, if off { MF_GRAYED } else { MF_ENABLED });
            }
            let mut corner = POINT::default();
            _ = ClientToScreen(self.handle, &mut corner);
            let chosen = TrackPopupMenu(self.menu, TPM_RETURNCMD, corner.x, corner.y, None, self.handle, None);
            if chosen.0 != 0 {
                _ = PostMessageW(Some(self.handle), WM_SYSCOMMAND, WPARAM(chosen.0 as usize), LPARAM(0));
            }
        }
    }

    pub fn bring_forward(&self) {
        unsafe {
            if self.minimized() {
                _ = ShowWindow(self.handle, SW_RESTORE);
            }
            _ = SetForegroundWindow(self.handle);
        }
    }

    pub fn spot(&self) -> Spot {
        let placement = self.before_fullscreen.get().unwrap_or_else(|| placement(self.handle));
        let r = placement.rcNormalPosition;
        // That rectangle counts from the corner of the work area, windows are placed from the corner of the screen.
        let monitor = monitor_of(self.handle);
        let (dx, dy) = (monitor.rcWork.left - monitor.rcMonitor.left, monitor.rcWork.top - monitor.rcMonitor.top);
        let maximized = placement.showCmd == SW_SHOWMAXIMIZED.0 as u32
            || placement.showCmd == SW_SHOWMINIMIZED.0 as u32 && placement.flags.contains(WPF_RESTORETOMAXIMIZED);
        Spot { x: r.left + dx, y: r.top + dy, w: r.right - r.left, h: r.bottom - r.top, maximized, look: self.look.get() }
    }

    /// The person's full screen (F11) and a page's (a video) are two things: leaving one leaves the other alone.
    pub fn set_fullscreen(self: &Rc<Self>, person: Option<bool>, page: Option<bool>) -> Result<()> {
        let was = self.covers_screen();
        self.fullscreen.set(person.unwrap_or(self.fullscreen.get()));
        self.page_fullscreen.set(page.unwrap_or(self.page_fullscreen.get()));
        let now = self.covers_screen();
        if was != now {
            const FRAME: u32 = WS_CAPTION.0 | WS_THICKFRAME.0;
            unsafe {
                let style = GetWindowLongW(self.handle, GWL_STYLE) as u32;
                if now {
                    self.before_fullscreen.set(Some(placement(self.handle)));
                    // A maximized window can't be given a size of its own.
                    SetWindowLongW(self.handle, GWL_STYLE, (style & !FRAME & !WS_MAXIMIZE.0) as i32);
                    self.cover_screen()?;
                } else {
                    SetWindowLongW(self.handle, GWL_STYLE, (style | FRAME) as i32);
                    if let Some(before) = self.before_fullscreen.take() {
                        SetWindowPlacement(self.handle, &before)?;
                    }
                    let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER;
                    SetWindowPos(self.handle, None, 0, 0, 0, 0, flags)?;
                }
                // Tells the taskbar to stay under this window.
                if let Ok(bar) = CoCreateInstance::<_, ITaskbarList2>(&TaskbarList, None, CLSCTX_INPROC_SERVER) {
                    _ = bar.HrInit().and_then(|()| bar.MarkFullscreenWindow(self.handle, now));
                }
            }
            self.dress();
        }
        self.tell();
        self.arrange()
    }

    fn cover_screen(&self) -> Result<()> {
        let r = monitor_of(self.handle).rcMonitor;
        let flags = SWP_FRAMECHANGED | SWP_NOZORDER | SWP_NOOWNERZORDER;
        Ok(unsafe { SetWindowPos(self.handle, None, r.left, r.top, r.right - r.left, r.bottom - r.top, flags) }?)
    }

    fn views(&self) -> Vec<Rc<View>> {
        let pages = self.showing.borrow().iter().map(|p| p.view.clone()).collect::<Vec<_>>();
        self.interface.borrow().iter().cloned().chain(pages).collect()
    }

    /// Takes the window off the screen and ends its tasks. The tabs in it are the caller's business.
    pub fn destroy(self: &Rc<Self>) {
        unsafe {
            _ = RevokeDragDrop(self.handle);
            _ = DestroyWindow(self.handle);
        }
    }

    fn message(self: &Rc<Self>, kind: u32, w: WPARAM, l: LPARAM) -> Result<Option<LRESULT>> {
        if let Some(answer) = self.input.message(self, kind, w, l)? {
            return Ok(Some(answer));
        }
        match kind {
            WM_NCCALCSIZE if w.0 != 0 => {
                self.measure_frame(w, l);
            }
            WM_ERASEBKGND => return Ok(Some(LRESULT(1))),
            WM_SIZE => {
                self.arrange()?;
                self.tell();
                app().window_moved(self);
            }
            WM_MOVE => {
                // The engine's own pop-ups (select lists, autofill) are placed by this.
                for view in self.views() {
                    unsafe { view.controller.NotifyParentWindowPositionChanged()? };
                }
                app().window_moved(self);
            }
            WM_GETMINMAXINFO => {
                let info = unsafe { &mut *(l.0 as *mut MINMAXINFO) };
                let least = |css: f64| (css * self.scale()).round() as i32;
                info.ptMinTrackSize = POINT { x: least(SMALLEST.0), y: least(SMALLEST.1) };
            }
            WM_DPICHANGED => {
                let interface = self.interface.borrow().clone();
                if let Some(view) = interface {
                    view.scale(self.scale())?;
                }
                let r = unsafe { *(l.0 as *const RECT) };
                let flags = SWP_NOZORDER | SWP_NOACTIVATE;
                unsafe { SetWindowPos(self.handle, None, r.left, r.top, r.right - r.left, r.bottom - r.top, flags)? };
                if self.covers_screen() {
                    self.cover_screen()?;
                }
                self.arrange()?;
            }
            WM_DISPLAYCHANGE if self.covers_screen() => self.cover_screen()?,
            WM_ACTIVATE => {
                self.record(false);
                let window = self.clone();
                // Which window is in front is only settled once this message is done.
                self.spawn("following the window's focus", async move {
                    window.tell();
                    app().window_activated(&window);
                    Ok(())
                });
                return Ok(None);
            }
            WM_SETTINGCHANGE | WM_SYSCOLORCHANGE | WM_THEMECHANGED | WM_DWMCOMPOSITIONCHANGED => {
                self.dress();
                self.tell();
                return Ok(None);
            }
            WM_GETOBJECT => return Ok(access::answer(self, w, l)),
            WM_CLOSE => app().close_window(self),
            WM_QUERYENDSESSION => {
                app().save_now();
                return Ok(Some(LRESULT(1)));
            }
            WM_ENDSESSION if w.0 != 0 => app().windows_ends(),
            WM_DESTROY => {
                OPEN.with_borrow_mut(|o| o.retain(|other| !Rc::ptr_eq(other, self)));
                exec::end(self.scope);
                self.showing.take();
                self.small.take();
                self.close_interface();
            }
            _ => return Ok(None),
        }
        Ok(Some(LRESULT(0)))
    }

    /// The window keeps Windows' frame on the sides and below, where it is the invisible edge to resize by, and has none
    /// above: there the interface draws to the edge.
    fn measure_frame(&self, w: WPARAM, l: LPARAM) {
        if self.covers_screen() {
            return;
        }
        // Windows writes to the same place, so a reference may only exist once it is done.
        let area = l.0 as *mut RECT;
        let area = unsafe {
            let top = (*area).top;
            DefWindowProcW(self.handle, WM_NCCALCSIZE, w, l);
            (*area).top = top;
            &mut *area
        };
        if !self.maximized() {
            return;
        }
        let dpi = self.dpi();
        // A maximized window hangs over the screen by the width of its frame.
        area.top += unsafe { GetSystemMetricsForDpi(SM_CYFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi) };
        let screen = monitor_of(self.handle).rcMonitor;
        for (edge, side) in [(ABE_LEFT, 0), (ABE_TOP, 1), (ABE_RIGHT, 2), (ABE_BOTTOM, 3)] {
            let mut bar = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, uEdge: edge, rc: screen, ..Default::default() };
            // A hidden taskbar only comes out if the mouse can reach a line of the screen that isn't ours.
            if unsafe { SHAppBarMessage(ABM_GETAUTOHIDEBAREX, &mut bar) } != 0 {
                match side {
                    0 => area.left += 2,
                    1 => area.top += 2,
                    2 => area.right -= 2,
                    _ => area.bottom -= 2,
                }
            }
        }
    }
}

fn placement(handle: HWND) -> WINDOWPLACEMENT {
    let mut placement = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
    unsafe { _ = GetWindowPlacement(handle, &mut placement) };
    placement
}

pub fn animations() -> bool {
    let mut on = windows::core::BOOL(1);
    unsafe {
        _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut on).cast()), Default::default());
    }
    on.as_bool()
}

fn high_contrast() -> bool {
    let mut state = HIGHCONTRASTW { cbSize: size_of::<HIGHCONTRASTW>() as u32, ..Default::default() };
    unsafe {
        _ = SystemParametersInfoW(SPI_GETHIGHCONTRAST, state.cbSize, Some((&raw mut state).cast()), Default::default());
    }
    state.dwFlags.contains(HCF_HIGHCONTRASTON)
}

/// A plain message from Windows itself, for when there is no interface to say it.
pub fn alert(owner: Option<HWND>, text: &str) {
    let text = wide(text);
    unsafe { MessageBoxW(owner, text.ptr(), w!("VANTA"), MB_OK | MB_ICONWARNING) };
}

/// The same with a question. True is yes.
pub fn ask(owner: Option<HWND>, text: &str) -> bool {
    let text = wide(text);
    unsafe { MessageBoxW(owner, text.ptr(), w!("VANTA"), MB_OKCANCEL | MB_ICONQUESTION) == IDOK }
}

unsafe extern "system" fn procedure(handle: HWND, kind: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if let Some(window) = find(handle) {
        match window.message(kind, w, l) {
            Ok(Some(answer)) => return answer,
            Ok(None) => {}
            Err(error) => log::error(&format!("handling window message {kind:#06x}"), &error),
        }
    }
    unsafe { DefWindowProcW(handle, kind, w, l) }
}

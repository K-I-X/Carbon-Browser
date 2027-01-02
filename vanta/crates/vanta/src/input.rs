//! The mouse, touch, pen and keyboard focus of one window, handed to the interface or to the page under the pointer.
use crate::{
    app::app,
    keys,
    view::View,
    window::Window,
};
use anyhow::Result;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};
use vanta_core::route::{self, Hit, Target};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::{
    Foundation::*,
    Graphics::Gdi::ScreenToClient,
    UI::{
        Controls::WM_MOUSELEAVE,
        Input::{KeyboardAndMouse::*, Pointer::*},
        WindowsAndMessaging::*,
    },
};

#[derive(Default)]
pub struct Input {
    /// Who the pointer is over.
    hover: RefCell<Option<Target>>,
    /// Who got the press; the mouse stays with them until every button is up.
    capture: RefCell<Option<Target>>,
    /// Who has the keyboard, and gets it back when the window does.
    focus: RefCell<Option<Target>>,
    /// Fingers and pens on the screen, and who each one started on.
    touching: RefCell<HashMap<u32, Target>>,
    /// Windows will tell when the pointer leaves.
    watching: Cell<bool>,
    /// The press on the maximize button, which Windows treats as part of the frame.
    frame_press: Cell<bool>,
    /// The last press was the middle button, which opens links in the background.
    middle: Cell<bool>,
}

fn point(l: LPARAM) -> POINT {
    POINT { x: l.0 as i16 as i32, y: (l.0 >> 16) as i16 as i32 }
}

fn client(window: &Window, l: LPARAM) -> POINT {
    let mut at = point(l);
    unsafe { _ = ScreenToClient(window.handle, &mut at) };
    at
}

/// How much of the top of the window resizes it, in CSS pixels.
const EDGE: f64 = 4.0;
/// Somewhere no view is.
const AWAY: POINT = POINT { x: -32000, y: -32000 };

impl Input {
    pub fn view(&self, window: &Window, target: &Target) -> Option<Rc<View>> {
        match target {
            Target::Interface => window.interface.borrow().clone(),
            Target::Page(tab) => window.showing.borrow().iter().find(|p| p.tab == *tab).map(|p| p.view.clone()),
        }
    }

    pub fn target(&self, window: &Window, at: POINT) -> Target {
        let scale = window.scale();
        let found = route::target(&window.layout.borrow(), at.x as f64 / scale, at.y as f64 / scale);
        // A page that isn't there yet leaves its place to the interface.
        if self.view(window, &found).is_some() { found } else { Target::Interface }
    }

    /// Whether the click that opens a link wants it behind the page: the middle button, or Ctrl without Shift.
    pub fn wants_background(&self) -> bool {
        self.middle.get() || keys::held(VK_CONTROL) && !keys::held(VK_SHIFT)
    }

    /// Everything about views that are gone.
    pub fn forget(&self) {
        self.hover.take();
        self.capture.take();
        self.focus.take();
        self.touching.borrow_mut().clear();
    }

    /// Gives the keyboard to the interface or a page: now, or when its window comes to the front.
    pub fn give(&self, window: &Window, target: Target) -> Result<()> {
        let view = self.view(window, &target);
        self.focused(target);
        match view {
            Some(view) if window.focused() => view.focus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC),
            _ => Ok(()),
        }
    }

    pub fn focus(&self) -> Target {
        self.focus.borrow().clone().unwrap_or(Target::Interface)
    }

    pub fn focused(&self, target: Target) {
        *self.focus.borrow_mut() = Some(target);
    }

    pub fn pages_changed(&self, window: &Rc<Window>) {
        let gone = |target: &Option<Target>| target.as_ref().is_some_and(|t| self.view(window, t).is_none());
        if gone(&self.capture.borrow()) {
            self.capture.take();
            unsafe { _ = ReleaseCapture() };
        }
        if gone(&self.hover.borrow()) {
            self.hover.take();
        }
        if gone(&self.focus.borrow()) {
            self.focus.take();
        }
    }

    pub fn cursor_changed(&self, window: &Window, target: &Target) {
        if self.hover.borrow().as_ref() == Some(target) {
            self.show_cursor(window);
        }
    }

    fn show_cursor(&self, window: &Window) -> bool {
        let view = self.hover.borrow().as_ref().and_then(|t| self.view(window, t));
        let Some(view) = view else { return false };
        let mut cursor = HCURSOR::default();
        unsafe {
            if view.composition.Cursor(&mut cursor).is_err() {
                return false;
            }
            SetCursor(Some(cursor));
        }
        true
    }

    fn hover(&self, window: &Window, target: Option<Target>) -> Result<()> {
        if *self.hover.borrow() == target {
            return Ok(());
        }
        let before = self.hover.replace(target);
        if let Some(view) = before.and_then(|t| self.view(window, &t)) {
            view.mouse_left()?;
        }
        Ok(())
    }

    fn watch(&self, window: &Window, frame: bool) {
        if !self.watching.replace(true) {
            let flags = if frame { TME_LEAVE | TME_NONCLIENT } else { TME_LEAVE };
            let size = size_of::<TRACKMOUSEEVENT>() as u32;
            let mut ask = TRACKMOUSEEVENT { cbSize: size, dwFlags: flags, hwndTrack: window.handle, dwHoverTime: 0 };
            unsafe { _ = TrackMouseEvent(&mut ask) };
        }
    }

    fn give_focus(&self, window: &Window, target: &Target) -> Result<()> {
        if *self.focus.borrow() != Some(target.clone())
            && let Some(view) = self.view(window, target)
        {
            view.focus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC)?;
        }
        Ok(())
    }

    /// `None` leaves the message to the window and to Windows.
    pub fn message(&self, window: &Rc<Window>, kind: u32, w: WPARAM, l: LPARAM) -> Result<Option<LRESULT>> {
        const DONE: Option<LRESULT> = Some(LRESULT(0));
        match kind {
            WM_NCHITTEST => Ok(Some(LRESULT(self.part(window, w, l) as isize))),
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN | WM_RBUTTONUP
            | WM_RBUTTONDBLCLK | WM_MBUTTONDOWN | WM_MBUTTONUP | WM_MBUTTONDBLCLK => {
                self.mouse(window, kind, w, 0, point(l))?;
                Ok(DONE)
            }
            WM_XBUTTONDOWN | WM_XBUTTONUP | WM_XBUTTONDBLCLK => {
                let at = point(l);
                let button = (w.0 >> 16) as u32 & 0xffff;
                let to = self.mouse(window, kind, w, button, at)?;
                if to == Target::Interface && kind == WM_XBUTTONUP {
                    keys::side_button(window, button == 1);
                }
                Ok(Some(LRESULT(1)))
            }
            WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                let turned = (w.0 >> 16) as u16 as i16 as i32 as u32;
                self.mouse(window, kind, w, turned, client(window, l))?;
                Ok(DONE)
            }
            WM_MOUSELEAVE | WM_NCMOUSELEAVE => {
                self.watching.set(false);
                if self.capture.borrow().is_none() {
                    self.hover(window, None)?;
                }
                Ok(DONE)
            }
            WM_CAPTURECHANGED => {
                // Something else took the mouse in the middle of a press: a drag, or another window.
                if let Some(view) = self.capture.take().and_then(|t| self.view(window, &t)) {
                    view.mouse_left()?;
                }
                Ok(DONE)
            }
            WM_NCMOUSEMOVE | WM_NCLBUTTONDOWN | WM_NCLBUTTONUP | WM_NCLBUTTONDBLCLK | WM_NCRBUTTONDOWN | WM_NCRBUTTONUP => {
                self.frame_mouse(window, kind, w, l)
            }
            WM_SETCURSOR if matches!(l.0 as u32 & 0xffff, HTCLIENT | HTCAPTION | HTMAXBUTTON) => {
                Ok(self.show_cursor(window).then_some(LRESULT(1)))
            }
            WM_SETFOCUS => {
                let target = self.focus();
                if let Some(view) = self.view(window, &target) {
                    view.focus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC)?;
                }
                Ok(DONE)
            }
            WM_POINTERDOWN | WM_POINTERUP | WM_POINTERUPDATE | WM_POINTERENTER | WM_POINTERLEAVE
            | WM_POINTERCAPTURECHANGED => self.touch(window, kind, w, l),
            _ => Ok(None),
        }
    }

    /// Which part of the window a point is, for Windows: its edges, its title bar, the maximize button or the rest.
    fn part(&self, window: &Window, w: WPARAM, l: LPARAM) -> u32 {
        // The edges at the sides and below are Windows' own, outside what is drawn.
        let part = unsafe { DefWindowProcW(window.handle, WM_NCHITTEST, w, l) }.0 as u32;
        if part != HTCLIENT {
            return part;
        }
        let at = client(window, l);
        let (scale, size) = (window.scale(), window.size());
        let (x, y) = (at.x as f64 / scale, at.y as f64 / scale);
        let layout = window.layout.borrow();
        // The top edge is inside the window, where the interface draws, so it is only a few pixels.
        let top = !window.maximized() && !window.covers_screen() && y < EDGE;
        let border = if top { EDGE } else { 0.0 };
        match route::hit(&layout, x, y, size.w, size.h, border) {
            _ if window.covers_screen() => HTCLIENT,
            hit @ (Hit::Top | Hit::TopLeft | Hit::TopRight | Hit::Caption | Hit::Maximize) => hit as u32,
            _ => HTCLIENT,
        }
    }

    fn mouse(&self, window: &Rc<Window>, kind: u32, w: WPARAM, data: u32, at: POINT) -> Result<Target> {
        let keys = w.0 as u32 & 0xffff;
        self.end_frame_press(window)?;
        let held = self.capture.borrow().clone();
        let target = held.clone().unwrap_or_else(|| self.target(window, at));
        self.hover(window, Some(target.clone()))?;
        self.watch(window, false);
        let press = matches!(
            kind,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN | WM_XBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDBLCLK
                | WM_MBUTTONDBLCLK | WM_XBUTTONDBLCLK
        );
        if press {
            self.middle.set(matches!(kind, WM_MBUTTONDOWN | WM_MBUTTONDBLCLK));
            if held.is_none() {
                *self.capture.borrow_mut() = Some(target.clone());
                unsafe { SetCapture(window.handle) };
            }
            self.give_focus(window, &target)?;
        }
        let view = self.view(window, &target);
        if let Some(view) = view {
            view.mouse(kind, keys, data, at)?;
        }
        const BUTTONS: u32 = 0x0001 | 0x0002 | 0x0010 | 0x0020 | 0x0040;
        if !press && keys & BUTTONS == 0 && self.capture.take().is_some() {
            unsafe { _ = ReleaseCapture() };
            // The pointer may be over someone else by now.
            self.hover(window, Some(self.target(window, at)))?;
        }
        Ok(target)
    }

    /// Over the title bar and the maximize button Windows does the work, and the interface still sees the pointer.
    fn frame_mouse(&self, window: &Rc<Window>, kind: u32, w: WPARAM, l: LPARAM) -> Result<Option<LRESULT>> {
        let part = w.0 as u32;
        let at = client(window, l);
        if !matches!(part, HTCAPTION | HTMAXBUTTON) {
            self.hover(window, None)?;
            return Ok(None);
        }
        let interface = window.interface.borrow().clone();
        let Some(view) = interface else { return Ok(None) };
        self.hover(window, Some(Target::Interface))?;
        self.watch(window, true);
        const LEFT: u32 = 1;
        match (kind, part) {
            (WM_NCMOUSEMOVE, _) => {
                let pressed = if self.frame_press.get() { LEFT } else { 0 };
                view.mouse(WM_MOUSEMOVE, pressed, 0, at)?;
                Ok(None)
            }
            (WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK, HTMAXBUTTON) => {
                self.give_focus(window, &Target::Interface)?;
                self.frame_press.set(true);
                view.mouse(WM_LBUTTONDOWN, LEFT, 0, at)?;
                Ok(Some(LRESULT(0)))
            }
            (WM_NCLBUTTONUP, HTMAXBUTTON) => {
                self.frame_press.set(false);
                view.mouse(WM_LBUTTONUP, 0, 0, at)?;
                Ok(Some(LRESULT(0)))
            }
            (WM_NCLBUTTONDOWN, _) => {
                // The interface closes what a press elsewhere closes. Windows then moves the window until the button is up.
                view.mouse(WM_LBUTTONDOWN, LEFT, 0, at)?;
                unsafe { DefWindowProcW(window.handle, kind, w, l) };
                view.mouse(WM_LBUTTONUP, 0, 0, at)?;
                Ok(Some(LRESULT(0)))
            }
            (WM_NCRBUTTONDOWN, _) => {
                view.mouse(WM_RBUTTONDOWN, 2, 0, at)?;
                Ok(Some(LRESULT(0)))
            }
            (WM_NCRBUTTONUP, _) => {
                view.mouse(WM_RBUTTONUP, 0, 0, at)?;
                Ok(Some(LRESULT(0)))
            }
            _ => Ok(None),
        }
    }

    /// A press that began on the maximize button and ended somewhere else presses nothing.
    fn end_frame_press(&self, window: &Window) -> Result<()> {
        if self.frame_press.replace(false)
            && let Some(view) = self.view(window, &Target::Interface)
        {
            view.mouse(WM_LBUTTONUP, 0, 0, AWAY)?;
        }
        Ok(())
    }

    fn touch(&self, window: &Rc<Window>, kind: u32, w: WPARAM, l: LPARAM) -> Result<Option<LRESULT>> {
        let id = w.0 as u32 & 0xffff;
        let mut device = POINTER_INPUT_TYPE::default();
        if unsafe { GetPointerType(id, &mut device) }.is_err() || !matches!(device, PT_TOUCH | PT_PEN) {
            return Ok(None);
        }
        let held = self.touching.borrow().get(&id).cloned();
        let target = held.unwrap_or_else(|| self.target(window, client(window, l)));
        match kind {
            WM_POINTERDOWN => {
                self.touching.borrow_mut().insert(id, target.clone());
                self.give_focus(window, &target)?;
            }
            WM_POINTERUP | WM_POINTERLEAVE | WM_POINTERCAPTURECHANGED => {
                self.touching.borrow_mut().remove(&id);
            }
            _ => {}
        }
        if let Some(view) = self.view(window, &target)
            && let Some(engine) = app().engine()
        {
            let info = pointer(window, &view, &engine.environment, id, device)?;
            // The engine has no "capture lost"; for a page that is a finger that left.
            let kind = if kind == WM_POINTERCAPTURECHANGED { WM_POINTERLEAVE } else { kind };
            unsafe { view.composition.SendPointerInput(COREWEBVIEW2_POINTER_EVENT_KIND(kind as i32), &info)? };
        }
        Ok(Some(LRESULT(0)))
    }
}

/// What Windows knows about a finger or pen, moved to where the view counts from.
fn pointer(
    window: &Window,
    view: &View,
    environment: &ICoreWebView2Environment14,
    id: u32,
    device: POINTER_INPUT_TYPE,
) -> Result<ICoreWebView2PointerInfo> {
    unsafe {
        let to = environment.CreateCoreWebView2PointerInfo()?;
        let mut info = POINTER_INFO::default();
        GetPointerInfo(id, &mut info)?;
        let mut corner = POINT::default();
        _ = windows::Win32::Graphics::Gdi::ClientToScreen(window.handle, &mut corner);
        let (dx, dy) = (corner.x + view.at().left, corner.y + view.at().top);
        let (mut surface, mut screen) = (RECT::default(), RECT::default());
        GetPointerDeviceRects(info.sourceDevice, &mut surface, &mut screen)?;
        // The same distance in hundredths of a millimetre.
        let share = |d: i32, surface: i32, screen: i32| (d as i64 * surface as i64 / (screen as i64).max(1)) as i32;
        let hx = share(dx, surface.right - surface.left, screen.right - screen.left);
        let hy = share(dy, surface.bottom - surface.top, screen.bottom - screen.top);
        let moved = |p: POINT, x: i32, y: i32| POINT { x: p.x - x, y: p.y - y };
        to.SetPointerKind(device.0 as u32)?;
        to.SetPointerId(info.pointerId)?;
        to.SetFrameId(info.frameId)?;
        to.SetPointerFlags(info.pointerFlags.0)?;
        to.SetPointerDeviceRect(surface)?;
        to.SetDisplayRect(screen)?;
        to.SetPixelLocation(moved(info.ptPixelLocation, dx, dy))?;
        to.SetPixelLocationRaw(moved(info.ptPixelLocationRaw, dx, dy))?;
        to.SetHimetricLocation(moved(info.ptHimetricLocation, hx, hy))?;
        to.SetHimetricLocationRaw(moved(info.ptHimetricLocationRaw, hx, hy))?;
        to.SetTime(info.dwTime)?;
        to.SetHistoryCount(info.historyCount)?;
        to.SetInputData(info.InputData)?;
        to.SetKeyStates(info.dwKeyStates)?;
        to.SetPerformanceCount(info.PerformanceCount)?;
        to.SetButtonChangeKind(info.ButtonChangeType.0)?;
        if device == PT_PEN {
            let mut pen = POINTER_PEN_INFO::default();
            GetPointerPenInfo(id, &mut pen)?;
            to.SetPenFlags(pen.penFlags)?;
            to.SetPenMask(pen.penMask)?;
            to.SetPenPressure(pen.pressure)?;
            to.SetPenRotation(pen.rotation)?;
            to.SetPenTiltX(pen.tiltX)?;
            to.SetPenTiltY(pen.tiltY)?;
        } else {
            let mut touch = POINTER_TOUCH_INFO::default();
            GetPointerTouchInfo(id, &mut touch)?;
            let area = |r: RECT| RECT { left: r.left - dx, top: r.top - dy, right: r.right - dx, bottom: r.bottom - dy };
            to.SetTouchFlags(touch.touchFlags)?;
            to.SetTouchMask(touch.touchMask)?;
            to.SetTouchContact(area(touch.rcContact))?;
            to.SetTouchContactRaw(area(touch.rcContactRaw))?;
            to.SetTouchOrientation(touch.orientation)?;
            to.SetTouchPressure(touch.pressure)?;
        }
        Ok(to)
    }
}

/// Listens for what a view says about the pointer and the keyboard. `find` is the window it is in at that moment.
pub fn follow(view: &View, target: Target, find: impl Fn() -> Option<Rc<Window>> + Clone + 'static) -> Result<()> {
    use crate::on;
    let events = &view.events;
    let (me, window_now) = (target.clone(), find.clone());
    on!(events, view.composition, add_CursorChanged, remove_CursorChanged, CursorChangedEventHandler, |_| {
        if let Some(window) = window_now() {
            window.input.cursor_changed(&window, &me);
        }
    });
    let (me, window_now) = (target.clone(), find.clone());
    on!(events, view.controller, add_GotFocus, remove_GotFocus, FocusChangedEventHandler, |_| {
        if let Some(window) = window_now() {
            window.input.focused(me.clone());
            app().focus_moved(&window, &me);
        }
    });
    let (me, window_now) = (target.clone(), find.clone());
    on!(events, view.controller, add_MoveFocusRequested, remove_MoveFocusRequested, MoveFocusRequestedEventHandler, |args| {
        // Tab went past the last thing on one side and comes in on the other.
        let (Some(args), Some(window)) = (args, window_now()) else { return Ok(()) };
        let mut reason = COREWEBVIEW2_MOVE_FOCUS_REASON_NEXT;
        unsafe { args.Reason(&mut reason)? };
        let page = app().active_page(&window).filter(|_| me == Target::Interface).map(|p| p.view.clone());
        let to = page.or_else(|| window.interface.borrow().clone());
        if let Some(to) = to {
            to.focus(reason)?;
            unsafe { args.SetHandled(true)? };
        }
    });
    on!(events, view.controller, add_AcceleratorKeyPressed, remove_AcceleratorKeyPressed, AcceleratorKeyPressedEventHandler, |args| {
        let (Some(args), Some(window)) = (args, find()) else { return Ok(()) };
        if keys::pressed(&window, &target, &args)? {
            unsafe { args.SetHandled(true)? };
        }
    });
    Ok(())
}

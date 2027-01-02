//! A notification from Windows, for when VANTA isn't in front.
// shortcut: made with an icon beside the clock, which needs nothing installed; real toasts with buttons and pictures need the
// installer's entry in the start menu, and are worth it once websites may notify
use crate::{com::wide, exec, log};
use std::{cell::RefCell, mem::size_of, rc::Rc, time::Duration};
use windows::Win32::{
    Foundation::{HINSTANCE, LPARAM, WPARAM},
    System::LibraryLoader::GetModuleHandleW,
    UI::{Shell::*, WindowsAndMessaging::*},
};
use windows::core::PCWSTR;

pub const CLICKED: u32 = WM_APP + 0x21;
/// How long it can be clicked.
const STAYS: Duration = Duration::from_secs(20);

type Clicked = Rc<dyn Fn()>;

thread_local! {
    /// The number of each notification and what a click on it does.
    static OPEN: RefCell<Vec<(u32, Clicked)>> = const { RefCell::new(vec![]) };
}

pub fn show(title: &str, text: &str, clicked: impl Fn() + 'static) {
    let id = exec::new_scope() as u32;
    let mut icon = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: exec::window(),
        uID: id,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_INFO,
        uCallbackMessage: CLICKED,
        dwInfoFlags: NIIF_USER | NIIF_RESPECT_QUIET_TIME,
        ..Default::default()
    };
    fit(&mut icon.szTip, "VANTA");
    fit(&mut icon.szInfoTitle, title);
    // Without a text Windows shows nothing at all.
    fit(&mut icon.szInfo, if text.is_empty() { "VANTA" } else { text });
    let shown = unsafe {
        let program: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        icon.hIcon = LoadIconW(Some(program), PCWSTR(1 as _)).unwrap_or_default();
        Shell_NotifyIconW(NIM_ADD, &icon).as_bool()
    };
    if !shown {
        return log::line("Windows didn't take a notification");
    }
    OPEN.with_borrow_mut(|open| open.push((id, Rc::new(clicked))));
    exec::spawn(exec::PROGRAM, async move {
        exec::sleep(STAYS).await;
        OPEN.with_borrow_mut(|open| open.retain(|(o, _)| *o != id));
        unsafe { _ = Shell_NotifyIconW(NIM_DELETE, &icon) };
    });
}

/// The longest text that fits, with the zero at its end.
fn fit<const N: usize>(into: &mut [u16; N], text: &str) {
    let text = wide(text);
    for (to, from) in into[..N - 1].iter_mut().zip(text.units()) {
        *to = *from;
    }
}

/// Something happened to one: the message `CLICKED`.
pub fn message(w: WPARAM, l: LPARAM) {
    if l.0 as u32 != NIN_BALLOONUSERCLICK && l.0 as u32 != WM_LBUTTONUP {
        return;
    }
    let clicked = OPEN.with_borrow(|open| open.iter().find(|(id, _)| *id == w.0 as u32).map(|(_, clicked)| clicked.clone()));
    if let Some(clicked) = clicked {
        clicked();
    }
}

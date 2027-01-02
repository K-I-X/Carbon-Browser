//! Notices when the window thread stops answering, and writes down when and for how long.
use crate::log;
use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::WindowsAndMessaging::*,
};

/// Asks the hidden window for a sign of life.
pub const PING: u32 = WM_APP + 1;
const EVERY: Duration = Duration::from_secs(2);
const TOO_LONG: Duration = Duration::from_secs(5);

static ANSWERS: AtomicU64 = AtomicU64::new(0);

pub fn answer() {
    ANSWERS.fetch_add(1, Ordering::Relaxed);
}

pub fn start(hidden: HWND) {
    let hidden = hidden.0 as isize;
    std::thread::spawn(move || {
        let window = HWND(hidden as _);
        loop {
            let (before, asked) = (ANSWERS.load(Ordering::Relaxed), Instant::now());
            if unsafe { PostMessageW(Some(window), PING, WPARAM(0), LPARAM(0)) }.is_err() {
                return;
            }
            std::thread::sleep(EVERY);
            let mut told = false;
            while ANSWERS.load(Ordering::Relaxed) == before {
                // A computer that slept in between isn't a program that hung, and both look the same after hours.
                if !told && asked.elapsed() > TOO_LONG {
                    told = true;
                    log::line("the window stopped answering");
                }
                std::thread::sleep(Duration::from_millis(250));
            }
            if told {
                log::line(&format!("the window answers again after {:.1} s", asked.elapsed().as_secs_f64()));
            }
        }
    });
}

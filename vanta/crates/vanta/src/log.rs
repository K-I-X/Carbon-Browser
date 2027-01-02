//! `errors.log`: what went wrong, in the folder the person can open. Never addresses, page text or anything typed.
use std::{
    io::Write,
    path::PathBuf,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};
use windows::Win32::{
    Foundation::HMODULE,
    System::{Diagnostics::Debug::*, LibraryLoader::*},
};
use windows::core::PCWSTR;

static FILE: OnceLock<PathBuf> = OnceLock::new();

/// Larger than this it starts over, keeping one older file.
const LIMIT: u64 = 1 << 20;

pub fn start(folder: &std::path::Path) {
    let file = folder.join("errors.log");
    if std::fs::metadata(&file).is_ok_and(|m| m.len() > LIMIT) {
        _ = std::fs::rename(&file, folder.join("errors.old.log"));
    }
    _ = FILE.set(file);
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        line(&format!("panic: {panic}\n{}", std::backtrace::Backtrace::force_capture()));
        before(panic);
    }));
    unsafe { SetUnhandledExceptionFilter(Some(crashed)) };
}

/// What the start has got to and when, in milliseconds, for the tests and the measurements.
#[cfg(feature = "qa")]
pub static PHASES: std::sync::Mutex<Vec<(&str, f64)>> = std::sync::Mutex::new(vec![]);

pub fn phase(_what: &'static str) {
    #[cfg(feature = "qa")]
    PHASES.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push((_what, crate::start::age().unwrap_or_default()));
}

/// A crash inside Windows, the engine or a driver is no panic, and nothing else would say where it was.
unsafe extern "system" fn crashed(what: *const EXCEPTION_POINTERS) -> i32 {
    static TOLD: AtomicBool = AtomicBool::new(false);
    if let Some(record) = unsafe { what.as_ref().and_then(|what| what.ExceptionRecord.as_ref()) }
        && !TOLD.swap(true, Ordering::Relaxed)
    {
        let at = record.ExceptionAddress;
        let (mut module, mut name) = (HMODULE::default(), [0u16; 260]);
        let length = unsafe {
            _ = GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                PCWSTR(at as _),
                &mut module,
            );
            GetModuleFileNameW(Some(module), &mut name) as usize
        };
        let name = String::from_utf16_lossy(&name[..length]);
        let name = name.rsplit('\\').next().unwrap_or_default();
        let trace = std::backtrace::Backtrace::force_capture();
        line(&format!("crashed: {:#x} in {name} at {:#x}\n{trace}", record.ExceptionCode.0, at as usize - module.0 as usize));
    }
    EXCEPTION_CONTINUE_SEARCH
}

pub fn line(text: &str) {
    let now = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    let text = format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03} {text}\n",
        now.wYear, now.wMonth, now.wDay, now.wHour, now.wMinute, now.wSecond, now.wMilliseconds
    );
    if cfg!(any(debug_assertions, feature = "qa")) {
        eprint!("{text}");
    }
    if let Some(file) = FILE.get()
        && let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(file)
    {
        _ = file.write_all(text.as_bytes());
    }
}

/// `doing` finishes the sentence "An error while …".
pub fn error(doing: &str, error: &anyhow::Error) {
    line(&format!("{doing}: {error:#}"));
}

//! `errors.log`: what went wrong, in the folder the person can open. Never addresses, page text or anything typed.
use std::{io::Write, path::PathBuf, sync::OnceLock};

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

//! What VANTA was started with, and the one program per data folder that gets it.
use crate::{com::wide, log, window};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::*,
    System::{
        DataExchange::COPYDATASTRUCT,
        SystemInformation::GetSystemTimePreciseAsFileTime,
        Threading::{CreateMutexW, GetCurrentProcess, GetProcessTimes, WaitForSingleObject},
    },
    UI::{
        Shell::{FOLDERID_LocalAppData, KF_FLAG_DEFAULT, SHGetKnownFolderPath, ShellExecuteW},
        WindowsAndMessaging::*,
    },
};
use webview2_com::Microsoft::Web::WebView2::Win32::GetAvailableCoreWebView2BrowserVersionString;
use windows::core::{Owned, PCWSTR, PWSTR, w};

#[derive(Debug, Default, PartialEq, Clone, Serialize, Deserialize)]
pub struct Asked {
    /// Addresses or files to open.
    pub open: Vec<String>,
    pub ghost: bool,
}

#[derive(Debug, Default, PartialEq)]
pub struct Arguments {
    pub asked: Asked,
    /// Where everything is kept, when it isn't the usual folder.
    pub folder: Option<PathBuf>,
}

/// `VANTA.exe [address or file]… [--link <address>] [--ghost] [--profile <folder>]`. Other options are left alone: a
/// link may be anything, and must never turn into an option of the engine.
pub fn read(args: impl IntoIterator<Item = String>) -> Arguments {
    let mut read = Arguments::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--ghost" => read.asked.ghost = true,
            "--profile" => read.folder = args.next().map(PathBuf::from),
            "--link" => read.asked.open.extend(args.next()),
            option if option.starts_with("--") => {}
            _ => read.asked.open.push(arg),
        }
    }
    read
}

/// A file's address when `text` is a file that exists, since Windows starts programs with the plain path.
pub fn file_address(text: &str) -> Option<String> {
    let path = Path::new(text);
    if !path.is_absolute() || !path.exists() {
        return None;
    }
    let mut address = String::from("file:///");
    for byte in text.replace('\\', "/").bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b':' | b'-' | b'_' | b'.' | b'~' => address.push(byte as char),
            _ => address += &format!("%{byte:02X}"),
        }
    }
    Some(address)
}

pub fn usual_folder() -> Option<PathBuf> {
    unsafe {
        let found = SHGetKnownFolderPath(&FOLDERID_LocalAppData, KF_FLAG_DEFAULT, None).ok()?;
        let folder = PathBuf::from(found.to_string().ok()?).join("VANTA");
        windows::Win32::System::Com::CoTaskMemFree(Some(found.0 as _));
        Some(folder)
    }
}

/// The same for every way of writing the same folder, and the same in every version of VANTA.
fn name_of(folder: &Path) -> String {
    let full = std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_owned());
    let hash = full.to_string_lossy().to_lowercase().bytes().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
        (hash ^ byte as u64).wrapping_mul(0x0100_0000_01b3)
    });
    format!("VANTA-{hash:016x}")
}

/// The class of the program's hidden window; its title is the name of the folder.
pub const HIDDEN: PCWSTR = w!("VantaProgram");
/// Marks a `WM_COPYDATA` as ours.
const MARK: usize = 0x5641_4E54;

pub enum Instance {
    /// Nobody has this folder open. It is ours until the handle closes.
    First { held: Owned<HANDLE>, name: String },
    /// Another VANTA has it, and took what we were asked.
    Handed,
    /// Another VANTA has it and doesn't answer.
    Stuck,
}

pub fn only(folder: &Path, asked: &Asked) -> windows::core::Result<Instance> {
    let name = name_of(folder);
    let (mutex, title) = (wide(format!("Local\\{name}")), wide(&name));
    let held = unsafe { Owned::new(CreateMutexW(None, false, mutex.ptr())?) };
    let start = Instant::now();
    loop {
        // Free, or left behind by one that crashed. One that is closing down lets go in a moment.
        if matches!(unsafe { WaitForSingleObject(*held, 100) }, WAIT_OBJECT_0 | WAIT_ABANDONED) {
            return Ok(Instance::First { held, name });
        }
        if let Ok(other) = unsafe { FindWindowExW(Some(HWND_MESSAGE), None, HIDDEN, title.ptr()) }
            && hand(other, asked)
        {
            return Ok(Instance::Handed);
        }
        if start.elapsed() > Duration::from_secs(10) {
            return Ok(Instance::Stuck);
        }
    }
}

fn hand(other: HWND, asked: &Asked) -> bool {
    let Ok(text) = serde_json::to_string(asked) else { return false };
    let data = COPYDATASTRUCT { dwData: MARK, cbData: text.len() as u32, lpData: text.as_ptr() as _ };
    unsafe {
        let (mut process, mut taken) = (0, 0);
        GetWindowThreadProcessId(other, Some(&mut process));
        // The person just started us, so we may come to the front; it may not without our leave.
        _ = AllowSetForegroundWindow(process);
        let sent = SendMessageTimeoutW(
            other, WM_COPYDATA, WPARAM(0), LPARAM(&raw const data as isize), SMTO_ABORTIFHUNG, 3000, Some(&mut taken),
        );
        sent.0 != 0 && taken == 1
    }
}

/// What another VANTA handed over, if that is what the message is. Any program of this user can send it, so it is only
/// ever opened as an address.
pub fn handed(l: LPARAM) -> Option<Asked> {
    let data = unsafe { (l.0 as *const COPYDATASTRUCT).as_ref() }?;
    if data.dwData != MARK || data.lpData.is_null() || data.cbData > 1 << 20 {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize) };
    serde_json::from_slice(bytes).inspect_err(|e| log::line(&format!("a start that couldn't be read: {e}"))).ok()
}

/// Says why there is no browser engine, and where to get one.
pub fn explain_engine(error: &anyhow::Error) {
    let mut version = PWSTR::null();
    let installed = unsafe { GetAvailableCoreWebView2BrowserVersionString(PCWSTR::null(), &mut version) }.is_ok() && !version.is_null();
    if installed {
        return window::alert(None, &format!("VANTA couldn't start its browser engine.\n\n{error:#}"));
    }
    let text = "VANTA needs Microsoft Edge WebView2, which isn't installed on this computer. It's free and from Microsoft.\n\n\
                Press OK to open the download page. Install it, then start VANTA again.";
    if window::ask(None, text) {
        unsafe { ShellExecuteW(None, w!("open"), w!("https://go.microsoft.com/fwlink/p/?LinkId=2124703"), None, None, SW_SHOWNORMAL) };
    }
}

/// Milliseconds since this process started.
pub fn age() -> Option<f64> {
    let (mut start, mut end, mut kernel, mut user) = <(FILETIME, FILETIME, FILETIME, FILETIME)>::default();
    unsafe { GetProcessTimes(GetCurrentProcess(), &mut start, &mut end, &mut kernel, &mut user).ok()? };
    let ticks = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
    Some(ticks(unsafe { GetSystemTimePreciseAsFileTime() }).saturating_sub(ticks(start)) as f64 / 10_000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_line() {
        let read = |line: &[&str]| read(line.iter().map(|s| s.to_string()));
        assert_eq!(read(&[]), Arguments::default());
        let all = read(&["--profile", r"D:\My data", "--ghost", "https://a.example", "--link", "--no-sandbox", "--gpu"]);
        assert_eq!(all.folder, Some(r"D:\My data".into()));
        assert!(all.asked.ghost);
        assert_eq!(all.asked.open, ["https://a.example", "--no-sandbox"]);
    }

    #[test]
    fn a_file_becomes_its_address_and_a_link_doesnt() {
        let file = std::env::temp_dir().join("vanta tëst.html");
        std::fs::write(&file, "").unwrap();
        let address = file_address(&file.to_string_lossy()).unwrap();
        assert!(address.starts_with("file:///") && address.ends_with("/vanta%20t%C3%ABst.html"), "{address}");
        std::fs::remove_file(&file).unwrap();
        assert_eq!(file_address("https://example.com"), None);
        assert_eq!(file_address("example.com"), None);
    }

    #[test]
    fn one_folder_has_one_name() {
        let here = std::env::temp_dir();
        assert_eq!(name_of(&here), name_of(Path::new(&here.to_string_lossy().to_uppercase())));
        assert_ne!(name_of(&here), name_of(Path::new("C:\\")));
    }
}

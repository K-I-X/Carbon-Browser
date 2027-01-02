//! A page as a picture or as a PDF file, in the folder for downloads or on the clipboard.
use super::page;
use crate::{app::app, com::wide, downloads, exec, pages::Page, scene::Edges, thumbs, wait, window::Window};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};
use vanta_core::api::{downloads::Download, tools::PictureOf};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::{
    Foundation::{GlobalFree, HANDLE},
    Graphics::Imaging::GUID_ContainerFormatBmp,
    Security::Cryptography::{CRYPT_STRING_BASE64, CryptStringToBinaryA},
    System::{DataExchange::*, Memory::*, Ole::CF_DIB, SystemInformation::GetLocalTime},
};
use windows::core::{Interface, w};

/// No picture of the engine's is longer than this.
const LONGEST: f64 = 16384.0;
const PATIENCE: Duration = Duration::from_secs(30);

/// Saved, or copied and then without a file.
pub async fn take(window: &Window, tab: &str, of: PictureOf, copy: bool) -> Result<Option<Download>> {
    let page = page(tab)?;
    let shown = thumbs::capture(&page.view, COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG);
    let png = match of {
        PictureOf::View => shown.await?,
        PictureOf::Whole => whole(&page).await?,
        PictureOf::Part(rect) => {
            let (part, at) = (window.edges(&rect), page.view.at());
            let part = Edges { left: part.left - at.left, top: part.top - at.top, right: part.right - at.left, bottom: part.bottom - at.top };
            let whole = shown.await?;
            thumbs::redraw(whole, Some(part), None, &windows::Win32::Graphics::Imaging::GUID_ContainerFormatPng).await?
        }
    };
    if copy {
        // Most programs take the old kind, and some only the new one.
        let old = thumbs::redraw(png.clone(), None, None, &GUID_ContainerFormatBmp).await?;
        const FILE_HEADER: usize = 14;
        put_on_clipboard(window, &[(unsafe { RegisterClipboardFormatW(w!("PNG")) }, &png), (CF_DIB.0 as u32, old.get(FILE_HEADER..).unwrap_or_default())])?;
        return Ok(None);
    }
    let now = unsafe { GetLocalTime() };
    let time = format!("{}-{:02}-{:02} {:02}.{:02}.{:02}", now.wYear, now.wMonth, now.wDay, now.wHour, now.wMinute, now.wSecond);
    let name = format!("{} {time}", name_for(&page));
    let (folder, size) = (downloads::folder()?, png.len());
    let path = exec::thread(move || new_file(&folder, &name, "png").and_then(|path| fs::write(&path, png).map(|()| path)))
        .await?
        .context("The picture couldn't be saved")?;
    Ok(Some(app().downloads.made(&page, &path, size as f64)))
}

/// The page from its top to its end, also what isn't in view.
async fn whole(page: &Page) -> Result<Vec<u8>> {
    let work = async {
        let size = page.view.devtools("Page.getLayoutMetrics", json!({})).await?["cssContentSize"].take();
        let dots = page.view.eval_apart("devicePixelRatio", false).await?.as_f64().unwrap_or(1.0).clamp(0.1, 10.0);
        let side = |name: &str| size[name].as_f64().unwrap_or(0.0).clamp(1.0, LONGEST / dots);
        let clip = json!({ "x": 0, "y": 0, "width": side("width"), "height": side("height"), "scale": 1 });
        let taken = page.view.devtools("Page.captureScreenshot", json!({ "format": "png", "captureBeyondViewport": true, "clip": clip }));
        from_base64(taken.await?["data"].as_str().unwrap_or_default())
    };
    exec::within(PATIENCE, work).await.context("The page gave no picture.")?
}

fn from_base64(text: &str) -> Result<Vec<u8>> {
    ensure!(!text.is_empty(), "The page gave no picture.");
    let (mut bytes, mut length) = (vec![0u8; text.len() / 4 * 3 + 3], 0);
    length += bytes.len() as u32;
    unsafe { CryptStringToBinaryA(text.as_bytes(), CRYPT_STRING_BASE64, Some(bytes.as_mut_ptr()), &mut length, None, None)? };
    bytes.truncate(length as usize);
    Ok(bytes)
}

fn put_on_clipboard(window: &Window, kinds: &[(u32, &[u8])]) -> Result<()> {
    unsafe {
        OpenClipboard(Some(window.handle)).context("Another program is using the clipboard. Try again.")?;
        let fill = || -> Result<()> {
            EmptyClipboard()?;
            for (kind, bytes) in kinds {
                let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
                let to = GlobalLock(memory);
                ensure!(!to.is_null(), "There is no memory for the picture.");
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), to.cast(), bytes.len());
                // An error of zero is how it says that it went well.
                _ = GlobalUnlock(memory);
                // From here on it is the clipboard's, unless that fails.
                if let Err(error) = SetClipboardData(*kind, Some(HANDLE(memory.0))) {
                    _ = GlobalFree(Some(memory));
                    return Err(error.into());
                }
            }
            Ok(())
        };
        let done = fill();
        _ = CloseClipboard();
        done
    }
}

pub async fn pdf(tab: &str) -> Result<Download> {
    let page = page(tab)?;
    let core: ICoreWebView2_7 = page.view.core.cast()?;
    let (folder, name) = (downloads::folder()?, name_for(&page));
    let path = exec::thread(move || new_file(&folder, &name, "pdf")).await?.context("The PDF file couldn't be saved")?;
    let to = wide(&path);
    let print = async { wait!(PrintToPdfCompletedHandler, |done| core.PrintToPdf(to.ptr(), None, &done)) };
    let done = exec::within(PATIENCE * 4, print).await;
    if !matches!(done, Some(Ok(true))) {
        _ = fs::remove_file(&path);
        if let Some(Err(error)) = done {
            return Err(error.context("The PDF file couldn't be made"));
        }
        anyhow::bail!("The PDF file couldn't be made.");
    }
    let size = fs::metadata(&path).map_or(0, |about| about.len());
    Ok(app().downloads.made(&page, &path, size as f64))
}

/// A new, empty file in the folder, with a number when the name is taken.
fn new_file(folder: &Path, name: &str, ending: &str) -> io::Result<PathBuf> {
    fs::create_dir_all(folder)?;
    let mut number = 0;
    loop {
        let path = folder.join(if number == 0 { format!("{name}.{ending}") } else { format!("{name} ({number}).{ending}") });
        match fs::File::create_new(&path) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && number < 1000 => number += 1,
            done => return done.map(|_| path),
        }
    }
}

fn name_for(page: &Page) -> String {
    let title = app().book.borrow().tab(&page.tab).map(|t| t.title.clone()).unwrap_or_default();
    file_name(&title)
}

/// A page's title as the name of a file, whatever it has in it.
fn file_name(title: &str) -> String {
    const NAMES_OF_DEVICES: [&str; 6] = ["CON", "PRN", "AUX", "NUL", "COM", "LPT"];
    let plain: String = title.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).collect();
    let short: String = plain.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect();
    let name = short.trim_matches(['.', ' ']);
    let first = name.split('.').next().unwrap_or_default().trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ');
    match name {
        "" => "Page".into(),
        _ if NAMES_OF_DEVICES.iter().any(|device| device.eq_ignore_ascii_case(first)) => format!("Page {name}"),
        _ => name.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_becomes_a_name_windows_takes() {
        assert_eq!(file_name("A/B: what? | Site"), "A B what Site");
        assert_eq!(file_name(r"..\..\evil. "), "evil");
        assert_eq!(file_name("  \n"), "Page");
        assert_eq!(file_name("con"), "Page con");
        assert_eq!(file_name("COM1.txt"), "Page COM1.txt");
        assert_eq!(file_name("Contact"), "Contact");
        assert_eq!(file_name("مقال طويل"), "مقال طويل");
        assert_eq!(file_name(&"é".repeat(200)).chars().count(), 80);
    }

    #[test]
    fn a_taken_name_gets_a_number() {
        let folder = std::env::temp_dir().join(vanta_core::new_id());
        let name = |path: PathBuf| path.file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!(name(new_file(&folder, "a", "png").unwrap()), "a.png");
        assert_eq!(name(new_file(&folder, "a", "png").unwrap()), "a (1).png");
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn base64_is_read() {
        assert_eq!(from_base64("VkFOVEE=").unwrap(), b"VANTA");
        assert!(from_base64("").is_err());
    }
}

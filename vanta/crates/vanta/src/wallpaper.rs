//! A picture or video of the person's own behind the new tab page. VANTA has a copy in its folder, so the file they chose can
//! go, and only that copy is ever read for the interface.
use crate::{
    app::app,
    exec, interface, log,
    pick::{Pick, pick},
    window::Window,
};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};
use vanta_core::settings::appearance;

/// What one answer carries of a video. The engine asks again for the rest as it plays.
const PART: u64 = 1 << 20;
const PICTURES: &str = "*.png;*.jpg;*.jpeg;*.webp;*.avif;*.gif";
const VIDEOS: &str = "*.mp4;*.webm";

fn folder() -> PathBuf {
    app().folder.join("Wallpaper")
}

/// Asks for a file, keeps a copy and puts it up. `null` when the person changes their mind.
pub async fn choose(window: &Window, video: bool) -> Result<Value> {
    let kinds = if video { ("Videos", VIDEOS) } else { ("Pictures", PICTURES) };
    let Some(from) = pick(Some(window), Pick::Open(Some(kinds)), None).await? else { return Ok(Value::Null) };
    let ending = from.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    // A name can be typed into that window too.
    let fits = kinds.1.split(';').any(|k| k[2..] == ending);
    anyhow::ensure!(fits, "VANTA can't show a file of that kind here. It takes {}.", kinds.1.replace("*.", "").replace(';', ", "));
    let name = format!("{}.{ending}", vanta_core::new_id());
    let (folder, file) = (folder(), name.clone());
    exec::thread(move || {
        fs::create_dir_all(&folder)?;
        // The one before is gone once nothing shows it; what is still in use goes the next time.
        let old: Vec<_> = fs::read_dir(&folder)?.flatten().collect();
        fs::copy(&from, folder.join(file)).map(|_| old.iter().for_each(|f| _ = fs::remove_file(f.path())))
    })
    .await?
    .context("The file couldn't be copied")?;
    let address = json!(format!("/wallpaper/{name}"));
    for (key, value) in [(appearance::WALLPAPER_FILE.name, &address), (appearance::WALLPAPER.name, &json!(if video { "video" } else { "picture" }))] {
        let change = app().settings.borrow_mut().set(key, value).map_err(anyhow::Error::msg)?;
        app().take_settings(change);
    }
    Ok(address)
}

/// The file behind an address of the interface, when it is the wallpaper in use. No other file can be asked for.
pub fn file(path: &str) -> Option<PathBuf> {
    let name = path.strip_prefix("wallpaper/")?;
    let used = app().settings.borrow().get(&appearance::WALLPAPER_FILE);
    Some(if used.strip_prefix("/wallpaper/") == Some(name) { folder().join(name) } else { PathBuf::new() })
}

/// The status, the headers and the bytes that answer a request for the file, or for the part `wanted`, as a `Range` header
/// names it.
pub fn read(file: &Path, wanted: &str) -> (i32, String, Vec<u8>) {
    let kind = format!("Content-Type: {}", interface::kind(&file.to_string_lossy()));
    let read = || -> Result<(i32, String, Vec<u8>)> {
        let mut file = File::open(file)?;
        let length = file.metadata()?.len();
        if wanted.is_empty() {
            let mut bytes = vec![];
            file.read_to_end(&mut bytes)?;
            return Ok((200, format!("{kind}\r\nAccept-Ranges: bytes"), bytes));
        }
        let Some((from, to)) = part(wanted, length) else {
            return Ok((416, format!("{kind}\r\nContent-Range: bytes */{length}"), vec![]));
        };
        file.seek(SeekFrom::Start(from))?;
        let mut bytes = vec![];
        file.take(to - from).read_to_end(&mut bytes)?;
        Ok((206, format!("{kind}\r\nAccept-Ranges: bytes\r\nContent-Range: bytes {from}-{}/{length}", to - 1), bytes))
    };
    read().unwrap_or_else(|error| {
        log::error("reading the person's own wallpaper", &error);
        (404, kind.clone(), vec![])
    })
}

/// From where to where, the end not included. `None` when that isn't in the file.
fn part(wanted: &str, length: u64) -> Option<(u64, u64)> {
    let (from, to) = wanted.strip_prefix("bytes=")?.split_once('-')?;
    let (from, to) = match (from.parse::<u64>(), to.parse::<u64>()) {
        (Ok(from), Ok(to)) => (from, to.saturating_add(1).min(length)),
        (Ok(from), Err(_)) if to.is_empty() => (from, length),
        (Err(_), Ok(last)) if from.is_empty() => (length.saturating_sub(last), length),
        _ => return None,
    };
    (from < to).then(|| (from, to.min(from + PART)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_is_what_was_asked_for_and_never_too_much() {
        assert_eq!(part("bytes=0-", 50), Some((0, 50)));
        assert_eq!(part("bytes=0-", PART * 3), Some((0, PART)));
        assert_eq!(part("bytes=10-19", 50), Some((10, 20)));
        assert_eq!(part("bytes=40-99", 50), Some((40, 50)));
        assert_eq!(part("bytes=-5", 50), Some((45, 50)));
        for wrong in ["bytes=50-", "bytes=9-3", "bytes=-", "bytes=a-b", "lines=0-1", "bytes=0-1,5-6", "bytes=18446744073709551615-"] {
            assert_eq!(part(wrong, 50), None, "{wrong}");
        }
    }
}

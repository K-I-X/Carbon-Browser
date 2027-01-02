//! Extensions of the person's own. VANTA keeps a copy of each, because the engine loads it from its folder at every start.
use super::view_of;
use crate::{app::app, com::{flag, text, wide}, exec, pick::{Pick, pick}, wait, window::Window};
use anyhow::{Context, Result, ensure};
use std::{fs, io, path::{Path, PathBuf}};
use vanta_core::api::tools::Extension;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::core::Interface;

/// Where the copies for this window's pages are. Beside each copy stands a file with the extension's id as its name and the
/// copy's folder in it, which also tells the person's own from those the engine has in itself.
fn folder(window: &Window) -> Result<PathBuf> {
    let tab = app().active_tab(&window.id).context("This window has no tab.")?;
    let profile = app().profile_of(&tab).context("This window has no tab.")?;
    Ok(app().folder.join("Extensions").join(profile.name))
}

/// An id is letters only, so it can't lead to another folder.
fn note(folder: &Path, id: &str) -> Result<PathBuf> {
    ensure!(!id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase()), "There is no extension like that.");
    Ok(folder.join(format!("{id}.txt")))
}

fn about(extension: &ICoreWebView2BrowserExtension) -> Extension {
    unsafe {
        Extension { id: text(|t| extension.Id(t)), name: text(|t| extension.Name(t)), on: flag(|f| extension.IsEnabled(f)) }
    }
}

async fn installed(window: &Window) -> Result<Vec<(Extension, ICoreWebView2BrowserExtension)>> {
    let (view, folder) = (view_of(window).await?, folder(window)?);
    let profile: ICoreWebView2Profile7 = unsafe { view.core.Profile()?.cast()? };
    let list = wait!(ProfileGetBrowserExtensionsCompletedHandler, |done| profile.GetBrowserExtensions(&done))?;
    let Some(list) = list else { return Ok(vec![]) };
    let mut count = 0;
    unsafe { list.Count(&mut count)? };
    let all = (0..count).map(|at| unsafe { list.GetValueAtIndex(at) }).collect::<Result<Vec<_>, _>>()?;
    let all = all.into_iter().map(|e| (about(&e), e));
    Ok(all.filter(|(e, _)| note(&folder, &e.id).is_ok_and(|note| note.exists())).collect())
}

pub async fn list(window: &Window) -> Result<Vec<Extension>> {
    if window.ghost {
        return Ok(vec![]);
    }
    Ok(installed(window).await?.into_iter().map(|(about, _)| about).collect())
}

pub async fn add(window: &Window) -> Result<Option<Extension>> {
    ensure!(!window.ghost, "A Ghost window has no extensions.");
    let Some(from) = pick(Some(window), Pick::Folder, None).await? else { return Ok(None) };
    ensure!(from.join("manifest.json").is_file(), "There is no extension in that folder: it has no manifest.json.");
    let (folder, copy) = (folder(window)?, vanta_core::new_id());
    let to = folder.join(&copy);
    // A folder can't be copied into itself.
    ensure!(!to.starts_with(&from), "Pick the extension's own folder.");
    let target = to.clone();
    exec::thread(move || copy_folder(&from, &target)).await?.context("The extension couldn't be copied")?;
    let view = view_of(window).await?;
    let profile: ICoreWebView2Profile7 = unsafe { view.core.Profile()?.cast()? };
    let path = wide(&to);
    let added = async {
        let added = wait!(ProfileAddBrowserExtensionCompletedHandler, |done| profile.AddBrowserExtension(path.ptr(), &done))?;
        let added = about(&added.context("The browser engine gave no extension")?);
        fs::write(note(&folder, &added.id)?, &copy)?;
        Ok(added)
    };
    let added: Result<Extension> = added.await;
    if added.is_err() {
        _ = fs::remove_dir_all(&to);
    }
    added.map(Some).context("The browser engine doesn't take this extension")
}

pub async fn set(window: &Window, id: &str, on: bool) -> Result<()> {
    let extension = one(window, id).await?;
    wait!(BrowserExtensionEnableCompletedHandler -> (), |done| extension.Enable(on, &done))
}

pub async fn remove(window: &Window, id: &str) -> Result<()> {
    let extension = one(window, id).await?;
    wait!(BrowserExtensionRemoveCompletedHandler -> (), |done| extension.Remove(&done))?;
    let folder = folder(window)?;
    let note = note(&folder, id)?;
    let copy = fs::read_to_string(&note).unwrap_or_default();
    fs::remove_file(&note)?;
    // Only a name VANTA gave, never a way to somewhere else.
    if !copy.is_empty() && copy.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        _ = fs::remove_dir_all(folder.join(copy));
    }
    Ok(())
}

async fn one(window: &Window, id: &str) -> Result<ICoreWebView2BrowserExtension> {
    let all = if window.ghost { vec![] } else { installed(window).await? };
    all.into_iter().find(|(e, _)| e.id == id).map(|(_, e)| e).context("There is no extension like that.")
}

/// Files and folders only: a link could bring in what the person didn't pick.
fn copy_folder(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let (entry, kind) = entry.and_then(|e| e.file_type().map(|kind| (e, kind)))?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

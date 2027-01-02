//! Windows' own questions for a file or a folder.
use crate::{com::wide, exec, window::Window};
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use windows::Win32::{
    Foundation::{ERROR_CANCELLED, HWND},
    System::{Com::*, Ole::{OleInitialize, OleUninitialize}},
    UI::Shell::{Common::COMDLG_FILTERSPEC, *},
};

pub enum Pick {
    /// A file that is there. What kinds, as a name and endings like `*.png;*.jpg`; none is every kind.
    Open(Option<(&'static str, &'static str)>),
    /// A place for a file with this name.
    Save(PathBuf),
    Folder,
}

/// `None` when the person changes their mind. The question begins in the folder `from`. It runs on a thread of its own, as
/// Windows loads other programs' parts into it, and some take their time.
pub async fn pick(window: Option<&Window>, what: Pick, from: Option<&Path>) -> Result<Option<PathBuf>> {
    let (owner, from) = (window.map(|w| w.handle.0 as isize), from.map(Path::to_path_buf));
    exec::thread(move || {
        unsafe { OleInitialize(None) }.context("Windows' component system didn't start")?;
        let picked = ask(owner.map(|w| HWND(w as _)), what, from.as_deref());
        unsafe { OleUninitialize() };
        picked
    })
    .await
    .context("Windows' window for files broke down")?
}

fn ask(owner: Option<HWND>, what: Pick, from: Option<&Path>) -> Result<Option<PathBuf>> {
    unsafe {
        let class = if matches!(what, Pick::Save(_)) { &FileSaveDialog } else { &FileOpenDialog };
        let dialog: IFileDialog = CoCreateInstance(class, None, CLSCTX_INPROC_SERVER).context("Windows has no window for files")?;
        let more = match what {
            Pick::Open(_) => FOS_FILEMUSTEXIST,
            Pick::Save(_) => FOS_OVERWRITEPROMPT,
            Pick::Folder => FOS_PICKFOLDERS,
        };
        dialog.SetOptions(dialog.GetOptions()? | FOS_FORCEFILESYSTEM | more).context("setting up the window for files")?;
        match &what {
            Pick::Open(Some((name, endings))) => {
                let (name, endings) = (wide(name), wide(endings));
                let kinds = [COMDLG_FILTERSPEC { pszName: name.ptr(), pszSpec: endings.ptr() }];
                dialog.SetFileTypes(&kinds).context("saying what kinds of file fit")?;
            }
            Pick::Save(name) => {
                dialog.SetFileName(wide(name).ptr()).context("suggesting a name")?;
                if let Some(ending) = name.extension() {
                    // Without a list of kinds the ending typed by the person stays as it is.
                    dialog.SetDefaultExtension(wide(ending).ptr()).context("suggesting an ending")?;
                }
            }
            _ => {}
        }
        // One that is gone is no reason not to ask.
        if let Some(from) = from
            && let Ok(folder) = SHCreateItemFromParsingName::<_, _, IShellItem>(wide(from).ptr(), None)
        {
            dialog.SetFolder(&folder).context("beginning in a folder")?;
        }
        match dialog.Show(owner) {
            Err(error) if error.code() == ERROR_CANCELLED.to_hresult() => return Ok(None),
            shown => shown.context("showing the window for files")?,
        }
        let name = dialog.GetResult().context("reading what was picked")?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = name.to_string();
        CoTaskMemFree(Some(name.0 as _));
        Ok(Some(path?.into()))
    }
}

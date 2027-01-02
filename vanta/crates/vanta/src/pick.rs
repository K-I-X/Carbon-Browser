//! Windows' own questions for a file or a folder.
use crate::{com::wide, window::Window};
use anyhow::Result;
use std::path::{Path, PathBuf};
use windows::Win32::{Foundation::HWND, System::Com::*, UI::Shell::{Common::COMDLG_FILTERSPEC, *}};
use windows::core::Interface;

pub enum Pick<'a> {
    /// A file that is there. What kinds, as a name and endings like `*.png;*.jpg`; none is every kind.
    Open(Option<(&'a str, &'a str)>),
    /// A place for a file with this name.
    Save(&'a Path),
    Folder,
}

/// `None` when the person changes their mind. The question begins in the folder `from`.
pub fn pick(window: Option<&Window>, what: Pick, from: Option<&Path>) -> Result<Option<PathBuf>> {
    let owner: Option<HWND> = window.map(|w| w.handle);
    unsafe {
        let class = if matches!(what, Pick::Save(_)) { &FileSaveDialog } else { &FileOpenDialog };
        let dialog: IFileDialog = CoCreateInstance(class, None, CLSCTX_INPROC_SERVER)?;
        let more = match what {
            Pick::Open(_) => FOS_FILEMUSTEXIST,
            Pick::Save(_) => FOS_OVERWRITEPROMPT,
            Pick::Folder => FOS_PICKFOLDERS,
        };
        dialog.SetOptions(dialog.GetOptions()? | FOS_FORCEFILESYSTEM | more)?;
        match what {
            Pick::Open(Some((name, endings))) => {
                let (name, endings) = (wide(name), wide(endings));
                dialog.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: name.ptr(), pszSpec: endings.ptr() }])?;
            }
            Pick::Save(name) => {
                dialog.SetFileName(wide(name).ptr())?;
                if let Some(ending) = name.extension() {
                    // Without a list of kinds the ending typed by the person stays as it is.
                    dialog.SetDefaultExtension(wide(ending).ptr())?;
                }
            }
            _ => {}
        }
        // One that is gone is no reason not to ask.
        if let Some(from) = from
            && let Ok(folder) = SHCreateItemFromParsingName::<_, _, IShellItem>(wide(from).ptr(), None)
        {
            dialog.SetFolder(&folder)?;
        }
        // An error here is the person changing their mind.
        if dialog.cast::<IModalWindow>()?.Show(owner).is_err() {
            return Ok(None);
        }
        let name = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = name.to_string();
        CoTaskMemFree(Some(name.0 as _));
        Ok(Some(path?.into()))
    }
}

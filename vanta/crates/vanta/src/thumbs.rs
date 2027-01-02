//! The last picture of each tab's page, for the cards that show tabs without loading them. Kept in memory only.
// shortcut: after a restart a tab has no picture until it was used; keep them in a file when that is missed (never for Ghost)
use crate::{exec, wait, view::View};
use anyhow::{Context, Result};
use std::time::Duration;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::{
    Graphics::Imaging::*,
    System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IStream, STATFLAG_NONAME, STREAM_SEEK_SET,
    },
    UI::Shell::SHCreateMemStream,
};

/// Twice as wide as a card, for sharp screens.
const WIDTH: u32 = 560;

/// A small JPEG of what the page shows now. The page has to be visible.
pub async fn take(view: &View) -> Result<Vec<u8>> {
    let stream = unsafe { SHCreateMemStream(None) }.context("There is no memory for a picture")?;
    let core = view.core.clone();
    let target = stream.clone();
    let picture = async move {
        wait!(CapturePreviewCompletedHandler -> (), |done| {
            core.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG, &target, &done)
        })
    };
    // A page that was just hidden, or has never drawn, may never answer.
    exec::within(Duration::from_secs(3), picture).await.context("The page gave no picture")??;
    let large = read(&stream)?;
    exec::thread(move || {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
        let small = shrink(&large);
        unsafe { CoUninitialize() };
        small
    })
    .await?
}

fn read(stream: &IStream) -> Result<Vec<u8>> {
    unsafe {
        let mut about = Default::default();
        stream.Stat(&mut about, STATFLAG_NONAME)?;
        stream.Seek(0, STREAM_SEEK_SET, None)?;
        let mut bytes = vec![0; about.cbSize as usize];
        let mut got = 0;
        stream.Read(bytes.as_mut_ptr().cast(), bytes.len() as u32, Some(&mut got)).ok()?;
        bytes.truncate(got as usize);
        Ok(bytes)
    }
}

fn shrink(picture: &[u8]) -> Result<Vec<u8>> {
    unsafe {
        let windows: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let source = SHCreateMemStream(Some(picture)).context("There is no memory for a picture")?;
        let frame = windows.CreateDecoderFromStream(&source, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        let width = w.clamp(1, WIDTH);
        let scaler = windows.CreateBitmapScaler()?;
        scaler.Initialize(&frame, width, (h * width / w.max(1)).max(1), WICBitmapInterpolationModeFant)?;
        let target = SHCreateMemStream(None).context("There is no memory for a picture")?;
        let encoder = windows.CreateEncoder(&GUID_ContainerFormatJpeg, std::ptr::null())?;
        encoder.Initialize(&target, WICBitmapEncoderNoCache)?;
        let mut page = None;
        encoder.CreateNewFrame(&mut page, std::ptr::null_mut())?;
        let page = page.context("Windows can't write a picture")?;
        page.Initialize(None)?;
        page.WriteSource(&scaler, std::ptr::null())?;
        page.Commit()?;
        encoder.Commit()?;
        read(&target)
    }
}

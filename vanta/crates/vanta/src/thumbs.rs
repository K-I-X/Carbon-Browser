//! The last picture of each tab's page, for the cards that show tabs without loading them. Kept in memory only.
// shortcut: after a restart a tab has no picture until it was used; keep them in a file when that is missed (never for Ghost)
use crate::{exec, scene::Edges, wait, view::View};
use anyhow::{Context, Result, ensure};
use std::time::Duration;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::{
    Graphics::Imaging::*,
    System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IStream, STATFLAG_NONAME, STREAM_SEEK_SET,
    },
    UI::Shell::SHCreateMemStream,
};
use windows::core::{GUID, Interface};

/// Twice as wide as a card, for sharp screens.
const WIDTH: u32 = 560;

/// A small JPEG of what the page shows now. The page has to be visible.
pub async fn take(view: &View) -> Result<Vec<u8>> {
    let large = capture(view, COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG).await?;
    redraw(large, None, Some(WIDTH), &GUID_ContainerFormatJpeg).await
}

/// What the page shows now, as large as it is. The page has to be visible.
pub async fn capture(view: &View, format: COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT) -> Result<Vec<u8>> {
    let stream = unsafe { SHCreateMemStream(None) }.context("There is no memory for a picture")?;
    let core = view.core.clone();
    let target = stream.clone();
    let picture = async move {
        wait!(CapturePreviewCompletedHandler -> (), |done| core.CapturePreview(format, &target, &done))
    };
    // A page that was just hidden, or has never drawn, may never answer.
    exec::within(Duration::from_secs(3), picture).await.context("The page gave no picture")??;
    read(&stream)
}

/// The picture as a file of another kind: only a `part` of it, or not wider than `most`.
pub async fn redraw(picture: Vec<u8>, part: Option<Edges>, most: Option<u32>, kind: &'static GUID) -> Result<Vec<u8>> {
    exec::thread(move || {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
        let done = draw(&picture, part, most, kind);
        unsafe { CoUninitialize() };
        done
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

fn draw(picture: &[u8], part: Option<Edges>, most: Option<u32>, kind: &GUID) -> Result<Vec<u8>> {
    unsafe {
        let windows: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let source = SHCreateMemStream(Some(picture)).context("There is no memory for a picture")?;
        let frame = windows.CreateDecoderFromStream(&source, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h)?;
        let mut drawn: IWICBitmapSource = frame.cast()?;
        if let Some(part) = part {
            let (left, top) = (part.left.clamp(0, w as i32), part.top.clamp(0, h as i32));
            let (width, height) = (part.right.clamp(left, w as i32) - left, part.bottom.clamp(top, h as i32) - top);
            ensure!(width > 0 && height > 0, "Nothing of the page is in that part.");
            let clipper = windows.CreateBitmapClipper()?;
            clipper.Initialize(&drawn, &WICRect { X: left, Y: top, Width: width, Height: height })?;
            drawn = clipper.cast()?;
        }
        if let Some(most) = most.filter(|most| *most < w) {
            let scaler = windows.CreateBitmapScaler()?;
            scaler.Initialize(&drawn, most, (h * most / w).max(1), WICBitmapInterpolationModeFant)?;
            drawn = scaler.cast()?;
        }
        if *kind == GUID_ContainerFormatBmp {
            // The one form every program reads.
            drawn = WICConvertBitmapSource(&GUID_WICPixelFormat24bppBGR, &drawn)?;
        }
        let target = SHCreateMemStream(None).context("There is no memory for a picture")?;
        let encoder = windows.CreateEncoder(kind, std::ptr::null())?;
        encoder.Initialize(&target, WICBitmapEncoderNoCache)?;
        let mut page = None;
        encoder.CreateNewFrame(&mut page, std::ptr::null_mut())?;
        let page = page.context("Windows can't write a picture")?;
        page.Initialize(None)?;
        page.WriteSource(&drawn, std::ptr::null())?;
        page.Commit()?;
        encoder.Commit()?;
        read(&target)
    }
}

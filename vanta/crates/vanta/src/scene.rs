//! What is drawn in a window: a tree of DirectComposition visuals, one per web view.
use anyhow::{Context, Result};
use std::cell::{Cell, OnceCell};
use windows::Win32::{
    Foundation::HWND,
    Graphics::DirectComposition::*,
};
use windows::core::{IUnknown, Interface};
use windows_numerics::Matrix3x2;

/// A box in the window's own pixels, by its edges: neighbours that share an edge can't leave a gap.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Edges {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

thread_local! {
    /// One for every window, so a page can move from one window to another.
    static DEVICE: OnceCell<IDCompositionDesktopDevice> = const { OnceCell::new() };
}

fn device() -> Result<IDCompositionDesktopDevice> {
    DEVICE.with(|cell| {
        if let Some(device) = cell.get() {
            return Ok(device.clone());
        }
        let device: IDCompositionDesktopDevice =
            unsafe { DCompositionCreateDevice2(None::<&IUnknown>) }.context("Windows' compositor didn't start")?;
        Ok(cell.get_or_init(|| device).clone())
    })
}

/// Everything changed since the last time appears together.
pub fn commit() -> Result<()> {
    Ok(unsafe { device()?.Commit() }?)
}

pub struct Scene {
    /// Lets go of the window when dropped.
    _target: IDCompositionTarget,
    pages: IDCompositionVisual2,
    /// Pages drawn small: in front of the pages, behind the interface.
    previews: IDCompositionVisual2,
    interface: IDCompositionVisual2,
}

impl Scene {
    pub fn new(window: HWND) -> Result<Self> {
        unsafe {
            let device = device()?;
            let target = device.CreateTargetForHwnd(window, true).context("The window can't be drawn on")?;
            let root = device.CreateVisual()?;
            let (pages, previews, interface) = (device.CreateVisual()?, device.CreateVisual()?, device.CreateVisual()?);
            root.AddVisual(&pages, true, None::<&IDCompositionVisual>)?;
            root.AddVisual(&previews, true, &pages)?;
            root.AddVisual(&interface, true, &previews)?;
            target.SetRoot(&root)?;
            Ok(Self { _target: target, pages, previews, interface })
        }
    }

    pub fn show_interface(&self, layer: &Layer) -> Result<()> {
        Ok(unsafe { self.interface.AddVisual(&layer.visual, true, None::<&IDCompositionVisual>) }?)
    }

    /// The pages on screen and the small ones, each back to front.
    pub fn show_pages<'a>(&self, pages: impl Iterator<Item = &'a Layer>, previews: impl Iterator<Item = &'a Layer>) -> Result<()> {
        unsafe {
            // Both first: a page that goes from one to the other can only be in one at a time.
            self.pages.RemoveAllVisuals()?;
            self.previews.RemoveAllVisuals()?;
            for layer in pages {
                // With no reference, `false` puts it in front of the others.
                self.pages.AddVisual(&layer.visual, false, None::<&IDCompositionVisual>)?;
            }
            for layer in previews {
                self.previews.AddVisual(&layer.visual, false, None::<&IDCompositionVisual>)?;
            }
        }
        Ok(())
    }
}

pub struct Layer {
    pub visual: IDCompositionVisual3,
    clip: IDCompositionRectangleClip,
    last: Cell<Option<(Edges, f32, f32, f32)>>,
}

impl Layer {
    pub fn new() -> Result<Self> {
        unsafe {
            let device = device()?;
            let visual: IDCompositionVisual3 = device.CreateVisual()?.cast()?;
            visual.SetBorderMode(DCOMPOSITION_BORDER_MODE_SOFT)?;
            let clip = device.CreateRectangleClip()?;
            visual.SetClip(&clip)?;
            Ok(Self { visual, clip, last: Cell::default() })
        }
    }

    /// `scale` is the size it is drawn at: 1 is its own. `at` and `radius` are as they look on the screen.
    pub fn place(&self, at: Edges, radius: f32, opacity: f32, scale: f32) -> Result<()> {
        let new = Some((at, radius, opacity, scale));
        if self.last.replace(new) == new {
            return Ok(());
        }
        // The clip is scaled along with what it cuts.
        let own = |v: i32| v as f32 / scale;
        let radius = radius / scale;
        unsafe {
            let flat: &IDCompositionVisual = &self.visual;
            flat.SetTransform2(&Matrix3x2::scale(scale, scale))?;
            self.visual.SetOffsetX2(at.left as f32)?;
            self.visual.SetOffsetY2(at.top as f32)?;
            self.visual.SetOpacity2(opacity)?;
            let clip = &self.clip;
            clip.SetLeft2(0.0)?;
            clip.SetTop2(0.0)?;
            clip.SetRight2(own(at.right - at.left))?;
            clip.SetBottom2(own(at.bottom - at.top))?;
            clip.SetTopLeftRadiusX2(radius)?;
            clip.SetTopLeftRadiusY2(radius)?;
            clip.SetTopRightRadiusX2(radius)?;
            clip.SetTopRightRadiusY2(radius)?;
            clip.SetBottomLeftRadiusX2(radius)?;
            clip.SetBottomLeftRadiusY2(radius)?;
            clip.SetBottomRightRadiusX2(radius)?;
            clip.SetBottomRightRadiusY2(radius)?;
        }
        Ok(())
    }
}

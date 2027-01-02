//! What is drawn in a window: a tree of DirectComposition visuals, one per web view.
use anyhow::{Context, Result};
use std::cell::{Cell, OnceCell};
use windows::Win32::{
    Foundation::HWND,
    Graphics::DirectComposition::*,
};
use windows::core::{IUnknown, Interface};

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
    interface: IDCompositionVisual2,
}

impl Scene {
    pub fn new(window: HWND) -> Result<Self> {
        unsafe {
            let device = device()?;
            let target = device.CreateTargetForHwnd(window, true).context("The window can't be drawn on")?;
            let (root, pages, interface) = (device.CreateVisual()?, device.CreateVisual()?, device.CreateVisual()?);
            root.AddVisual(&pages, true, None::<&IDCompositionVisual>)?;
            root.AddVisual(&interface, true, &pages)?;
            target.SetRoot(&root)?;
            Ok(Self { _target: target, pages, interface })
        }
    }

    pub fn show_interface(&self, layer: &Layer) -> Result<()> {
        Ok(unsafe { self.interface.AddVisual(&layer.visual, true, None::<&IDCompositionVisual>) }?)
    }

    /// The pages on screen, back to front.
    pub fn show_pages<'a>(&self, layers: impl Iterator<Item = &'a Layer>) -> Result<()> {
        unsafe {
            self.pages.RemoveAllVisuals()?;
            for layer in layers {
                // With no reference, `false` puts it in front of the others.
                self.pages.AddVisual(&layer.visual, false, None::<&IDCompositionVisual>)?;
            }
        }
        Ok(())
    }
}

pub struct Layer {
    pub visual: IDCompositionVisual3,
    clip: IDCompositionRectangleClip,
    last: Cell<Option<(Edges, f32, f32)>>,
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

    pub fn place(&self, at: Edges, radius: f32, opacity: f32) -> Result<()> {
        if self.last.replace(Some((at, radius, opacity))) == Some((at, radius, opacity)) {
            return Ok(());
        }
        unsafe {
            self.visual.SetOffsetX2(at.left as f32)?;
            self.visual.SetOffsetY2(at.top as f32)?;
            self.visual.SetOpacity2(opacity)?;
            let clip = &self.clip;
            clip.SetLeft2(0.0)?;
            clip.SetTop2(0.0)?;
            clip.SetRight2((at.right - at.left) as f32)?;
            clip.SetBottom2((at.bottom - at.top) as f32)?;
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

//! Files, links and text dragged over the window, handed to whoever is under them. Dragging out is the engine's own.
use crate::{view::View, window};
use std::{cell::RefCell, rc::Rc};
use vanta_core::route::Target;
use windows::Win32::{
    Foundation::{HWND, POINT, POINTL},
    Graphics::Gdi::ScreenToClient,
    System::{
        Com::IDataObject,
        Ole::{DROPEFFECT, DROPEFFECT_NONE, IDropTarget, IDropTarget_Impl},
        SystemServices::MODIFIERKEYS_FLAGS,
    },
};
use windows::core::{Ref, Result, implement};

type Over = Option<(Target, Rc<View>)>;

#[implement(IDropTarget)]
pub struct DropTarget {
    window: HWND,
    /// What is being dragged and who it is over.
    now: RefCell<Option<(IDataObject, Over)>>,
}

impl DropTarget {
    pub fn new(window: HWND) -> Self {
        Self { window, now: RefCell::default() }
    }

    fn under(&self, at: &POINTL) -> Option<(Target, Rc<View>, POINT)> {
        let window = window::find(self.window)?;
        let mut point = POINT { x: at.x, y: at.y };
        unsafe { _ = ScreenToClient(self.window, &mut point) };
        let target = window.input.target(&window, point);
        let view = window.input.view(&window, &target)?;
        let point = view.inside(point);
        Some((target, view, point))
    }

    fn moved(&self, keys: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        let allowed = unsafe { *effect };
        let Some((data, before)) = self.now.borrow().clone() else { return Ok(()) };
        let under = self.under(at);
        let same = matches!((&before, &under), (Some((a, _)), Some((b, ..))) if a == b);
        let mut answer = allowed.0;
        unsafe {
            if !same && let Some((_, view)) = before {
                _ = view.composition.DragLeave();
            }
            match &under {
                Some((_, view, point)) if same => view.composition.DragOver(keys.0, *point, &mut answer)?,
                Some((_, view, point)) => view.composition.DragEnter(&data, keys.0, *point, &mut answer)?,
                None => answer = DROPEFFECT_NONE.0,
            }
            *effect = DROPEFFECT(answer);
        }
        *self.now.borrow_mut() = Some((data, under.map(|(target, view, _)| (target, view))));
        Ok(())
    }
}

impl IDropTarget_Impl for DropTarget_Impl {
    fn DragEnter(&self, data: Ref<IDataObject>, keys: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        *self.now.borrow_mut() = data.cloned().map(|data| (data, None));
        self.moved(keys, at, effect)
    }

    fn DragOver(&self, keys: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        self.moved(keys, at, effect)
    }

    fn DragLeave(&self) -> Result<()> {
        match self.now.take() {
            Some((_, Some((_, view)))) => unsafe { view.composition.DragLeave() },
            _ => Ok(()),
        }
    }

    fn Drop(&self, _: Ref<IDataObject>, keys: MODIFIERKEYS_FLAGS, at: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        // It may have moved since the last time Windows said so.
        self.moved(keys, at, effect)?;
        let Some((data, Some((_, view)))) = self.now.take() else { return Ok(()) };
        let Some((_, _, point)) = self.under(at) else { return Ok(()) };
        unsafe {
            let mut answer = (*effect).0;
            view.composition.Drop(&data, keys.0, point, &mut answer)?;
            *effect = DROPEFFECT(answer);
        }
        Ok(())
    }
}

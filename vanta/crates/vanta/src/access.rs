//! Screen readers. The window itself says only its name; what is inside it comes from the engine, which has one hidden
//! window per web view. Windows asks here who speaks for each of them.
use crate::{app::app, window::Window};
use windows::Win32::{
    Foundation::*,
    System::Variant::VARIANT,
    UI::Accessibility::*,
};
use windows::core::{Error, IUnknown, Interface, Result, implement};

#[implement(IRawElementProviderSimple, IRawElementProviderHwndOverride)]
struct Root(HWND);

impl IRawElementProviderSimple_Impl for Root_Impl {
    fn ProviderOptions(&self) -> Result<ProviderOptions> {
        Ok(ProviderOptions_ServerSideProvider | ProviderOptions_UseComThreading)
    }

    fn GetPatternProvider(&self, _: UIA_PATTERN_ID) -> Result<IUnknown> {
        Err(Error::empty())
    }

    fn GetPropertyValue(&self, _: UIA_PROPERTY_ID) -> Result<VARIANT> {
        Ok(VARIANT::default())
    }

    fn HostRawElementProvider(&self) -> Result<IRawElementProviderSimple> {
        unsafe { UiaHostProviderFromHwnd(self.0) }
    }
}

impl IRawElementProviderHwndOverride_Impl for Root_Impl {
    fn GetOverrideProviderForHwnd(&self, inner: HWND) -> Result<IRawElementProviderSimple> {
        let engine = app().engine().ok_or_else(Error::empty)?;
        unsafe { engine.environment.GetAutomationProviderForWindow(inner)?.cast() }
    }
}

pub fn answer(window: &Window, w: WPARAM, l: LPARAM) -> Option<LRESULT> {
    if l.0 as i32 != UiaRootObjectId {
        return None;
    }
    let root: IRawElementProviderSimple = Root(window.handle).into();
    Some(unsafe { UiaReturnRawElementProvider(window.handle, w, l, &root) })
}

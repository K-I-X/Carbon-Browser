//! The engine's calls as futures and its events as closures.
use std::cell::RefCell;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::System::Com::CoTaskMemFree;

/// Makes an engine call that answers later and waits for the answer: `wait!(Handler, |handler| call)`. Handlers that
/// carry only success or failure take `wait!(Handler -> (), |handler| call)`.
#[macro_export]
macro_rules! wait {
    ($handler:ident, |$made:ident| $call:expr) => {{
        let answer = {
            let (sender, receiver) = $crate::exec::answer();
            let $made = webview2_com::$handler::create(Box::new(move |result, value| {
                sender.send(result.map(|()| value));
                Ok(())
            }));
            #[allow(unused_unsafe, clippy::macro_metavars_in_unsafe)]
            unsafe { $call }.map(|_| receiver)
        };
        match answer {
            Ok(receiver) => receiver.await.and_then(|result| result.map_err(anyhow::Error::from)),
            Err(error) => Err(anyhow::Error::from(error)),
        }
    }};
    ($handler:ident -> (), |$made:ident| $call:expr) => {{
        let answer = {
            let (sender, receiver) = $crate::exec::answer();
            let $made = webview2_com::$handler::create(Box::new(move |result| {
                sender.send(result);
                Ok(())
            }));
            #[allow(unused_unsafe, clippy::macro_metavars_in_unsafe)]
            unsafe { $call }.map(|_| receiver)
        };
        match answer {
            Ok(receiver) => receiver.await.and_then(|result| result.map_err(anyhow::Error::from)),
            Err(error) => Err(anyhow::Error::from(error)),
        }
    }};
}

/// Listeners that stop when this is dropped.
#[derive(Default)]
pub struct Events(RefCell<Vec<Box<dyn FnOnce()>>>);

impl Events {
    pub fn keep(&self, remove: impl FnOnce() + 'static) {
        self.0.borrow_mut().push(Box::new(remove));
    }
}

impl Drop for Events {
    fn drop(&mut self) {
        for remove in self.0.take() {
            remove();
        }
    }
}

/// Listens to an engine event for as long as `$events` lives:
/// `on!(events, core, add_SourceChanged, remove_SourceChanged, SourceChangedEventHandler, |args| …)`.
/// The closure can be entered again while it runs, so it must not change what it captured except through cells.
#[macro_export]
macro_rules! on {
    ($events:expr, $source:expr, $add:ident, $remove:ident, $handler:ident, |$args:pat_param| $body:expr) => {{
        let source = $source.clone();
        let mut token = 0i64;
        let handler = webview2_com::$handler::create(Box::new(move |_, $args| {
            let result = $crate::com::attempt(|| {
                $body;
                #[allow(unreachable_code)]
                Ok(())
            });
            if let Err(error) = result {
                $crate::log::error(concat!("while handling ", stringify!($handler)), &error);
            }
            Ok(())
        }));
        unsafe { source.$add(&handler, &mut token) }?;
        $events.keep(move || _ = unsafe { source.$remove(token) });
    }};
}

/// Gives `?` in an event's closure somewhere to go.
pub fn attempt(work: impl FnOnce() -> anyhow::Result<()>) -> anyhow::Result<()> {
    work()
}

/// A text the engine hands over.
pub fn text(get: impl FnOnce(*mut PWSTR) -> windows::core::Result<()>) -> String {
    let mut raw = PWSTR::null();
    if get(&mut raw).is_err() || raw.is_null() {
        return String::new();
    }
    unsafe {
        let text = String::from_utf16_lossy(raw.as_wide());
        CoTaskMemFree(Some(raw.0 as _));
        text
    }
}

pub fn flag(get: impl FnOnce(*mut windows::core::BOOL) -> windows::core::Result<()>) -> bool {
    let mut value = windows::core::BOOL(0);
    get(&mut value).is_ok() && value.as_bool()
}

/// Text for Windows. Keep it in a variable for as long as the pointer is used.
pub struct Wide(Vec<u16>);

pub fn wide(text: impl AsRef<std::ffi::OsStr>) -> Wide {
    use std::os::windows::ffi::OsStrExt;
    Wide(text.as_ref().encode_wide().chain([0]).collect())
}

impl Wide {
    pub fn ptr(&self) -> PCWSTR {
        PCWSTR(self.0.as_ptr())
    }

    /// The letters, without the zero at the end.
    pub fn units(&self) -> &[u16] {
        &self.0[..self.0.len() - 1]
    }
}

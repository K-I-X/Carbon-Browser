//! The interface's own web view: its files, its address and its link to the program.
use crate::{app::app, areas, com::*, downloads, exec, input, log, on, view::*, wallpaper, window::{self, Window}};
use anyhow::{Context, Result};
use std::rc::Rc;
use vanta_core::api::{Outgoing, Request};
use vanta_core::route::Target;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::UI::{Input::KeyboardAndMouse::GetFocus, Shell::SHCreateMemStream};
use windows::core::{Interface, w};

include!(concat!(env!("OUT_DIR"), "/files.rs"));

const ORIGIN: &str = "https://vanta.ui/";
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; \
    font-src 'self'; media-src 'self' blob:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

pub fn kind(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or_default() {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "mp3" => "audio/mpeg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    }
}

/// Nothing but the files inside the program is ever answered, whatever was asked. `home` is the page of the origin itself.
pub fn file(address: &str, origin: &str, home: &str) -> Option<(&'static str, &'static [u8])> {
    let path = address.strip_prefix(origin)?.split(['?', '#']).next()?;
    let path = if path.is_empty() { home } else { path };
    FILES.iter().find(|(name, _)| &name[1..] == path).map(|(name, bytes)| (kind(name), *bytes))
}

pub fn respond(
    environment: &ICoreWebView2Environment14,
    args: &ICoreWebView2WebResourceRequestedEventArgs,
    policy: &str,
    found: Option<(&str, &[u8])>,
) -> Result<()> {
    let (kind, bytes) = found.unwrap_or(("text/plain", b""));
    respond_with(environment, args, policy, if found.is_some() { 200 } else { 404 }, &format!("Content-Type: {kind}"), bytes)
}

/// `more` are the headers this answer has besides those of every answer.
pub fn respond_with(
    environment: &ICoreWebView2Environment14,
    args: &ICoreWebView2WebResourceRequestedEventArgs,
    policy: &str,
    status: i32,
    more: &str,
    bytes: &[u8],
) -> Result<()> {
    let reason = match status {
        200 => w!("OK"),
        206 => w!("Partial Content"),
        416 => w!("Range Not Satisfiable"),
        _ => w!("Not Found"),
    };
    let headers = wide(format!(
        "{more}\r\nContent-Security-Policy: {policy}\r\nX-Content-Type-Options: nosniff\r\n\
         Cross-Origin-Resource-Policy: same-origin\r\nReferrer-Policy: no-referrer\r\nCache-Control: no-store"
    ));
    unsafe {
        let body = SHCreateMemStream(Some(bytes));
        Ok(args.SetResponse(&environment.CreateWebResourceResponse(body.as_ref(), status, reason, headers.ptr())?)?)
    }
}

/// Opens the interface in `window`.
pub async fn open(window: &Rc<Window>) -> Result<()> {
    let engine = app().engine().context("The browser engine isn't running")?;
    let profile = Profile { name: "Shell".into(), private: false };
    log::phase("asks for the interface's view");
    let view = Rc::new(View::new(&engine, window.handle, &profile, true).await?);
    log::phase("has the interface's view");
    unsafe {
        let settings: ICoreWebView2Settings8 = view.core.Settings()?.cast()?;
        settings.SetAreDefaultContextMenusEnabled(false)?;
        settings.SetAreDevToolsEnabled(cfg!(feature = "qa"))?;
        settings.SetAreHostObjectsAllowed(false)?;
        settings.SetAreBrowserAcceleratorKeysEnabled(false)?;
        settings.SetAreDefaultScriptDialogsEnabled(false)?;
        settings.SetIsStatusBarEnabled(false)?;
        settings.SetIsZoomControlEnabled(false)?;
        settings.SetIsPinchZoomEnabled(false)?;
        settings.SetIsSwipeNavigationEnabled(false)?;
        settings.SetIsPasswordAutosaveEnabled(false)?;
        settings.SetIsGeneralAutofillEnabled(false)?;
        view.core.AddWebResourceRequestedFilterWithRequestSourceKinds(
            w!("*"),
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
            COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
        )?;
    }
    let (events, core) = (&view.events, &view.core);
    let environment = engine.environment.clone();
    on!(events, core, add_WebResourceRequested, remove_WebResourceRequested, WebResourceRequestedEventHandler, |args| {
        let Some(args) = args else { return Ok(()) };
        let address = text(|t| unsafe { args.Request()?.Uri(t) });
        if let Some(icon) = address.strip_prefix(ORIGIN).and_then(|path| path.strip_prefix("favicon/")) {
            let (icon, environment) = (icon.to_string(), environment.clone());
            let deferral = unsafe { args.GetDeferral()? };
            exec::spawn(exec::PROGRAM, async move {
                let bytes = app().icon(&icon).await;
                let found = bytes.as_deref().map(|bytes| ("image/png", bytes));
                if let Err(error) = respond(&environment, &args, POLICY, found) {
                    log::error("showing a site's icon", &error);
                }
                _ = unsafe { deferral.Complete() };
            });
            return Ok(());
        }
        if let Some(file) = wallpaper::file(address.strip_prefix(ORIGIN).unwrap_or_default()) {
            let environment = environment.clone();
            let (wanted, deferral) = unsafe {
                let headers = args.Request()?.Headers()?;
                (text(|t| headers.GetHeader(w!("Range"), t)), args.GetDeferral()?)
            };
            exec::spawn(exec::PROGRAM, async move {
                let (status, more, bytes) = exec::thread(move || wallpaper::read(&file, &wanted)).await.unwrap_or_else(|_| (404, String::new(), vec![]));
                if let Err(error) = respond_with(&environment, &args, POLICY, status, &more, &bytes) {
                    log::error("showing the person's own wallpaper", &error);
                }
                _ = unsafe { deferral.Complete() };
            });
            return Ok(());
        }
        if let Some(tab) = address.strip_prefix(ORIGIN).and_then(|path| path.strip_prefix("thumb/")) {
            let picture = app().picture(tab.split('?').next().unwrap_or_default());
            respond(&environment, &args, POLICY, picture.as_deref().map(|bytes| ("image/jpeg", bytes)))?;
            return Ok(());
        }
        respond(&environment, &args, POLICY, file(&address, ORIGIN, "index.html"))?;
    });
    on!(events, core, add_NavigationStarting, remove_NavigationStarting, NavigationStartingEventHandler, |args| {
        let Some(args) = args else { return Ok(()) };
        if !text(|t| unsafe { args.Uri(t) }).starts_with(ORIGIN) {
            unsafe { args.SetCancel(true)? };
        }
    });
    on!(events, core, add_NewWindowRequested, remove_NewWindowRequested, NewWindowRequestedEventHandler, |args| {
        if let Some(args) = args {
            unsafe { args.SetHandled(true)? };
        }
    });
    on!(events, core, add_PermissionRequested, remove_PermissionRequested, PermissionRequestedEventHandler, |args| {
        let Some(args) = args else { return Ok(()) };
        let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
        unsafe { args.PermissionKind(&mut kind)? };
        // Paste in the menu of a text field. Nothing else is asked for.
        let paste = kind == COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ && text(|t| unsafe { args.Uri(t) }).starts_with(ORIGIN);
        unsafe { args.SetState(if paste { COREWEBVIEW2_PERMISSION_STATE_ALLOW } else { COREWEBVIEW2_PERMISSION_STATE_DENY })? };
    });
    let handle = window.handle;
    on!(events, core, add_WebMessageReceived, remove_WebMessageReceived, WebMessageReceivedEventHandler, |args| {
        let (Some(args), Some(window)) = (args, window::find(handle)) else { return Ok(()) };
        if !text(|t| unsafe { args.Source(t) }).starts_with(ORIGIN) {
            return Ok(());
        }
        let message = text(|t| unsafe { args.WebMessageAsJson(t) });
        let request: Request = serde_json::from_str(&message).context("The interface said something that isn't a request")?;
        // The engine is in the middle of its own work here, so the answer starts from the loop.
        exec::spawn(window.scope, answer(window.clone(), request));
    });
    // A file the person makes of their own things, such as all bookmarks. Nothing else is fetched from here.
    downloads::follow_folder(&view)?;
    on!(events, core, add_DownloadStarting, remove_DownloadStarting, DownloadStartingEventHandler, |args| {
        let (Some(args), Some(window)) = (args, window::find(handle)) else { return Ok(()) };
        if text(|t| unsafe { args.DownloadOperation()?.Uri(t) }).starts_with(&format!("blob:{ORIGIN}")) {
            downloads::starting(None, window.ghost, args)?;
        } else {
            unsafe { args.SetCancel(true)? };
        }
    });
    on!(events, core, add_ProcessFailed, remove_ProcessFailed, ProcessFailedEventHandler, |args| {
        let Some(args) = args else { return Ok(()) };
        let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
        unsafe { args.ProcessFailedKind(&mut kind)? };
        app().process_failed(kind, None);
        if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
            && let Some(window) = window::find(handle)
        {
            exec::spawn(exec::PROGRAM, async move { app().reopen_interface(&window) });
        }
    });
    input::follow(&view, Target::Interface, move || window::find(handle))?;
    view.scale(window.scale())?;
    window.scene.show_interface(&view.layer)?;
    *window.interface.borrow_mut() = Some(view.clone());
    window.arrange()?;
    // The window had the keyboard before there was anything to give it to.
    if unsafe { GetFocus() } == window.handle {
        view.focus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC)?;
    }
    view.navigate(ORIGIN)
}

async fn answer(window: Rc<Window>, request: Request) {
    let id = request.id;
    let area = request.area.clone();
    let done = areas::run(&window, request).await;
    let view = window.interface.borrow().clone();
    if let Some(view) = view {
        reply(&view, id, &area, done);
    }
}

pub fn reply(view: &View, id: u32, area: &str, done: Result<serde_json::Value>) {
    let reply = match done {
        Ok(ok) => Outgoing::Ok { re: id, ok },
        Err(error) => {
            log::error(&format!("a request to {area}"), &error);
            Outgoing::Err { re: id, err: error.to_string() }
        }
    };
    if let Err(error) = serde_json::to_string(&reply).map_err(Into::into).and_then(|json| view.post(&json)) {
        log::error("answering a request", &error);
    }
}

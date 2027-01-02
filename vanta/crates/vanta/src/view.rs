//! One web view in a window, without a window of its own: drawn through the compositor, given its mouse by hand.
use crate::{com::*, exec, scene::{Edges, Layer}, wait};
use anyhow::{Context, Result, bail};
use serde_json::json;
use std::cell::Cell;
use webview2_com::{CoreWebView2CustomSchemeRegistration, CoreWebView2EnvironmentOptions, Microsoft::Web::WebView2::Win32::*};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::core::{Interface, PCWSTR};

/// Chromium's own process, shared by every view.
#[derive(Clone)]
pub struct Engine {
    pub environment: ICoreWebView2Environment14,
}

/// Which cookies, storage and cache a view uses.
#[derive(Clone, PartialEq, Debug)]
pub struct Profile {
    pub name: String,
    /// Kept in memory only and gone with its last view.
    pub private: bool,
}

impl Engine {
    pub async fn start(folder: &std::path::Path) -> Result<Self> {
        let options = CoreWebView2EnvironmentOptions::default();
        // Fixed for as long as the engine runs, so everything a later feature needs is on from the start.
        unsafe {
            options.set_are_browser_extensions_enabled(true);
            // VANTA Search is a page at `vanta://search/`. No origin is allowed to ask for anything there but itself.
            let vanta = CoreWebView2CustomSchemeRegistration::new("vanta".into());
            vanta.set_treat_as_secure(true);
            vanta.set_has_authority_component(true);
            options.set_scheme_registrations(vec![Some(vanta.into())]);
            // Video as an overlay could freeze in full screen on NVIDIA cards while its sound played on.
            // The engine opens connections to an address before it asks who answers it. The interface's own name leads nowhere.
            let mut arguments = "--disable-direct-composition-video-overlays --host-resolver-rules=\"MAP vanta.ui ~NOTFOUND\"".to_owned();
            if cfg!(feature = "qa") {
                // A computer that runs tests has no speakers, and without an output Chromium plays nothing at all.
                arguments += " --disable-audio-output ";
                arguments += &std::env::var("VANTA_QA_ENGINE").unwrap_or_default();
            }
            options.set_additional_browser_arguments(arguments);
        }
        let options: ICoreWebView2EnvironmentOptions = options.into();
        let folder = wide(folder);
        let environment = wait!(CreateCoreWebView2EnvironmentCompletedHandler, |done| {
            CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), folder.ptr(), &options, &done)
        })
        .context("The browser engine didn't start")?
        .context("The browser engine didn't start")?;
        Ok(Self { environment: environment.cast().context("The browser engine is too old. Update Microsoft Edge WebView2.")? })
    }

    pub fn version(&self) -> String {
        text(|t| unsafe { self.environment.BrowserVersionString(t) })
    }

    /// Answers when the engine's process has ended and its files are closed.
    pub fn ended(&self) -> Result<exec::Receiver<()>> {
        let (sender, receiver) = exec::answer();
        let sender = Cell::new(Some(sender));
        let handler = webview2_com::BrowserProcessExitedEventHandler::create(Box::new(move |_, _| {
            if let Some(sender) = sender.take() {
                sender.send(());
            }
            Ok(())
        }));
        let mut token = 0;
        unsafe { self.environment.add_BrowserProcessExited(&handler, &mut token)? };
        Ok(receiver)
    }
}

pub struct View {
    pub controller: ICoreWebView2Controller4,
    pub composition: ICoreWebView2CompositionController3,
    pub core: ICoreWebView2_22,
    pub layer: Layer,
    /// Listeners that end with the view.
    pub events: Events,
    place: Cell<Edges>,
    shown: Cell<bool>,
    scale: Cell<f64>,
    closed: Cell<bool>,
}

impl View {
    /// `clear` leaves what the page doesn't paint see-through.
    pub async fn new(engine: &Engine, window: HWND, profile: &Profile, clear: bool) -> Result<Self> {
        let options: ICoreWebView2ControllerOptions3 =
            unsafe { engine.environment.CreateCoreWebView2ControllerOptions()?.cast()? };
        let name = wide(&profile.name);
        unsafe {
            options.SetProfileName(name.ptr())?;
            options.SetIsInPrivateModeEnabled(profile.private)?;
            let white = COREWEBVIEW2_COLOR { A: 255, R: 255, G: 255, B: 255 };
            options.SetDefaultBackgroundColor(if clear { Default::default() } else { white })?;
        }
        let composition = wait!(CreateCoreWebView2CompositionControllerCompletedHandler, |done| {
            engine.environment.CreateCoreWebView2CompositionControllerWithOptions(window, &options, &done)
        })
        .context("A page couldn't be opened")?
        .context("A page couldn't be opened")?;
        let controller: ICoreWebView2Controller4 = composition.cast()?;
        unsafe {
            let layer = Layer::new()?;
            composition.SetRootVisualTarget(&layer.visual)?;
            controller.SetShouldDetectMonitorScaleChanges(false)?;
            controller.SetBoundsMode(COREWEBVIEW2_BOUNDS_MODE_USE_RAW_PIXELS)?;
            let core: ICoreWebView2_22 = controller.CoreWebView2()?.cast()?;
            Ok(Self {
                controller,
                composition: composition.cast()?,
                core,
                layer,
                events: Events::default(),
                place: Cell::default(),
                shown: Cell::new(true),
                scale: Cell::default(),
                closed: Cell::default(),
            })
        }
    }

    /// In the window's pixels. Nothing changes on screen before `scene::commit`.
    pub fn place(&self, at: Edges, radius: f32, opacity: f32) -> Result<()> {
        if self.place.replace(at) != at {
            unsafe {
                self.controller.SetBounds(RECT { left: at.left, top: at.top, right: at.right, bottom: at.bottom })?
            };
        }
        self.layer.place(at, radius, opacity, 1.0)
    }

    /// Draws it small, as wide as `at`, without the page noticing: it keeps its own size. One that was never on the
    /// screen takes `usual`.
    pub fn place_small(&self, at: Edges, usual: Edges, radius: f32, opacity: f32) -> Result<()> {
        if self.place.get() == Edges::default() {
            self.place(usual, 0.0, 0.0)?;
        }
        let own = self.place.get();
        let scale = (at.right - at.left) as f32 / (own.right - own.left).max(1) as f32;
        self.layer.place(at, radius, opacity, scale.max(0.01))
    }

    pub fn at(&self) -> Edges {
        self.place.get()
    }

    pub fn show(&self, on: bool) -> Result<()> {
        if self.shown.replace(on) != on {
            unsafe {
                self.controller.SetIsVisible(on)?;
                // Chromium lets go of caches it can build again. A measurement may ask what that is worth.
                let memory = if on || cfg!(feature = "qa") && std::env::var_os("VANTA_QA_GREEDY").is_some() { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW };
                self.core.SetMemoryUsageTargetLevel(memory)?;
            }
        }
        Ok(())
    }

    pub fn scale(&self, scale: f64) -> Result<()> {
        if self.scale.replace(scale) != scale {
            unsafe { self.controller.SetRasterizationScale(scale)? };
        }
        Ok(())
    }

    /// A point in the window as the view counts it.
    pub fn inside(&self, point: POINT) -> POINT {
        let at = self.place.get();
        POINT { x: point.x - at.left, y: point.y - at.top }
    }

    /// The engine's mouse events have the numbers of Windows' own messages.
    pub fn mouse(&self, message: u32, keys: u32, data: u32, point: POINT) -> Result<()> {
        unsafe {
            self.composition.SendMouseInput(
                COREWEBVIEW2_MOUSE_EVENT_KIND(message as i32),
                COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS(keys as i32),
                data,
                self.inside(point),
            )?
        };
        Ok(())
    }

    /// The pointer is somewhere else now.
    pub fn mouse_left(&self) -> Result<()> {
        let none = COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS_NONE;
        Ok(unsafe { self.composition.SendMouseInput(COREWEBVIEW2_MOUSE_EVENT_KIND_LEAVE, none, 0, POINT::default()) }?)
    }

    pub fn focus(&self, reason: COREWEBVIEW2_MOVE_FOCUS_REASON) -> Result<()> {
        Ok(unsafe { self.controller.MoveFocus(reason) }?)
    }

    pub fn navigate(&self, address: &str) -> Result<()> {
        let address = wide(address);
        Ok(unsafe { self.core.Navigate(address.ptr()) }?)
    }

    pub fn source(&self) -> String {
        text(|t| unsafe { self.core.Source(t) })
    }

    /// A command of the DevTools protocol.
    pub async fn devtools(&self, method: &str, args: serde_json::Value) -> Result<serde_json::Value> {
        let (core, method, args) = (self.core.clone(), wide(method), wide(args.to_string()));
        let mut work = std::pin::pin!(async move {
            wait!(CallDevToolsProtocolMethodCompletedHandler, |done| {
                core.CallDevToolsProtocolMethod(method.ptr(), args.ptr(), &done)
            })
        });
        // A view that is closed, or whose engine died, leaves its calls without any answer.
        while !self.closed.get() {
            if let Some(json) = exec::within(std::time::Duration::from_secs(1), work.as_mut()).await {
                return Ok(serde_json::from_str(&json?)?);
            }
        }
        bail!("the page was closed")
    }

    /// Runs a script in the page and returns what it came to. `ExecuteScript` would count as the person's own click and
    /// let the page open pop-ups and play sound.
    pub async fn eval(&self, script: &str) -> Result<serde_json::Value> {
        self.evaluate(json!({ "expression": script, "returnByValue": true, "awaitPromise": true, "userGesture": false })).await
    }

    /// The same, but apart from the page's own scripts, which can't change what it finds there. `person` is for what the
    /// person just asked for: some things a page may only do then.
    pub async fn eval_apart(&self, script: &str, person: bool) -> Result<serde_json::Value> {
        let tree = self.devtools("Page.getFrameTree", json!({})).await?;
        let world = json!({ "frameId": tree["frameTree"]["frame"]["id"], "worldName": "vanta" });
        let world = self.devtools("Page.createIsolatedWorld", world).await?;
        let world = &world["executionContextId"];
        self.evaluate(json!({ "expression": script, "contextId": world, "returnByValue": true, "awaitPromise": true, "userGesture": person })).await
    }

    async fn evaluate(&self, args: serde_json::Value) -> Result<serde_json::Value> {
        let mut answer = self.devtools("Runtime.evaluate", args).await?;
        if let Some(error) = answer.get("exceptionDetails") {
            bail!("the script failed: {}", error["exception"]["description"].as_str().unwrap_or("no reason given"));
        }
        Ok(answer["result"]["value"].take())
    }

    pub fn post(&self, json: &str) -> Result<()> {
        let json = wide(json);
        Ok(unsafe { self.core.PostWebMessageAsJson(json.ptr()) }?)
    }
}

impl View {
    /// Ends the page, whoever still holds the view.
    pub fn is_closed(&self) -> bool {
        self.closed.get()
    }

    pub fn close(&self) {
        if !self.closed.replace(true) {
            // Closing a view inside one of its own events would pull it out from under the engine.
            let controller = self.controller.clone();
            exec::spawn(exec::PROGRAM, async move { _ = unsafe { controller.Close() } });
        }
    }
}

impl Drop for View {
    fn drop(&mut self) {
        self.close();
    }
}

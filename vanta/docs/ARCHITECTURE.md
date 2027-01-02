# How VANTA is built

VANTA is a Windows browser. The program is Rust; web pages are drawn by Chromium through WebView2; the interface is a
small TypeScript app that VANTA draws on top of the pages. Why WebView2 and not CEF: [ENGINE.md](ENGINE.md).

    crates/vanta-core   Logic with no operating-system code: data, storage, search, blocking, AI, sync. Tested on any system.
    crates/vanta-search  The search engine: understanding, VANTA's index, ranking, sources. No operating-system code.
    crates/vanta-index   Builds and checks the index, and can serve it. Not part of what people install. [SEARCH.md](SEARCH.md)
    crates/vanta        The Windows program: window, pages, input, downloads, measurements, credentials, updates.
    ui                  The interface: Preact, TypeScript, its own styles and icons.
    installer           The Inno Setup script that makes VANTA-Setup.exe.
    tests               Tests that drive the real program on Windows.

A macOS or Linux version would replace `crates/vanta` and keep the other two.

## The window

One borderless native window with no drawing surface of its own (`WS_EX_NOREDIRECTIONBITMAP`), so Windows' Mica or Acrylic
shows through wherever nothing is drawn. Inside it is a DirectComposition tree:

    root
    ├── pages     one visual per visible tab, clipped to its pane with rounded corners
    └── interface one visual over the whole window, see-through where a page shows

Every WebView2, the interface's too, is hosted through `ICoreWebView2CompositionController`. That is what lets menus, the
command palette, toasts and Peek lie over a live page, lets pages have rounded corners, and lets panes move smoothly. In
exchange VANTA does by hand what a child window gets for free:

- **Mouse.** The window gets every mouse message and hands it on with `SendMouseInput`. Who gets it is decided in one pure
  function in `vanta-core` from the last `LayoutReport`: the interface when `modal` is set or the point is in an `over`
  rectangle; otherwise the page whose pane holds the point; otherwise the interface. A press keeps the mouse with whoever
  got it until the button is released. Leaving a target sends it a mouse-leave.
- **Title bar.** `WM_NCHITTEST` answers from `drag`, `no_drag`, `maximize` and the resize borders, so moving, snapping,
  double-clicking and Windows 11's snap layouts are Windows' own. The interface still gets hover and press over them.
- **Touch and pen** through `SendPointerInput`. **Dropping** through the controller's drag interface, **dragging out**
  through `DragStarting`. **Cursor** from `CursorChanged`. **Screen readers** through the automation provider of the web
  view that owns each internal window (`IRawElementProviderHwndOverride`).
- **Scale.** Everything in the protocol is in CSS pixels; the program converts with the window's own DPI and follows
  `WM_DPICHANGED`.

The interface decides the layout and reports it. While a window is being resized the program moves the panes itself from the
insets of the last report, so pages don't trail behind the edge.

## Trust

- The interface and web pages never share a renderer or a profile. The interface loads only from `https://vanta.ui/`,
  answered from files inside the program; any other navigation there is refused. It has a strict content security policy.
- Commands are accepted from the interface's own web view, from that address, and nowhere else. Web pages have no host
  objects. The few page scripts that talk back (passwords, media) have their own narrow messages, each checked as
  untrusted text, with the page's address taken from the engine and never from the message.
- The engine's sandbox, site isolation, certificate checks and SmartScreen stay on. No flag that weakens them is ever passed.
- Secrets (passwords, API keys, sync keys) are encrypted with Windows' DPAPI or kept in Credential Manager. They are never
  logged, never sent to the interface unless the person asks to see one, and never sent to an AI provider.
- Text from web pages, feeds, models and files is data. It is never run, never put into HTML unescaped, and never obeyed.

## Threads

One thread owns the windows and every WebView2 object. It runs the message loop and a small executor, so a command handler
is an `async fn` that awaits the engine without blocking. Anything slow (files, network, SQLite, filter lists, pictures)
runs on other threads and comes back as a future. There is no tokio.

Shared state on the window thread is `Rc` with `Cell` and `RefCell`. **Never hold a borrow across an `await` or a call into
WebView2 or Win32**: both can run other handlers before they return. Copy what you need, drop the borrow, then call.

    // Wrong: `Navigate` can raise NavigationStarting, which borrows the tabs again and panics.
    self.tabs.borrow_mut().get_mut(id)?.view.navigate(url)?;
    // Right
    let view = self.tabs.borrow().get(id)?.view.clone();
    view.navigate(url)?;

## Messages

`crates/vanta-core/src/api/` holds every message as a Rust type, one file per area. `cargo test -p vanta-core` writes the
TypeScript twins to `ui/src/api/gen/` (committed). A new area is: a file there, a handler in `crates/vanta/src/areas/`, one
line in the dispatcher.

State lives in the program. The interface keeps a copy, redraws from events, and never invents state: when it shows a tab as
muted it is because the program said so. An error reply is a sentence a person can act on.

## Data

`%LOCALAPPDATA%\VANTA`: one SQLite file (`vanta.db`, write-ahead log), the engine's own folder (`Engine`), and `errors.log`. The
ordinary browsing profile in it is called `Default`, because people coming from Carbon keep their sign-ins that way
([FROM-CARBON.md](FROM-CARBON.md)). The schema
is a list of numbered steps that only ever grows. Every feature's tables are its own. Saving is continuous, so a crash loses
at most the last moment; the next start notices that the last one didn't end properly and offers the session back.

Ghost windows never touch `vanta.db`, favicon or thumbnail files, or Recall. Their engine profile is private and is deleted
when the last one closes.

## Rules for the code

- The smallest code that fully does the job. No option, layer or abstraction nobody needs yet. Few dependencies.
- No `unwrap` or `panic` on anything that comes from outside. Errors carry what was being done.
- Comments say why, never what. Names are plain words.
- Logic gets a test in `vanta-core`, where it runs in a second. The window gets a test in `tests/`, on real Windows.
- **Nothing pretends.** No button without its function, no number that wasn't measured, no status for a thing that isn't
  connected. If a feature can't be built, it is not in the interface, and [LIMITATIONS.md](LIMITATIONS.md) says why.
- Words in the interface: plain, short, sentence case, no exclamation marks, no hype.

## Building and checking

    cd ui && npm ci && npm run build                       # the interface, into ui/dist, which the program embeds
    cargo test -p vanta-core                               # logic, and the TypeScript types
    cargo clippy --workspace --target x86_64-pc-windows-gnu -- -D warnings   # checks the Windows program from Linux
    cargo build --release --target x86_64-pc-windows-msvc  # the real thing, on Windows

Test builds have the cargo feature `qa`, which adds a local test channel. Releases never have it.

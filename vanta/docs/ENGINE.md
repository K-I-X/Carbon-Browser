# Which engine, and why

**VANTA uses WebView2.** CEF was compared on every point below and has real advantages, but it loses on the three that
decide this browser:

1. **Security fixes.** Microsoft updates WebView2 on people's computers every two weeks. With CEF, VANTA would have to ship
   every engine fix itself, late, and without a signing certificate it can't use CEF's own updater.
2. **Video and sound.** WebView2 plays H.264 and AAC. CEF's ready-made builds don't, and turning them on means building
   Chromium and holding patent licences.
3. **The interface and extensions together.** VANTA draws its menus, panes and rounded corners over live pages. CEF can do
   that only in its "Alloy" style, which has no extensions. Its "Chrome" style has extensions, but draws in windows of its
   own. WebView2 does both at once, with gaps listed in [LIMITATIONS.md](LIMITATIONS.md).

Read on 2 January 2027: WebView2's documentation at commit e5ec98f, its SDK 1.0.4443.33 and feedback repository, CEF at commit
0b90c4d, the crates `cef` 158.1.1+158.0.7 and `webview2-com` 0.39.1, and Chromium's main branch. This was reading, not
measuring: neither engine was run for this page. "Unconfirmed" marks what no source settled.

## Side by side

| | WebView2 | CEF |
|---|---|---|
| **Who ships security fixes** | Microsoft. The Evergreen runtime updates itself [[evergreen]], every two weeks since version 152 [[w151]]. VANTA does nothing. | Each app. Builds follow Chromium's stable, extended and long-term branches, made by hand, so "there will likely be a delay" [[branches]]. Only even versions are made; 158, the newest crate's, is already off the supported list. Since 151 a shared installer library can update CEF, but the app must be signed with a certificate [[cef-installer]]. |
| **H.264, AAC** | Yes, as in Edge. | Off in ready-made builds [[cef-3559]]; Chromium turns them on only for Google's own builds [[features.gni]]. |
| **HEVC** | As in Edge: needs Windows' HEVC extension and a working decoder [[edge-video]]. One open report of a blank picture on some Windows Pro machines [[wv-4285]]. | No, for the same reason as H.264. |
| **Protected video** | PlayReady; a user reports that the fixed runtime lacks it [[wv-4632]]. Widevine: an open request [[wv-4828]] and a report of it failing now and then [[wv-2021]]; **unconfirmed**. | Widevine is built in [[gn_args]]; which services accept it is unconfirmed. |
| **Sandbox with a Rust program** | On, whatever the host program is: the engine is a separate program. | Since 138 the app must be a DLL started by CEF's own `bootstrap.exe`, or the sandbox is off [[cef-sandbox]]. The Rust crate supports that. |
| **Extensions: installing** | One call, from an unpacked folder only [[wv-idl]]. Microsoft doesn't plan store installs [[wv-3694]]. VANTA fetches and unpacks the package itself. | Chrome style only: `--load-extension` and the `chrome://extensions` page. No call to install or list them [[cef-3450]]. Alloy supports only what its PDF viewer needs [[cef-4255]]. |
| **Extensions: popup, options, side panel** | They load but have "missing UI entry points" [[wv-idl]]. VANTA opens their pages itself. A page opened that way says it is a tab [[wv-5805]], and `tabs.query` inside a popup finds the popup [[wv-3854]]. | Real ones, in Chrome style. |
| **Extensions: blocking rules (`declarativeNetRequest`)** | **Unconfirmed**: people load uBlock Origin Lite [[wv-3694]], and no source says its rules apply. Test before promising it. | As in Chrome, in Chrome style (unconfirmed by test). |
| **Extensions: private windows** | Don't run, and can't be allowed to [[wv-5081]]. | Unconfirmed. |
| **Drawing over pages** | Composition hosting: the page is a DirectComposition visual, and VANTA sends the input [[hosting]]. | Windowless rendering gives a shared texture to draw yourself, and "will always use Alloy style" [[cef-runtime]]. CEF's own windows hold one Chrome-style page each [[cef-runtime]], so no split screen of them. |
| **Blocking requests** | `WebResourceRequested` sees requests before they leave, those of frames and workers too, if the filter asks for them [[wv-idl]]. | `CefResourceRequestHandler`, the same. |
| **Changing responses** | Replace a whole response, or use the `Fetch` tools protocol. | Also `CefResponseFilter`, which edits the stream. Better. |
| **Profiles and private windows** | Many named profiles in one engine, each ordinary or InPrivate [[wv-idl]]. | The same, through request contexts; an empty cache path keeps it in memory. |
| **Permissions** | An event for each request, and saved answers can be listed and changed. | An event for each request [[cef-permission]]. |
| **Downloads** | Events, pause, resume, cancel, the reason it stopped, SmartScreen. | Events, pause, resume, cancel. No SmartScreen. |
| **Printing, PDF** | Print dialog, silent print, PDF to a file or a stream. Edge's PDF viewer without its notes and highlights [[browser-features]]. | Print dialog, PDF to a file, Chromium's PDF viewer. |
| **Find in page** | Own bar possible. Not in PDFs [[wv-idl]]: there the PDF viewer's own search is used. | Own bar possible. |
| **Tab sleep and memory target** | `TrySuspend` and `MemoryUsageTargetLevel`, both "best effort" [[wv-idl]]. | No such calls; tools protocol only. |
| **Measuring each tab** | Process ids and the frames in each [[process-model]]; VANTA reads processor and memory figures from Windows. | `CefTaskManager` gives processor, memory and graphics memory for each task [[cef-tasks]]. Better. |
| **Site isolation** | On [[process-model]]. | On, as in Chromium. |
| **Secure DNS** | No setting [[wv-1029]]. A way through the engine's own preference file is **unconfirmed** and needs a test. | Chromium's preferences can be set by a call (`CefPreferenceManager`; not tried). Better. |
| **Certificates, HTTPS first** | An event for a bad certificate. HTTPS first is VANTA's own work. | The same. |
| **Passkeys, sign-in** | Passkeys work; the last two fixes to their prompts came with [153](https://github.com/MicrosoftDocs/edge-developer/blob/main/microsoft-edge/webview2/release-notes/runtime/153.md) and [156](https://github.com/MicrosoftDocs/edge-developer/blob/main/microsoft-edge/webview2/release-notes/runtime/156.md). Google may refuse sign-in in embedded engines; reports differ [[wv-1647]]. | Passkeys unconfirmed. Google's rule is about embedded engines in general. |
| **Warnings for bad sites and files** | SmartScreen, on by default. | None from Microsoft. Google's Safe Browsing: unconfirmed. |
| **Default browser** | Windows' rules, the same for both: the person chooses in Settings. | The same. |
| **Download size** | The runtime is part of Windows 11 and on most Windows 10 computers [[evergreen]]; otherwise a 2 MB starter fetches it [[distribution]]. | 193 MB compressed for 64-bit Windows (NuGet package 158.0.7), or the shared installer. |
| **Memory** | Not compared. Both are Chromium with the same processes. WebView2 programs share the engine's files on disk, not its processes. | Not compared. |
| **macOS and Linux** | No [[wv-index]]. | Yes, both. |

## What speaks for CEF

Real extension pages, figures for every tab, editing responses, secure DNS by a call, and macOS and Linux. If VANTA were
a plain window with Chrome's own toolbar, a signing certificate and a licence for the codecs, CEF would be the better choice.

## What would change the decision

- macOS or Linux becomes the first target. `vanta-core` and the interface carry over; `crates/vanta` is rewritten on that
  system's engine or on CEF.
- CEF lets Chrome-style pages be drawn by the app. An older wish for Chrome pages inside another window is still open [[cef-3294]].
- Microsoft stops updating the runtime for programs like this one, or blocks browsers built on it.

## Rules that follow

- **Evergreen only.** A fixed runtime would put the updates back on VANTA, and reportedly lacks PlayReady.
- **Keep WebView2's own user agent.** In the Google report a made-up one was what set off the refusal [[wv-1647]].
- **Plan for Manifest V3 extensions only.** Edge has been turning V2 off since August 2026 (press reports; what that does to
  WebView2 is unconfirmed).
- **`webview2-com` 0.39.1 is built from SDK 1.0.3800.47.** It lacks 35 newer interfaces, none of which VANTA needs so far, and
  three permission kinds: 13 persistent storage, 14 local network, 15 loopback network. Match those by number.
- **Anything newer than the runtime a person has must be asked for, not assumed**: a failed cast means "not here yet".
- **Flags are for testing.** Microsoft asks apps not to ship them [[flags]]. Others can set flags for any WebView2 program through
  an environment variable or a policy key [[wv-idl]], so VANTA can't promise that none is set; it only never sets one that
  weakens security.

[evergreen]: https://github.com/MicrosoftDocs/edge-developer/blob/main/microsoft-edge/webview2/concepts/evergreen-vs-fixed-version.md
[w151]: https://github.com/MicrosoftDocs/edge-developer/blob/main/microsoft-edge/webview2/release-notes/runtime/151.md
[distribution]: https://github.com/MicrosoftDocs/edge-developer/blob/main/microsoft-edge/webview2/concepts/distribution.md
[browser-features]: https://github.com/MicrosoftDocs/edge-developer/blob/main/microsoft-edge/webview2/concepts/browser-features.md
[process-model]: https://github.com/MicrosoftDocs/edge-developer/blob/main/microsoft-edge/webview2/concepts/process-model.md
[hosting]: https://github.com/MicrosoftDocs/edge-developer/blob/main/microsoft-edge/webview2/concepts/windowed-vs-visual-hosting.md
[flags]: https://github.com/MicrosoftDocs/edge-developer/blob/main/microsoft-edge/webview2/concepts/webview-features-flags.md
[wv-index]: https://github.com/MicrosoftDocs/edge-developer/blob/main/microsoft-edge/webview2/index.md
[wv-idl]: https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.4443.33
[edge-video]: https://learn.microsoft.com/en-us/troubleshoot/microsoft-edge/development/video-playback-issues
[wv-1029]: https://github.com/MicrosoftEdge/WebView2Feedback/issues/1029
[wv-1647]: https://github.com/MicrosoftEdge/WebView2Feedback/issues/1647
[wv-2021]: https://github.com/MicrosoftEdge/WebView2Feedback/issues/2021
[wv-3694]: https://github.com/MicrosoftEdge/WebView2Feedback/issues/3694
[wv-3854]: https://github.com/MicrosoftEdge/WebView2Feedback/issues/3854
[wv-4285]: https://github.com/MicrosoftEdge/WebView2Feedback/issues/4285
[wv-4632]: https://github.com/MicrosoftEdge/WebView2Feedback/issues/4632
[wv-4828]: https://github.com/MicrosoftEdge/WebView2Feedback/issues/4828
[wv-5081]: https://github.com/MicrosoftEdge/WebView2Feedback/issues/5081
[wv-5805]: https://github.com/MicrosoftEdge/WebView2Feedback/issues/5805
[branches]: https://github.com/chromiumembedded/cef/blob/master/docs/branches_and_building.md
[cef-installer]: https://github.com/chromiumembedded/cef/blob/master/docs/installer.md
[cef-sandbox]: https://github.com/chromiumembedded/cef/blob/master/docs/sandbox_setup.md
[cef-runtime]: https://github.com/chromiumembedded/cef/blob/master/include/internal/cef_types_runtime.h
[cef-tasks]: https://github.com/chromiumembedded/cef/blob/master/include/cef_task_manager.h
[cef-permission]: https://github.com/chromiumembedded/cef/blob/master/include/cef_permission_handler.h
[gn_args]: https://github.com/chromiumembedded/cef/blob/master/tools/gn_args.py
[features.gni]: https://github.com/chromium/chromium/blob/main/build/config/features.gni
[cef-3294]: https://github.com/chromiumembedded/cef/issues/3294
[cef-3450]: https://github.com/chromiumembedded/cef/issues/3450
[cef-3559]: https://github.com/chromiumembedded/cef/issues/3559
[cef-4255]: https://github.com/chromiumembedded/cef/issues/4255

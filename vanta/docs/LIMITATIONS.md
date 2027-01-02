# What VANTA can't do

Only things that the engine, Windows or an outside service makes impossible, in the order of the brief. Each says why, and
what VANTA does instead. Whether the "instead" is built yet is in [CHECKLIST.md](CHECKLIST.md). Sources for the engine are in
[ENGINE.md](ENGINE.md). **To test** marks what could not be settled by reading and needs a run on Windows.

## 2. Technology

| Can't | Why | Instead |
|---|---|---|
| macOS and Linux | WebView2 exists for Windows only. | `vanta-core` and the interface don't depend on Windows. |

## 3 and 12. Design and Studio

| Can't | Why | Instead |
|---|---|---|
| Set how strongly the desktop blurs through the window | Windows offers three ready materials with no strength, on Windows 11 only. | The blur setting works on VANTA's own surfaces; behind the window the choice is between Windows' materials. On Windows 10 the window is solid. |
| Blur a live page behind a menu with CSS | The page and the interface are separate pictures that Windows puts together; CSS blurs only what is in its own document. **To test.** | Nearly solid menus over pages. |

## 4. First launch

| Can't | Why | Instead |
|---|---|---|
| Make VANTA the default browser by itself | Windows lets only the person change it, and guards the setting with a driver. | VANTA registers itself and opens its page in Windows' settings. |
| Read all passwords from Chrome, and from others that use the same protection | Since version 127 Chrome ties them to its own program. Which of Edge, Brave and Opera do so today is unconfirmed, so VANTA checks each password's own mark. | It imports what it can read, says how many it couldn't, and guides the person through that browser's CSV export. |
| Bring over sign-ins (cookies) from Chrome | The same protection. | The person signs in again. |
| Read Firefox passwords behind a primary password without it | They are encrypted with it. | VANTA asks for it, or takes a CSV export. |

## 5. Browsing

| Can't | Why | Instead |
|---|---|---|
| Promise Netflix and similar services | Microsoft doesn't say WebView2 has Widevine; its PlayReady depends on the service. **To test.** | Plays what the engine plays. The page's own error is shown as it is. |
| Play HEVC everywhere | It needs Windows' HEVC extension and a graphics card that decodes it. | The page's other formats. |
| Promise Google sign-in | Google refuses embedded engines by its own rule. Reports differ; it often works. | The engine's own, honest user agent. If Google refuses, "open in another browser". |
| Notifications from closed sites | The engine has no push messages. | Notifications while the site's tab is open. |
| Install websites as apps | No call for it. | A site in a window of its own. |
| Cast to a TV | No call for it. | Windows' own screen casting (Windows + K). |
| Google Pay, Microsoft Wallet, saved cards | Off in WebView2, can't be turned on. | None. |
| List or edit the engine's saved addresses | It has only on, off and clear. | On, off and clear. |
| Search inside PDFs from VANTA's find bar | The find call works on web pages and text only. | The PDF viewer's own search. |
| Draw on, highlight or sign PDFs | Off in WebView2. | None. |
| Choose languages for spelling | No call for it; it follows the engine's language. | The engine's language can be chosen; it applies after a restart. |
| Translate like Edge | Edge's translator is off in WebView2. | The person's AI provider, or Google's translation page, which then sees the address. Neither runs without a click. |
| Restore everything in a tab after a restart | The engine can't save or load a tab's back and forward list, typed text or session storage. | Address, scroll position, zoom and name come back. |

## 6. Tabs

| Can't | Why | Instead |
|---|---|---|
| Graphics use for each tab | All tabs share one graphics process. | One figure for the whole browser. |
| Exact figures for each tab always | Two tabs of the same site can share a process. | The process's figure, shown as shared by those tabs. |
| Live moving previews of sleeping tabs | A sleeping page doesn't draw. | The last picture, with its time. |
| Force a tab to freeze | The engine decides and may refuse. | VANTA shows "asleep" only when the engine said so. |
| Unload a tab and lose nothing | The same as restoring after a restart. | Only tabs already asleep are unloaded, never ones with typed text, calls, sound or downloads. |

## 8. Intelligence

| Can't | Why | Instead |
|---|---|---|
| Work with no provider at all | The thinking happens in a model. | A provider with the person's key, a model on their own computer, or the free models below. |
| Use OpenCode's free models directly | They are for OpenCode's own program only; some may learn from what they get, and they can end any day. | VANTA runs OpenCode's program in the background, prefers the models that keep nothing, and says which one answers. |
| Voice input without the internet, or always | Windows' speech recognition is only for packaged apps. The engine's own goes to a Microsoft service that currently fails for some people. | The engine's, with a plain error, or the person's AI provider if it takes sound. VANTA says where the sound goes. |
| Use Windows' newest voices | Also for packaged apps only. | The voices the engine offers, or Windows' older ones. |
| Read scanned PDFs without a model that sees | Windows' text recognition is for packaged apps only. | Sends the page as a picture to a model that reads pictures, after asking. |
| Guarantee that no page can mislead the AI | No known method does. | Page text is marked as untrusted, secrets are never given, and every step that matters asks first. |

## 9. Pulse

Targets and limits are different things, and Pulse labels them so.

| Can't | Why | Instead |
|---|---|---|
| A hard memory limit | Windows' limit would crash pages instead of shrinking them. | A **target**: VANTA puts tabs to sleep, then unloads them, until it is met or nothing is left that may sleep. |
| A hard processor limit for a tab | The engine's sandbox already holds each page's process in a job that Windows won't let another job limit. The developer tools' slowdown keeps a core busy to do it. **To test.** | Lower priority and power-saving mode for background pages, and sleep. |
| A hard network limit for the whole browser | Windows' limit for programs covers sending only. | A limit for each tab's pages, through the tools protocol. Downloads and workers may escape it. **To test.** |
| Network use as Windows counts it | Needs administrator rights. | What each page received, as the engine reports it. |
| Recognise every game | Windows reports full-screen programs, not games. Windowed games look like any other program. | With consent: full-screen programs, and a list the person can add to. |
| Show a game's frame rate | It needs administrator rights or code inside the game, which cheat protection may punish. | None. |

## 10. Gaming

| Can't | Why | Instead |
|---|---|---|
| A complete release calendar | The good databases need an account's key, which can't be hidden in a program everyone can read. | Dates from Wikidata, open to all and with gaps, or the person's own IGDB key. |
| Built-in news from chosen magazines | No permission to republish them was found. | A feed reader: the person adds feeds; VANTA shows title, source and link. |
| Show who is live, friends or messages from Twitch, Discord or Steam | Each needs a registered app and the person's sign-in. | Shortcuts to the sites and installed programs. |

## 11. Ghost

| Can't | Why | Instead |
|---|---|---|
| Make anyone anonymous | The sites, the network and the employer or school still see the connection. | The Ghost page says so. |
| Run extensions in Ghost windows | The engine doesn't allow it, and has no call to permit it. | VANTA's own blocking works there. |
| Secure DNS for one window, or for certain | The engine has no setting for it. Writing its preference file may work, for the whole browser. **To test.** | A link to Windows 11's own setting until the test passes. |
| Block every ad and tracker | Trackers behind a site's own address and ads inside the video stream look like the site itself. Sites change daily. | Lists refreshed often; the report counts only what was really blocked. |
| Block third-party cookies through a supported call | The engine has only its tracking prevention levels. An experimental tools command exists. **To test.** | Strict tracking prevention. |
| Check downloads without Microsoft | SmartScreen is Microsoft's service and gets the address and facts about the file. | On by default, explained, can be turned off. |
| Show which page uses the camera as the engine knows it | It tells programs who asked, not who is using it. | VANTA watches each page's own use; a page that works to hide it could. Windows' own indicator stays true. |

## 13. New tab page

| Can't | Why | Instead |
|---|---|---|
| Weather with no outside service | Forecasts come from somewhere. | Off until asked for. Open-Meteo, without a key, free only while VANTA has no ads or subscription; it sees the chosen place. |
| Read Windows' or Google's calendar | Windows' needs a packaged app, Google's a registered one. | A calendar file or its private link (.ics), read only. |

## 15. Multitasking

| Can't | Why | Instead |
|---|---|---|
| Take pictures of protected video | Copy protection is expected to leave it black. **To test.** | The rest of the page. |
| Full-page pictures of endless pages | The page has no end, and one picture has a largest size. | In pieces, up to a limit that VANTA names. |

## 16. Recall

| Can't | Why | Instead |
|---|---|---|
| Understand what pages looked like | That needs a model that reads pictures. | The main colours of each saved picture, so "purple background" works; "black keyboard" finds words only. |

## 17. Extensions

VANTA does not claim full Chrome Web Store compatibility.

| Can't | Why | Instead |
|---|---|---|
| Install through the store the way Chrome does | Microsoft doesn't support it. | VANTA downloads the package from Google's update address, checks its signature and shows its permissions first. Google could close that, or object to it. |
| Update extensions through the engine | It has no updates. | VANTA looks for new versions itself and asks again when permissions grow. |
| Real popups and side panels | The engine has no place to show them. | VANTA opens their pages in its own panel. Extensions that ask "which tab am I on" may get the panel itself. |
| Extensions that talk to a program on the computer | No sign that the engine allows it. **To test.** | None. |
| Old extensions (Manifest V2) | Being removed from Chromium and Edge. | Their newer versions. |
| Promise that blocking extensions block | No source says the engine applies their rules. **To test.** | VANTA's own blocking. |
| Take back one permission of an extension | The engine has on, off and remove. | On, off and remove. |

## 18. Sync

| Can't | Why | Instead |
|---|---|---|
| Sync through a VANTA account | There is no VANTA server. | The person's own folder (OneDrive, Dropbox, a NAS) or WebDAV, encrypted before it leaves. |
| Recover synced data without the passphrase or recovery key | That is what end-to-end encryption means. | A recovery key, shown once. Each computer keeps its own data. |
| Prove that deleted data is gone everywhere | The folder's provider may keep old versions, and a lost computer keeps its copy. | Deletes what it can and says this. |
| Sync to a phone | There is no VANTA for phones. | None. |

## 20. Settings and updates

| Can't | Why | Instead |
|---|---|---|
| Update or roll back the engine | Microsoft does, by itself. | VANTA shows its version and offers a restart when a new one is waiting. |

## 21 and 23. Measuring and testing

| Can't | Why | Instead |
|---|---|---|
| Battery, graphics, camera, microphone, touch or several screens in the automatic tests | The hosted test machine is a virtual computer without them. | Tested by a person on a real computer, and listed as untested until then. |
| Say that VANTA is faster than another browser | Only runs on the same computer could show it. | Measured results, or nothing. |

## 25. Delivery

| Can't | Why | Instead |
|---|---|---|
| Install without a warning | There is no signing certificate. Windows says "Windows protected your PC", and every new version starts from zero. Where Smart App Control is on, unsigned programs it doesn't know can't be run. A trusted certificate ends that block, but the warning fades only as people install. | The download page says what will appear. Updates are checked with VANTA's own signature. |

Ways to get one: Microsoft's Artifact Signing (about $10 a month; private persons only in the USA and Canada), a certificate
from another authority, or SignPath Foundation, free for open source, which then appears as the publisher.

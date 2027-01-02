# Browser Tools

Every everyday tool, where it is reached, and how far it is. They are commands from the one list in `vanta-core/src/keys.rs`, so each
is found by the same name in the three dots (Alt+E), in Ctrl+K and in the settings for shortcuts, and can be pinned to the toolbar and
the sidebar. What the engine has to do goes through the messages in `vanta-core/src/api/tools.rs`, `find.rs` and `downloads.rs`.

**A tool the running program can't do isn't drawn.** The program names what it can (`tools` `can`), and a command exists only then.

## What the states mean

- **Windows**: done by the built program on Windows in `vanta/tests`, in the run of commit d00e88c (2 January 2027).
- **Messages on Windows**: the program's side passed there. The interface for it was only tried with the stand-in.
- **Stand-in**: the interface works against the stand-in program (`ui/src/mock`), which makes up its answers. Not yet seen on Windows.
- **Partly**, **missing**, **engine**: what isn't there, and why.

Interface tests are `ui/tests/e2e/tools-library.mjs` (L) and `tools-page.mjs` (P); the name after a letter is the block in it. Tests
that start with `test_` are in `vanta/tests` and run on Windows.

## The tools

| Tool | Command, shortcut | Engine or system call | State | Tests |
|---|---|---|---|---|
| The three dots: find a tool, open it, pin it | `tools.open`, Alt+E | none | Stand-in | L the menu |
| History | `history.open`, Ctrl+H | none, VANTA's own store | Messages on Windows | L history; `test_history` |
| Bookmarks, folders, bookmarks bar | `bookmarks.open`, Ctrl+Shift+O; `page.star`, Ctrl+D; `bookmarks.bar`, Ctrl+Shift+B | none, VANTA's own store | Messages on Windows. Partly: lines are moved with their menu or Alt+Up and Alt+Down, not by dragging | L bookmarks, the bookmarks bar; `test_bookmarks` |
| Bookmarks in and out as a file | `bookmarks.import`, `bookmarks.export` | `DownloadStarting` of the interface, for the file | Messages on Windows | L bookmarks; `tests/tools-netscape.test.ts`; `test_bookmarks_to_a_file_and_back` |
| Downloads: progress, pause, go on, again, show in folder | `downloads.open`, Ctrl+J | `DownloadStarting`, `DownloadOperation` | Messages on Windows | L downloads; `test_downloads`, `test_downloads_end_with_vanta`, `test_a_ghost_windows_downloads` |
| Find on the page | `page.find`, Ctrl+F; F3 | `ICoreWebView2Find` | **Windows**. Engine: nothing is found in PDF files | L find; `test_finding_words`, `test_ctrl_f_opens_the_find_bar` |
| Zoom, normal size | `page.zoomIn`, `page.zoomOut`, `page.zoomReset`; Ctrl and +, -, 0 | `SetZoomFactor` | **Windows** | `test_a_page_may_use_a_shortcut_first` |
| Full screen | `window.fullscreen`, F11 | Win32 | **Windows** | `test_a_page_in_full_screen` |
| Print; save page | `page.print`, Ctrl+P; `page.save`, Ctrl+S | `ShowPrintUI`, `ShowSaveAsUI` | Written, no test: the engine's own windows open | none |
| Save as PDF | `page.pdf` | `PrintToPdf` | Messages on Windows | P pictures and PDF; `test_pictures_of_a_page` |
| Screenshot: what is in view, the whole page, a part | `page.picture`, Ctrl+Shift+X | `CapturePreview`, `Page.captureScreenshot` | Messages on Windows. Engine: a whole page is cut at 16384 pixels, protected films are black | P pictures and PDF; `test_pictures_of_a_page` |
| Copy link; QR code | `page.copyLink`, `page.qr` | none | Stand-in. Codes of every size were read back by a real decoder (zxing). Addresses over 997 bytes get no code, and it says so | P giving a page; `tests/tools-qr.test.ts` |
| Share | `page.share` | `navigator.share` | Stand-in. Not known whether Windows' window opens from VANTA's interface | P giving a page |
| Translate | `page.translate` | none | Partly: opens Google's translation in a new tab, after a question that says the address goes to Google. Engine: Edge's own translation isn't offered to other programs | P giving a page |
| Reader | `page.reader`, F9 | `Runtime.evaluate` apart from the page's scripts | Messages on Windows. Partly: words only, pictures and links stay in the page | P reader, Arabic, real pages; `test_an_article_to_read` |
| Read aloud | `page.readAloud`, Ctrl+Shift+U | `speechSynthesis` | Stand-in, with a made-up voice. Only voices on this computer are offered, so the words go nowhere; without one for the language of the page it says so | P reader, Arabic |
| What is playing; picture in picture | `page.media`, `page.pictureInPicture` | `Runtime.evaluate` | Stand-in. Not seen on Windows yet: the test failed in one run because films under 3 seconds were ignored, mended since, and in the next no page loaded in its part. Partly: players in a frame of another site aren't found | P what is playing, real pages; `test_film_and_music` |
| Calculator and units | `tools.calculator` | none | Stand-in; the sums themselves are tested in `vanta-core/src/calc` | P the calculator |
| What this site may do | `page.permissions`, and under the lock | `SetPermissionState`, `GetNonDefaultPermissionSettings` | Partly on Windows: a blocked camera is refused, but a place that was allowed still wasn't after 15 seconds | P permissions; `test_what_a_site_may_do` |
| Clear browsing data | `history.clear`, Ctrl+Shift+Delete | `ClearBrowsingDataInTimeRange` | Messages on Windows. Engine: permissions have no dates, so all of them go, and the dialog says so | L clearing, P clearing; `test_clearing` |
| Task manager | `tools.tasks`, Shift+Esc | `GetProcessExtendedInfos`, `GetProcessTimes` | Messages on Windows. Tabs that share a process share its figures, and none is guessed | P the task manager; `test_what_vanta_is_made_of` |
| Developer tools; source | `page.devtools`, F12; `page.source`, Ctrl+U | `OpenDevToolsWindow` | Written, no test | none |
| Profiles | `spaces.new`: a Space that is "Signed in separately" | a profile of the engine | Partly: cookies and sign-ins are apart. There are no profiles with a history and settings of their own. Written, no test | none |
| Ghost windows | `window.ghost`, Ctrl+Shift+N | InPrivate | **Windows**, in the run of 206f486; in the next no page loaded in that part | `test_ghost`, L less movement and Ghost |
| Passwords and forms | `passwords.open` | `IsPasswordAutosaveEnabled`, `IsGeneralAutofillEnabled` | Stand-in. Engine: it saves, fills and forgets, but gives no list, so VANTA has two switches and the clearing dialog. Passwords are off until switched on | P passwords; `test_what_is_typed_into_forms`, whose page didn't load in that run |
| Extensions | `extensions.open` | `AddBrowserExtension`, `Enable`, `Remove` | Stand-in. The Windows test stops at the window for the folder, so nothing is known there. Partly: only from a folder. Engine: no store, no updates, no single permissions, none in Ghost windows | P extensions; `test_an_extension` |
| Accessibility; settings | `accessibility.open`; `settings.open`, Ctrl+, | none | Stand-in; `test_settings` | P accessibility; `pages.mjs` |
| Menu of a page, a link, selected words, a picture | right click | `ContextMenuRequested` | **Windows** for links and selected words. Fields and pages with the stand-in, pictures without a test | P the menu of a page; `test_the_menu_of_a_page`, `test_what_the_engine_offers_in_a_menu` |
| Menu of a tab | right click | none | Stand-in | `menus.mjs` |
| The whole address on Ctrl+L; the real site always shown | `address.focus` | none | Stand-in | P the shortcuts; `address.mjs` |

The standard shortcuts are checked as one list in P, "the shortcuts everybody knows".

## What isn't there

- A list of saved passwords, and bringing passwords in or out. The engine has no call for a list.
- An own translation inside the page. It needs a service, and a person's decision which one may read the page.
- Players inside frames of other sites under "What is playing". Each frame has to be asked for itself.

## Who may say what

What websites hand over (titles, names of files, articles, imported bookmarks) is drawn as text, never as HTML, and cut to a length
that makes sense. An import takes only `http` and `https` addresses. Clearing, deleting and importing ask first and name what goes.
Nothing of a Ghost window is kept.

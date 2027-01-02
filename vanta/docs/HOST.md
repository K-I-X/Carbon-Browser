# The Windows program, for whoever adds a feature to it

`crates/vanta` is everything that touches Windows or the engine. Read [ARCHITECTURE.md](ARCHITECTURE.md) first; its rules bind.
Logic that needs neither goes into `vanta-core`, where a test takes a second.

| File | What is in it |
| --- | --- |
| `app/` | The one `App`, reached with `app()`: windows, pages, the tab book, settings, the store |
| `areas/` | What the interface may ask for, one file per area |
| `window.rs` `place.rs` `scene.rs` | A window: frame, size, material, and where each view is drawn |
| `input.rs` `keys.rs` `drop.rs` | Who gets the mouse, the keyboard, a shortcut, a dragged file |
| `view.rs` `pages.rs` `interface.rs` | A WebView2; a website in one; the interface in one |
| `exec.rs` `com.rs` | Futures on the window thread; the macros `wait!` and `on!` for the engine's calls and events |

## Add an area

1. `vanta-core/src/api/notes.rs`: `NotesCmd`, made like `HistoryCmd`, and a `mod` line beside the others. `cargo test -p vanta-core` writes
   the TypeScript types to `ui/src/api/gen`; commit them.
2. `vanta/src/areas/notes.rs`: `pub async fn run(window: &Rc<Window>, cmd: NotesCmd) -> Result<Value>`. `history.rs` is a short example.
3. Two lines in `areas/mod.rs`. An error becomes the interface's answer word for word, so write a sentence for a person.

A setting or command that now does something leaves `settings/arriving.rs`; a test says so when it is forgotten.

## Wait for things

    let title = text(|t| unsafe { core.DocumentTitle(t) });                                      // a text from the engine
    let asleep = wait!(TrySuspendCompletedHandler, |done| core.TrySuspend(&done))?;                   // a call that answers later
    on!(events, core, add_HistoryChanged, remove_HistoryChanged, HistoryChangedEventHandler, |args| { … });   // an event
    let found = app().stored(move |db| history::matching(db, &words, now, 50)).await?;                // the database, on its thread
    let sum = exec::thread(move || slow(&bytes)).await;                                               // any other slow work
    window.spawn("looking something up", async move { … });                                           // a task that ends with its window
    exec::within(Duration::from_secs(1), work).await                                                  // `None` when it took too long

- **Never hold a `borrow()` across an `await` or a call into the engine or Windows.** Both can run other handlers of ours before they
  return. Clone what you need, let go, then call.
- The closure in `on!` can be entered again while it runs, so what it captures changes only through a `Cell`. It holds the page weakly.
- Start anything that makes or closes a view from a task, not inside an event. A view made in an event hangs.
- A page that hangs or has crashed never answers. Put a limit on the wait.
- Memory that Windows hands over in `LPARAM` is used through raw pointers. A `&mut` to it was optimised away once.

## Tell the interface

`app().tell_all("notes.changed", &data)` for every window, `window.send("notes.changed", &data)` for one. Not inside a borrow.

## Look into a page

`page.js` runs first in every document and frame, and posts small messages that `Page::hear` reads as `Heard`. **The website can send
the same messages**, so believe them only about the page itself, and take the address from the engine, never from the message. A new
kind of message is a line in `Heard` and a case in its test. To ask once: `page.view.eval("…").await`.

## VANTA Search

`vanta://search/` is a real page, answered in `pages.rs` from the program's own files. `Page::may_search` decides who gets there: VANTA,
the page itself, and the back button. Its requests go to `areas/search.rs` and nowhere else. Every other `vanta://` address is drawn by the
interface and has no web view (`address::is_drawn`).

- `search.rs` runs it. `Desk` is what searching needs to know about the person: one for ordinary windows, and one for Ghost windows
  that lives in memory until the last of them closes. The engine opens the index with the first search, never at the start, and works
  on threads of its own.
- `Live` is the search a page shows. `first_frame` puts the results into the page when they come within 300 ms, the rest arrives as
  `search.results`, and the search ends with its page. Going back asks nobody: the page has its results in its history entry.
- The index is looked for at `Search\vanta-index.db` in VANTA's folder, with the map beside it (`INDEX`). **Nothing brings it there yet.**
  Without it the sources that are switched on are asked, and the page says so.
- What was decided about sites, lenses and shortcuts is in the table `search`, everything else is a setting `search.…`. A key for a service
  is sealed by Windows (`sealed.rs`); a setting only says whose key there is.
- `!` shortcuts are turned into their address where a tab gets one (`App::tabs`), in the suggestions, and when the results page sends its
  own field. Text that begins with `?` is never one.
- Tests: `v.ask("search", index=…, documents=[…], site="127.0.0.1:…")` makes a small index and puts a local site in place of every source.

## Test it on Windows

    python tests/run.py VANTA.exe [part of a test's name]      # Windows, Python with pillow and uiautomation

The program has to be built with `--features qa`, which opens a local pipe for tests; releases never have it. A test is a function
`test_…(v)` in any `tests/test_*.py`, and gets a fresh VANTA with an empty folder:

    def test_a_note_is_kept(v):
        go(v, "/two")                                          # a page of tests/site_pages.py
        v.call("notes", cmd="save", text="otters")             # what the interface would send
        v.click_ui('[aria-label="Notes"]')                     # the real mouse on the interface; click_page for a page
        press("ctrl+t")                                        # the real keyboard
        until("the note shows", lambda: "otters" in v.ui("document.body.textContent"))
        v.shot("note")                                         # a picture of the screen, in the run's log

Wait with `until`, never with a fixed `sleep` where something can be asked. Without Windows, push: `.github/workflows/vanta.yml`
builds, runs all of this, measures, and prints small pictures at the end of its log. From Linux,
`cargo clippy -p vanta --features qa --target x86_64-pc-windows-gnu` finds what doesn't compile.

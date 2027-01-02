# The interface, for whoever adds to it

Read [LOOK.md](LOOK.md) first: it decides. Run `npm run dev` in `ui/` and open http://localhost:5300, and
http://localhost:5300/gallery.html for every control in every state and theme.

## Colours, sizes, type: `ui/src/look/`

- Use the variables, never a colour, size, shadow or duration of your own. The ones you need most: grounds `--bg` `--bg2`
  `--up` (raised) `--well` (recessed) `--page` (VANTA's own pages); text `--ink` `--ink2` `--soft` (icons, tabs); lines
  `--line` `--hair` `--edge` (an edge that means something); under the mouse `--hover` `--press` (they work on any
  ground); on is `--face` with `--on-plate` and `--on-plate2`; `--warn` `--bad` `--good`; folders `--f1` to `--f7`.
- Type: `font: var(--base)`, `--fine`, `--second`, `--read`, `--section`, `--title`, `--readout`, `--readout-big`. Classes `second`,
  `dim`, `cut` (one line with an ellipsis), `link`, `scroll` (thin bars), `hidden` (for screen readers only).
- Anything a hand moves, and the lamp and the plate, come from `ui/src/motion/`. For simple fades and slides: `var(--t-key)`, `--t-menu`, `--t-page`, `--t-needle` and `--ease`. Multiply distances by `var(--move)`, which is 0
  when movement is off. In scripts: `element.animate(…, ms(180))` from `look/look`, and `calm` to know.
- **The window's own ground is `--window`**, which lets Windows' material through. Paint it on the bars, never on `body`:
  web pages lie under the interface and would be covered.
- Heights of rows: `--row` in CSS (32; 28 compact, 36 roomy), `row.value` in a script, and `--row-icon` for the icons of tabs (20; 16
  compact). A person can change them, so don't write numbers.
- Give any text from outside `dir="auto"`, and numbers in `style` a unit (Preact 11 adds none).
- Styles of `look` and `controls` are in layers, so plain rules in your own file always win. Our classes start with `v-`.
- A theme is plain data (`look/theme.ts`). `readTheme(json)` checks one from a file or says what is wrong with it,
  `trying.value = theme` shows it before it is chosen, `dress(element, colours(theme), isDark(theme))` shows it in a small
  picture, `legible(colour, grounds, 3)` makes a site's or a person's colour visible on what it lies on.

## Icons: `ui/src/icons/`

`<Icon name="star" />`. Names are typed. To add one, add its path to `icons.ts`: 16 grid, one stroke of 1.3, centred on half
pixels, square ends. Look at it in the gallery at 100% before you keep it.

## Controls: `import { … } from "../controls"`

| | |
|---|---|
| `Key` | a button. `look="main"` once per view, `"quiet"` for the way out, `danger` |
| `IconKey` | needs a `label`, which is its name and its tooltip; `keys="Ctrl+D"`; `pressed` when it is a switch |
| `MenuKey` | an icon key with a menu: `items={() => […]}` |
| `Switch` `Tick` `Choice` `Select` | `on`/`value` and `onChange`. Name them with `label` or `aria-labelledby` |
| `Field` `Search` | `onInput` while typing, `onDone` on Enter or leaving, `wrong` with a sentence |
| `Slider` | `onInput` while it moves, `onDone` to save. Its marks are worked out from `min`, `max`, `step` |
| `Progress` | 0 to 1, or `null` when you don't know. `marks` are real stages |
| `ShortcutField` | records a shortcut in the program's own writing |
| `List` | thousands of lines; `heading` for days; Enter, menu key, typing and arrows work |
| `Empty` `SiteIcon` | nothing here yet; a site's icon with a fallback |

Opening things:

    openMenu(element, items, "Tab")             // or contextMenu(e, items, "Tab") for onContextMenu
    openPopover(element, "About this site", () => <SiteInfo />)
    openDialog("Rename this tab", (close) => …)
    await ask({ title: "Close 12 tabs?", yes: "Close 12 tabs", danger: true })   // prefer doing it, with Undo
    toast({ text: "Closed 3 tabs", action: { label: "Undo", run } })
    tell(call("tabs", …))                       // shows the program's own sentence when it fails

- A menu line is `{ label, icon, keys, run }`, plus `on` (ticked), `off`, `danger`, `note`, `items` (a submenu) or `row` (own
  controls in it). `"-"` separates, and `false` is skipped, so `condition && { … }` works.
- All of these, and every tooltip, go through `openLayer` in `controls/layer.tsx`. It tells the layout report, gives the
  keyboard back where it was, and closes on Escape, a click outside and leaving the window. Don't build your own; a card
  that appears on hover is `openLayer({ kind: "card", at, body })`, which leaves the mouse and keyboard alone.
- Keys, menus, cards, dialogs and toasts already catch the lamp, and menus and choices already have the gliding plate. On your own
  surfaces with words on them use `data-lamp="rim"`.
- A tooltip is `data-tip="…"` on any element, with `data-keys` for the shortcut.
- After a menu from the toolbar closes, the keyboard is on its button. Pass `closed` to give it back to the page.

## Movement and the lamp: `import { … } from "../motion"`

Try every piece at http://localhost:5300/src/motion/play.html (`?many` has 200 rows). All of it follows the life setting, Windows' reduced motion and
the window's focus by itself: with movement off, every call puts things in place at once. Never check for it yourself.

    body(el).to({ x: 40, scale: 1.02, opacity: 1 }, PANEL)        // PLATE PANEL CARD NEEDLE; call it again in the middle of a movement
    body(el).jump({ x: 0 });  await body(el).rest();  new Spring([0], NEEDLE, ([v]) => draw(v)).to([1])
    const ref = useMoves({ items: ".row" })                       // rows glide when the list changes
    const [ref, plate] = usePlate({ items: ".row" })              // the soft plate under the pointer; kind: "silver" for menus
    const [ref, tabs] = useSort({ items, axis, id, name, group, drop: (id, before, from) => call(…) })
    useAttached((el) => target(el, { takes, open, drop, name }))  // a folder, a half of the page: anything a row can be dropped on
    run(step, "measure" | "move" | "draw")                        // the one frame loop; return true to go on, and it stops by itself

- It writes `translate`, `scale` and `rotate`, so keep those free on the element; `transform` stays yours.
- `data-lamp` on a positioned element lets its rim and face catch the light (`"rim"`: only the rim). It uses `::before`. Canvases: `onLamp(draw)`.
- The plate replaces your hover background. What it covers has `[data-under]`; change the ink there, not on `:hover`.
- Dragging works with mouse, pen and touch (hold first), and with Ctrl+Shift+arrows. Escape puts back. `data-still` on a control in a row keeps it from
  starting a drag. `data-drop="all"` marks an area where there are only targets. `:root[data-carrying]` while something is carried.
- `tilt(el)` and `ripple(el, event)` are for a few large cards, not for keys.

## Wallpapers and glass: `import { … } from "../wallpaper"`

Try them at http://localhost:5300/src/wallpaper/play.html?panel (`w=silver`, `t=glacier`, `life=calm`, `src=` an address for `w=picture` and `w=video`).

- `<Wallpaper id options source />` first in a positioned page, once per window. Give it another `id` and it fades over, so showing one while it is pointed at
  is only changing a signal. `WALLPAPERS` is the list with names and options; `<Live id />` is the small living picture for a picker.
- Words that lie directly on it: `<div data-ground ref={useAttached(onWallpaper)}>`, for each label or small group. Scenes hold their light back behind them; over a
  picture or film they get the least shade that keeps them readable. Both go by the ink's own `color`, so give icons a `color` too. It uses `::after`.
  It sees when they change size. When they only change place, call `wordsMoved()` once they are there.
- Glass: `ref={useAttached(glass)}` and `onWallpaper` on one positioned element with a radius. It is selected while the keyboard is in it. Over a live web page write
  `data-glass="solid"`. It uses `::before` and `::after`, and it is the only thing in VANTA that glows.
- `dialPlace` and `dialTurn` tell the metal where the day's dial lies and how far it is turned. `DayDial` writes them.
- A scene of your own is one file in `wallpaper/scenes/`: a GLSL function `vec3 scene(vec2 p)`, at most two options, and a `still` in plain CSS for computers without
  WebGL; then a line in `registry.ts`. Everything it may use is at the top of `scene.ts`. It is drawn only when the lamp, a press, the dial or the theme changes.

## The logo, the dials and the first launch: `ui/src/dial/`, `ui/src/intro/`, `brand/`

Look at them at http://localhost:5300/tests/dial/bench.html (`?dials`, `?empty`, `?theme=glacier`), `/tests/dial/circle.html` (`?size=panel`) and
`/tests/dial/intro.html` (`?hold=2.5` stops the film there, `?starting` is the starting mark).

- The logo is numbers in `dial/mark.ts`; the interface, the film and `node brand/make.mjs` (every icon and picture) draw from them.
  `<Mark size={17} />` picks the right cut for its size; `flat` is one colour, `onLight` the dark one for light ground.
- `<DayDial slices planned since onTurn onSlice onPlanned />` fills its parent and lies on a `<Wallpaper>`, which comes before it in the same box. It runs in real
  time, the hand, wheel and arrow keys turn it through the day, and let go it swings back to now; `stay` keeps it where it is. `top`, `radius`, `band`, `depth`
  and `pointer` may change at any time: it glides there. Slices are five minutes long, in order, and may hold any more fields: the callbacks give your own
  object back. Fetch a day in `onTurn`. Without data it is a clock.
- `<DialTime class="…" />` is the time in large figures with the day under it, as the dial shows it. `dialTime` is the time under the pointer while the dial is
  not at now, otherwise `null`; `dialAway` says that a person turned it there.
- Saved moments: `moments={[{ at, tabs, splits }]}` puts a mark on the scale for each (`Moment` in `dial/Moments.tsx`), and its card lists the tabs. `onRestore` and
  `onForget` draw their keys; without them there are none. Pass moments only when the person has switched them on. None are made up here.
- One dial in a window: two share `dialPlace`, and the metal follows the last one that moved.
- `<AssistantDial seconds busy />`, `<FocusDial total left>`, `<LoadingScale stage />`, `<MemoryScale used target />`, `<Swatch of={theme} />`. Give them
  measured values only. They draw when a value changes and never in between, so there is nothing to stop.
- A dial of your own: `useCanvas(draw, deps)` is sharp on every screen and follows theme, type and high contrast; `usePixels` is for
  metal, which comes after the first frame. Read colours with `token("--mark")`.
- **The assistant's circle** is one element in four sizes: `circleSize.value = "bar" | "ring" | "panel" | "window"` (and `"parked"`, held at an edge). Set it at any
  moment, also halfway. Put `<CircleKey seconds busy />` in the bar and `<Circle seconds busy status>…the conversation…</Circle>` once, last in the window. `seconds`
  grows by one `{ doing, amount }` for each second that was measured; `status` says the same in words. What has `autofocus` inside gets the keyboard.
  An action on its ring: `const remove = addCircleAction({ id, title, icon, order, off, run })`; nine have room. **Nobody draws it yet: put it in the bar with the
  assistant that can answer, not before.**
- Load the film only on a first start (`await import("./intro/Intro")`). `<Intro onDone><Welcome /></Intro>`: what is inside is drawn under the end of the film. With a
  `<DayDial>` on the screen behind it, the film's V and scale become the clock's pointer and scale; without one it fades. `autofocus` gets the keyboard. Times for
  the picture, the lettering and the sound are all in `CUE` (`film.ts`).

## The window and its tabs: `ui/src/window/`, `ui/src/tabs/`

Everything a feature can add, and where. Nothing of it needs a change in the window's own files.

| | |
|---|---|
| A command | `addCommands([{ id, title, group, icon, words, run }])` from `command`. Shortcuts, menus, Ctrl+K and the toolbar all find it there. `on` makes it a switch, `off` says it can't be done now |
| A toolbar button | any command with an `icon`: people find it under "Buttons" when they right-click the bar or the foot of the sidebar. `pinTo("bar" \| "side", id, true)` puts it there; `button: Component` draws it when an icon isn't enough |
| A line in the V's menu | `addToMenu("new" \| "library" \| "page" \| "vanta", id)` from `window/commands` |
| A panel beside the page | `addPanel({ id, title, icon, body, width })`, then `showPanel(id)`; the same call again closes it. In a small window it lies over the page |
| A page of VANTA's own | `addPage({ name, title, body })` from `pages`: `vanta://name` opens in a tab |
| A Browser Tool | a command, and its id in `TOOLS` of `tools/Menu.tsx`. `openSmall(title, body)` opens something small under the three dots. What only some programs can do: `when(() => can("…"), …)` in `tools/index.ts`, so that it isn't drawn elsewhere. [TOOLS.md](TOOLS.md) says how far each is |
| Something below what the lock says | `addSitePart(Component)` from `address` |
| A page of settings | `addSection({ id, title, icon, body })` from `settings` |
| Something that is remembered | `keep("area.name", otherwise, fits)` from `state/keep`: the program's setting when it has one by that name, else beside the interface |

- **What lies over a page has to say so**, or the mouse goes to the page: `ref={over}` on the element, `const release = modal()` while the whole window is
  yours. Layers, menus, dialogs and toasts do it already. One element has one role: `over`, `drag` and `noDrag` can't be on the same one. After moving something
  without a spring, call `remeasure()`; while it moves, `follow(stillMoving)` with the same function each time.
- **A small live picture of a page** is an element with `ref={preview(tab.id)}` and nothing painted behind it. The program shows the page there. `<Picture tab live />`
  does it, and shows the last picture or the icon for a page that sleeps.
- A tab is acted on through `tabs/act.ts`, never by changing the state: the program answers with the new state and that is drawn. `act.meant(id)` is the tab, or all
  the picked ones when it is one of them. The order in the list and in the keyboard comes from `tabs/rows.ts`.
- Where the page area is comes from `insets` in `window/frame.ts`. Below 700 pixels the wide sidebar is the narrow one (`sideNow`), whatever was chosen (`side`).
- After a click with the mouse the keyboard goes back to the page (`window/keyboard.ts`), unless a field, a menu or picked tabs have it.
- **Try it** with the stand-in at http://localhost:5300: `?crowd=200`, `?few`, `?ghost`, `?first`, `?set=tabs.layout:vertical,appearance.theme:glacier`, `?keep={"tabs.side":"narrow"}`.
  In the console `stand.window({ maximized: true })` and `stand.tell("tabs.tab", tab)` say what only Windows or a page would.
- **Test it**: `node tests/e2e/window.mjs`, and `tabs`, `menus`, `keys`, `looks`, `layout`. `tests/e2e/kit.mjs` has what they share. `SHOTS=<folder>` keeps pictures,
  `URL_UI=` another server. `crowd.mjs` measures 200 tabs; run it alone.

## The address bar, Ctrl+K, VANTA's own pages: `ui/src/address/`, `command/`, `pages/`, `settings/`

One way to search and to go somewhere, for every field and for selected text: `import { Finder, go, from, pick } from "../address"`.

- `go("anything typed", "here" | "tab" | "background" | "window")`. The program decides whether it is an address or words; `go(`? ${text}`)` always searches, which is what selected
  text wants. Never put a search address together yourself: the person chooses the engine.
- A field of your own is a `Finder` with `<Line>` and `<Suggestions>`, as in `pages/newtab/NewTab.tsx`. Typing, completing, input methods, paste, Enter with Alt, Ctrl and Shift, and the two
  steps of Escape come with it. `from(suggestion)` says in words where a suggestion comes from.

| To add | |
|---|---|
| A command that needs to know something | `ask: () => ({ title, hint, items(text) })` instead of `run`: Ctrl+K asks. What only the program can do: `call("keys", { cmd: "run", command: id })` |
| A source for Ctrl+K | `addSource({ id, name, sign, entries, first })`: `name` stands in the left column, `sign` typed first searches only there. Entries are found by title, `note` and hidden `words`; `more` are other things to do with one |
| Something at the end of the address bar | `addPageAction({ id, draw })`: an `IconKey` while it applies to the tab, otherwise `null` |
| A widget of the new tab page | `addWidget({ id, name, about, icon, sizes, body })` from `pages/newtab/widgets`. Only what can be filled with something true |
| A step of the first start | `addStep({ id, order, title, about, body })` from `pages/first`. Its body saves at once. `known: true` leaves it out for people who come from Carbon and have chosen it there |

- **Settings draw themselves** from the program's list (`settings` `list`): a new one in Rust needs no interface. `OWN` in `settings/Row.tsx` is for the few with a control of their own, `HIDDEN` for those
  that are set somewhere else. `vanta://settings/tabs/sleepAfter` leads to one of them.
- Change one with `set`, `put` or `keep` from `settings`, never with a message of your own: then Undo and Ctrl+Z know it. `attempt(values)` shows them on the whole window without saving, `attempt(null)` puts
  back. `<Pick looks />` does that for a list to choose from.
- The stand-in's lists of settings, commands and engines are the program's own: after a change in Rust, run `cargo run -p vanta-core --example stand_in`.
- Tests: `npm test`, and with the dev server running `node tests/e2e/address.mjs`, `command.mjs` and `pages.mjs`. They fail on any error in the console.

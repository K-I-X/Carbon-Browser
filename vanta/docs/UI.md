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

## The logo, the dials and the first launch: `ui/src/dial/`, `ui/src/intro/`, `brand/`

Look at them at http://localhost:5300/tests/dial/bench.html (`?dials`, `?empty`, `?theme=glacier`) and `/tests/dial/intro.html` (`?hold=2.5` stops
the film there, `?starting` is the starting mark).

- The logo is numbers in `dial/mark.ts`; the interface, the film and `node brand/make.mjs` (every icon and picture) draw from them.
  `<Mark size={17} />` picks the right cut for its size; `flat` is one colour, `onLight` the dark one for light ground.
- `<DayDial slices planned since onTurn onSlice onPlanned />` fills its parent. Slices are five minutes long, in order, and may hold any
  more fields: the callbacks give your own object back. Fetch a day in `onTurn`. Without data it is a clock. Put what you lay on the metal in `--ink`.
- `<AssistantDial seconds busy />`, `<FocusDial total left>`, `<LoadingScale stage />`, `<MemoryScale used target />`, `<Swatch of={theme} />`. Give them
  measured values only. They draw when a value changes and never in between, so there is nothing to stop.
- A dial of your own: `useCanvas(draw, deps)` is sharp on every screen and follows theme, type and high contrast; `usePixels` is for
  metal, which comes after the first frame. Read colours with `token("--mark")`.
- Load the film only on a first start (`await import("./intro/Intro")`). `<Intro onDone><Welcome /></Intro>`: what is inside is drawn under the end of the film. Mark an element there with `data-intro-mark` and put
  a `<Mark>` in it: the logo travels to it. `autofocus` gets the keyboard. Times for the picture, the lettering and the sound are all in `CUE` (`film.ts`).

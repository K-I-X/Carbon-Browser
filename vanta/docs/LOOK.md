# How VANTA looks and behaves

The direction is called Instrument. VANTA reads: wherever something is measured (the day, a page loading, memory, a timer, what
the assistant has read) there is one engraved scale and one polished pointer on it, and the pointer is the logo. Three
directions were drawn in full; this one won because you can read the state of the window from across the room, and because the
logo has a job, so people learn it by using it.

## Four rules

1. **A mark is a measurement.** A tick, rule or graduation appears only where it can be read against a number. No decorative lines.
2. **On is silver.** Switched on, chosen or current is a plate of silver with dark ink. Off is dark with light ink. No tints, no
   coloured bar beside a selected row, no glow. In a coloured theme the plate is that theme's accent.
3. **One slot, one reading.** A tab has one place at its right end and it shows the single thing worth knowing now: sound, how
   long it has slept, unread, a download's progress. Never two.

4. **Your cursor carries a lamp.** Metal, glass and edges near it catch its light, and things answer the hand that touches them:
   they lift, slide, turn and settle with weight. The owner asked for this in these words: very interactive.

Engraving, metal and the pointer belong to measurements and the logo. Everything else is plain, so they stay special.

## Values

Colours fixed by the owner: background `#09090B`, second `#111114`, raised `#19191D`, text `#F5F5F7`, second text `#97979F`,
accent liquid silver. All others are derived from a theme's few values. `ui/src/look/` is the only place a colour, size, shadow
or duration is written down; everything else uses its variables.

Type is National Park (OFL) everywhere, drawn from router-cut park signs, with tabular figures: fine 11.5/16, second 12.5/18,
base 13/18, reading 14.5/22, section 16/22, page title 21/26, readouts 30 and 60 at weight 300.

Space 2 4 6 8 12 16 24 32. Rows: menus 26, side tabs 32 with 20 px icons (compact: 28 with 16), keys 28, fields 32. The narrow
sidebar is 60 wide with 24 px icons in 44 px places. Top bar 40; tabs along the top 36 plus 40.
Radius by role: page 7, menus and palette 9, fields and tabs 5, small keys 4, switch slide 2.5, marks 0. Round is for things
that turn. Light comes from above: raised edges lit, recessed edges dark. One shadow per height: key, menu, palette.
Motion: 120 ms for keys, 180 for menus and panels, 240 for a page change, `cubic-bezier(.2,.8,.2,1)`; pointers settle in 320 ms
like a damped needle. With reduced motion things change at once.
Anything a hand moves or can interrupt (dragging, gliding plates, panels, the dial) uses springs instead: it starts from where
it is with the speed it has, and never makes anyone wait for it.

## Alive

- **The lamp.** One listener follows the pointer and lights what is near: a soft moving highlight on ground metal, a brighter
  stretch of rim on glass, keys and cards within about 120 px. It eases in and out. When the pointer rests, drawing stops: an
  idle window costs nothing, and a hidden, unfocused or power-saving one draws no light at all.
- **The sidebar.** In the narrow sidebar, one plate glides from icon to icon under the pointer. Pointing at it opens it: icons
  stay exactly where they are and the names slide out from behind them, over the page, without pushing it. Pinning it open
  pushes the page smoothly. Nothing ever moves from under the pointer.
- **The search bar** of the new tab page floats: smoked glass over the metal, with the lamp running along its rim. Selected, it
  lifts a little and a silver light runs round its rim from where it was touched and settles into a soft glow. This is the one
  glow in VANTA. Suggestions grow out of it, so it never turns into something else.
- **The clock.** The pointer and a bead of light move along the curve in real time, smoothly and never in steps: the bead goes
  once round its fine scale each minute. Opening the page, the dial runs to now. Drag the dial, or turn the wheel over it, to go
  through the day: the time, and the pages you had open then, follow; let go and it swings back.
- **The metal** answers the pointer with real reflections worked out for its grooves, and a press sends a ripple of light across it.
- **Intelligence** is a circle that grows: a small dial in the bar, then a floating ring with its actions round it, then a panel,
  then the whole window. It is the same circle all the way, it can be dragged anywhere and thrown to an edge, and its marks are
  always real: voice, reading, writing.
- **Live previews.** Pointing at a tab shows the page itself, drawn small and still running, not a picture of it. A sleeping tab
  shows its last picture and says so. All tabs grow out of, and back into, the page you were on.
- **Dragging a tab** lifts it as a card with its page on it. The others make room as it passes, folders open when it waits over
  them, and the page area shows the split it would make, with the real pages moving into place. Escape puts everything back.
- **Everything can be swapped.** Theme, wallpaper and layout are three separate choices and every combination works. Pointing at
  one shows it on the whole window, leaving puts it back, clicking keeps it. Text stays readable on any wallpaper because what
  lies behind it is measured.
- Settings has one choice for all of it: Full, Calm, Off. Windows' own setting for less motion means Off, and Eco means Calm.

## How it behaves

- **The day dial** (new tab): five degrees are an hour. Left of the pointer, minutes browsed in each five-minute slice, from
  this computer's history; pointing at a slice names the page and a click brings it back. Scrolling turns to earlier days. Right
  of it, what is planned. With history off it is only a clock.
- **The assistant's dial**: its last minute, one mark a second: microphone level while listening, paragraphs while reading,
  words while writing. With nothing to show it only answers the pointer's light.
- **Loading**: a scale along the lower edge of the address, with long marks at the moments the engine really reports.
- **Top tabs, titles or nothing**: the tabs used last keep their words, the rest step back to their icon rather than show three
  letters. Brackets over grouped tabs show how far a folder reaches.
- **Side tabs in a crowd**: past a screenful, the list gets a spine with one tick per tab that is also its scrollbar, and a filter.
- **All tabs**: searching never rearranges the tabs. Matches stay lit, the rest go dark, so places stay learned.
- **Playing now**: what plays sound has a small player at the foot of the side tabs, with its position as a scale.
- **Pulse**: an open square is a target VANTA aims for, a filled square a limit Windows enforces.
- **A control that can do nothing now** is disabled if it will come back in the same place, and absent otherwise.

## Words

Plain and short, sentence case, no exclamation marks, no hype. A button says what happens. An error says what went wrong and
what to do. The same thing has the same name everywhere. No text over 80 characters a line.

## Not allowed

Gradient text, glows (the selected search bar is the one exception), coloured shadows, blurred blobs, emoji as icons, sparkles for the assistant, everything in rounded cards,
capitals for labels, decorative charts, movement that shows nothing and answers nobody (the clock's bead and an animated wallpaper the person chose are not that), text smaller than 11.5, contrast under 4.5 to 1 for text and 3 to 1
for icons and edges that carry meaning.

## The logo

A broad blade and a needle: the two hands of a watch at ten past ten, ending in one point. Files in `brand/`: `mark.svg` from 64
pixels, `mark-small.svg` for 16 to 48, `mark-flat.svg` in one colour, each also for light backgrounds, and the lettering. The
lettering uses the same two parts. No trademark search has been made.

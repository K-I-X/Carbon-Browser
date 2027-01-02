# How VANTA looks and behaves

The direction is called Instrument. VANTA reads: wherever something is measured (the day, a page loading, memory, a timer, what
the assistant has read) there is one engraved scale and one polished pointer on it, and the pointer is the logo. Three
directions were drawn in full; this one won because you can read the state of the window from across the room, and because the
logo has a job, so people learn it by using it.

## Three rules

1. **A mark is a measurement.** A tick, rule or graduation appears only where it can be read against a number. No decorative lines.
2. **On is silver.** Switched on, chosen or current is a plate of silver with dark ink. Off is dark with light ink. No tints, no
   coloured bar beside a selected row, no glow. In a coloured theme the plate is that theme's accent.
3. **One slot, one reading.** A tab has one place at its right end and it shows the single thing worth knowing now: sound, how
   long it has slept, unread, a download's progress. Never two.

Engraving, metal and the pointer belong to measurements and the logo. Everything else is plain, so they stay special.

## Values

Colours fixed by the owner: background `#09090B`, second `#111114`, raised `#19191D`, text `#F5F5F7`, second text `#97979F`,
accent liquid silver. All others are derived from a theme's few values. `ui/src/look/` is the only place a colour, size, shadow
or duration is written down; everything else uses its variables.

Type is National Park (OFL) everywhere, drawn from router-cut park signs, with tabular figures: fine 11.5/16, second 12.5/18,
base 13/18, reading 14.5/22, section 16/22, page title 21/26, readouts 30 and 60 at weight 300.

Space 2 4 6 8 12 16 24 32. Rows: menus 26, tabs and keys 28, fields 32. Top bar 40; tabs along the top 36 plus 40.
Radius by role: page 7, menus and palette 9, fields and tabs 5, small keys 4, switch slide 2.5, marks 0. Round is for things
that turn. Light comes from above: raised edges lit, recessed edges dark. One shadow per height: key, menu, palette.
Motion: 120 ms for keys, 180 for menus and panels, 240 for a page change, `cubic-bezier(.2,.8,.2,1)`; pointers settle in 320 ms
like a damped needle. With reduced motion things change at once.

## How it behaves

- **The day dial** (new tab): five degrees are an hour. Left of the pointer, minutes browsed in each five-minute slice, from
  this computer's history; pointing at a slice names the page and a click brings it back. Scrolling turns to earlier days. Right
  of it, what is planned. With history off it is only a clock.
- **The assistant's dial**: its last minute, one mark a second: microphone level while listening, paragraphs while reading,
  words while writing. Nothing moves when nothing happens.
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

Gradient text, glows, coloured shadows, blurred blobs, emoji as icons, sparkles for the assistant, everything in rounded cards,
capitals for labels, decorative charts, looping animation, text smaller than 11.5, contrast under 4.5 to 1 for text and 3 to 1
for icons and edges that carry meaning.

## The logo

A broad blade and a needle: the two hands of a watch at ten past ten, ending in one point. Files in `brand/`: `mark.svg` from 64
pixels, `mark-small.svg` for 16 to 48, `mark-flat.svg` in one colour, each also for light backgrounds, and the lettering. The
lettering uses the same two parts. No trademark search has been made.

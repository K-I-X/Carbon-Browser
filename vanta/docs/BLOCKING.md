# Blocking ads and trackers

The crate `vanta-block` decides, the Windows program carries it out. **The crate is finished and tested on Linux, in a real Chromium too. The
program doesn't use it yet**, so nothing here has run on Windows, and it was never tried on the real YouTube.

## What it does

- **Requests.** Every request of a page, its frames and workers is checked before it leaves. The answer is: allow, block, or answer with a harmless
  copy, so that a page whose tracker is missing still works. The rules are read by Brave's engine, the crate `adblock`.
- **What is left on the page.** Ad boxes are hidden, also those that appear later, in frames, and posts that are found only by a word like
  "Sponsored" inside them. A blocked picture or frame leaves no hole.
- **Video ads.** uBlock Origin's scripts run before the page's own and take the ads out of the player's data. That is how ads disappear on YouTube.
- **Windows a page opens** by itself to show an ad.

`generichide` in a list switches off only the general hiding rules for a site. The rules for that site stay, as on YouTube and Reddit.

Levels: **off**; **standard**, which is what the lists say; **strict**, which also stops reports to other sites (`sendBeacon`, `ping`) and websites that
reach for devices in the home network. Any site can be switched off. A person's own rules are checked line by line; they can't use the
scripts uBlock Origin calls "trusted".

Counted is only what was answered in place of the network. A Ghost window counts for itself and forgets everything when it closes.

## The lists

| List | For | Licence | In the program |
|---|---|---|---|
| EasyList | ads | GPL-3.0+ or CC BY-SA 3.0+ | yes |
| EasyPrivacy | trackers | the same | yes |
| uBlock filters, with Badware, Privacy, Unbreak | ads, harmful sites, trackers, repairs | GPL-3.0 | yes |
| uBlock filters: quick fixes | YouTube, within hours | GPL-3.0 | yes |
| Liste AR | Arabic pages | CC BY-SA 3.0 | **no**, fetched |
| uBlock annoyances and cookies, EasyList cookies, annoyances, newsletters | only when switched on | as above | no, fetched |

Credit: the EasyList authors (https://easylist.to), Raymond Hill and the uBlock Origin contributors, the authors of Liste AR. Each licence was read at
its source on 2 January 2027. Liste AR may not be carried: CC BY-SA 3.0 doesn't go together with the GPL. Peter Lowe's list isn't used, because its licence
couldn't be read.

| Other parts | Licence |
|---|---|
| `adblock` 0.14, `cssparser`, `selectors` | MPL-2.0 |
| uBlock Origin's 154 scripts and 50 stand-ins (commit 826b4d2) | GPL-3.0+; `google-ima.js` comes from Mozilla (MPL-2.0), `google-ima-dai.js` from AdGuard (GPL-3.0) |

VANTA is AGPL-3.0-or-later and may carry all of these. The installer has to carry the licences and credits, and a copy of this table.

`crates/vanta-block/res/` holds the first set, 2.1 MB, so a fresh install blocks without a connection. `res/make.mjs` makes it anew; do that for every release.

**Renewal.** Each list says how long it lasts; VANTA keeps to that between 4 hours and 7 days, and asks for the quick fixes every 5 hours at the latest. It asks "is there
something new", without cookies and under a name that says nothing of VANTA. The servers (GitHub, jsDelivr) see the computer's address, as with any download. A list is
refused when it is longer than 12 MB, isn't text, has no title, can't be read by half, or shrank to less than half; then the old one stays and it is asked for
again after an hour. Files damaged on the disk aren't used. The ready engine is kept beside them, so a start parses nothing.

## What it can't do

- Ads that are part of the video stream, and words of a speaker about a sponsor.
- Trackers and ads that come from the site's own address, unless a list knows their path. Trackers hidden behind another name in the DNS.
- **Promise that YouTube stays without ads.** YouTube changes often, and may slow down or warn people who block. The quick fixes follow within hours or days.
  One answer of its player (`get_watch`) keeps one of its two lists of ads, as in uBlock Origin on Chromium. On music.youtube.com, m.youtube.com and the
  embedded player without cookies the scripts cover data that is read with `JSON.parse`, not with `Response.json()`.
- On other sites than YouTube, the scripts may come too late on the first page that is opened by a link: the engine makes no promise there.
- 859 of the 178,695 rules of the first set (0.5 %) can't be used: 509 with options the engine doesn't know (rewriting an answer, skipping a link's detour, blocking by IP address or header),
  168 that would change a page's source on its way, 56 general `#@#`, which VANTA carries out itself, and 126 others. They are counted in a test.
  Rules that clean addresses (`removeparam`) or add a policy to an answer (`csp`) are read and do nothing.
- Boxes inside a component with a tree of its own (shadow root) aren't hidden.

## Numbers

Measured on 2 January 2027 on Linux with 4 cores (Intel Xeon, 2.1 GHz) that other builds were using at the same time, with the real lists of that day, all eight of the
standard set. **Not measured on Windows**, and without what WebView2 itself needs to ask the program.

| | Standard | With annoyances |
|---|---|---|
| Building the engine and writing it down | 0.31 s | 0.37 s |
| Opening the ready file (16 MB, 19 MB) | 17-25 ms | 33 ms |
| A request, middle of 10,000 (goal: 50 µs) | 7.3 µs | 7.5 µs |
| 99 of 100 under | 20-27 µs | 21-29 µs |
| The worst | 1.8-5 ms | 1.9-3.2 ms |
| An address of 63 KB | 0.6 ms | 0.7 ms |
| Memory, right after opening | 18 MB | 22 MB |
| Memory, after 10,000 requests | at most 28 MB | at most 32 MB |

The worst is a rule with a pattern that is used for the first time, and whatever else the computer did. The memory after the requests includes the 10,000 addresses themselves. After
building instead of opening, the process keeps up to 65 MB until its next start.

A page in Chromium (middle of 15 loads, script, style and layout together, through a test program that is slower than WebView2's messages): a line of text 2 ms without and 7 ms with;
10,000 elements with 5,000 different names 83 and 152 ms; 20 small frames of another site 148 and 228 ms.

## How to check it

    cargo test -p vanta-block --features net
    cargo build --release -p vanta-block --example stand_in
    node crates/vanta-block/tests/chromium.mjs <target>/release/examples/stand_in
    cargo run --release -p vanta-block --features net --example measure -- <folder>      # twice: fetched and built, then opened

The tests cover the forms of rules, the real lists and what is refused of them, redirects, exceptions, frames, `generichide`, hostile lists, renewal, the
counts, and 37 addresses that sign-in, payment, captcha, embedded video and maps need, at both levels. In Chromium: a made-up video page whose
data has ads in the places where YouTube's has them, on a typed address, a link, a reload and back; no real site is loaded.

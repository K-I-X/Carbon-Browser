# What Brave Search, Google Search and Bing can do, and what VANTA Search does about it

From the first letter typed to the answer. Only the search engines, not their browsers. How VANTA Search works: [SEARCH.md](SEARCH.md).
Audited on 2 January 2027.

## How this was found out, and what that is worth

No results page of any search engine was opened, read or automated. But the help pages could not be opened either: the network of
the computer this was written on refuses `search.brave.com`, `brave.com`, `support.google.com` and `support.microsoft.com` (each was
tried; the name does not resolve). That includes three pages the owner named: Brave's settings page, its whole release notes and the
post about Boards. So:

- **Read in full:** only the four files of Brave's Goggles guide on GitHub: [getting started][b-gs], [quickstart][b-qs], [readme][b-readme] and
  [questions][b-faq]. Links to them carry **(read)**.
- **Every other link was not opened.** A web search tool returned its title and a written summary with short quotes. The link is
  where that text says it is from; where one summary covered several pages, which of them said it is the best reading of it.
  Details can be wrong, old or incomplete, most of all labels and what is in which country.
- **(users)** marks a forum post by users: a report, not documentation.
- **not confirmed** means no page was found that says it. It does not mean the feature is missing there.

What is therefore open, and needs somebody to read the page in a browser: see [Still to be read](#still-to-be-read).

## How to read the tables

One row, one feature. The id never changes. *VANTA does* is the sentence a test checks; where the three don't document a detail, the
detail is VANTA's own decision. *State* is one of the
owner's four marks, or one of two more for what those don't cover:

- `verified`: seen working in the built Windows program, or for a pure rule by its test; *Seen* says what was seen and when.
- `partial`: works in part; *Seen* says which part doesn't.
- `blocked`: a key, a licence, a service or the engine is missing; *Limits* names it exactly.
- `untested`: built, but nobody has seen it work yet.
- `missing`: not built yet. Everything starts here. `no`: makes no sense for VANTA; *Limits* says why.

*Where* is the file that does it, *Test* the test's name, *Seen* the observed result. A result from a recorded or made-up answer is
marked "(sample)" and never counts as a live one.

"Nothing is shown" is a right result in many rows: a card or group without good data must not appear.

## 1. Discovery

### Typing

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| D01 | Suggestions while typing | [Brave][b-suggest], [Google][g-auto], [Bing][m-suggest] | Typing two letters lists at most eight rows, the first ones from this computer, without waiting for the network. | Suggestions from outside need a source that permits it. Brave's service needs a key. | missing | | | |
| D02 | Suggestions name their kind | not confirmed for any | Each row says in words what it is: open tab, bookmark, history, site, sum, shortcut, web search. | | missing | | | |
| D03 | Suggestions about a thing, with a picture and a few words | [Brave][b-suggest] ("rich": type, title, description, picture) | When a title in VANTA's index equals the text, its row also shows a few words about it. | At Brave only on some plans. | missing | | | |
| D04 | Trending searches before anything is typed | [Google][g-auto]; can be switched off | An empty field shows the person's own recent searches or nothing, never what others search for. | `no` for trends: distracting, and nobody asked. | no | | | |
| D05 | Suggestions can be switched off | [Google][g-auto] (trends and personal ones; the basic ones can't, [users][gu-trend]), [Bing][m-suggest] | With "Suggestions from outside" off, typing sends no request at all; local rows still come. | Bing forgets the choice when cookies are cleared. VANTA keeps it in its settings. | missing | | | |
| D06 | Report a suggestion | [Google][g-auto] | A local row can be deleted from the list with Shift+Delete and does not come back. | Nobody to report to; local rows are the person's. | missing | | | |
| D07 | Late suggestions are dropped | not confirmed for any | After the text changed, an answer to the older text never changes the list. | | missing | | | |
| D08 | The highlighted row stays put | not confirmed for any | When rows arrive late, the selected row keeps its place and Enter does what was visible when it was pressed. | | missing | | | |

### Understanding

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| D10 | Spelling corrected, with undo | [Brave][b-llm] (`spellcheck` in its service, on by default), Google "Showing results for … Search instead for …" ([users][gu-spell]), Bing not confirmed | `kuwiat weather` searches `kuwait weather`, says so above the results, and one click or Enter on "Search for kuwiat weather" gives the words as typed. | | missing | | | |
| D11 | Spelling offered, not applied | not confirmed (Google's "Did you mean") | When the corrected words are less certain, results stay those of the typed words and the correction is a link. | | missing | | | |
| D12 | Words are left alone when asked | Google: quotes ([users][gu-spell]), Verbatim ([press][x-verb]) | Words in quotes, after `+`, or with "as typed" on are never corrected, stemmed or replaced. | | missing | | | |
| D13 | The choice "as typed" lasts | not confirmed for any | "As typed" stays on for changes of kind, filter and page, and ends with new words. | | missing | | | |
| D14 | The site itself first when its name is asked for | [Brave][b-new] ("better at predicting when you look for a specific website") | `kuwait airways` and `الخطوط الكويتية` have the airline's own site first. | Only for sites VANTA's sources know. | missing | | | |
| D15 | Fresh results when the question asks for it | [Brave][b-new], [Bing][m-how] | `election results` ranks by date more than `photosynthesis` does, and the reason says "recent". | Only pages with a known date. | missing | | | |
| D16 | The country is understood from the words | [Brave][b-new] | `مطاعم حولي` and `restaurants hawally` put places in Kuwait first even with the region set to everywhere. | | missing | | | |
| D17 | Meaning, not only the same words | [Bing][m-how] (synonyms, abbreviations) | `كراج` also finds `ورشة سيارات`, ranked below exact matches. | A small list of word groups, not a model. | missing | | | |
| D18 | Arabic forms | not documented by any | `الكويت`, `كويت`, `اَلْكُوَيْت` and `الكويـت` find the same pages, and the exact form ranks first. | | missing | | | |
| D19 | Mixed Arabic and English | not documented by any | `شروط visa kuwait` finds pages in both languages. | | missing | | | |

### Results

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| D20 | Web results | all three ([Brave][b-over], [Google][g-vis], [Bing][m-how]) | Each result has the site's name and address, title, snippet with the found words marked, and nothing that is an ad. | Coverage is VANTA's index plus the sources switched on. Not the whole web. | missing | | | |
| D21 | Site icon, name and address on each result | [Google][g-vis] ("attribution") | The real host is always visible; a name given by the page never replaces it. | Icons only from this computer or the source, never fetched from the site before a visit. | missing | | | |
| D22 | Date on a result | [Brave][b-web-api] (`age`) | A date is shown only when the page or source gives one; otherwise there is none. | | missing | | | |
| D23 | Inner links under a site's own result | [Google][g-vis] (sitelinks) | When the site itself was asked for, up to six pages of it from the index stand under it. | Sites in VANTA's index only. | missing | | | |
| D24 | Longer and richer descriptions | [Brave][b-snip], up to five extra excerpts in [its service][b-web-api]; rich results at [Google][g-rich] | A result can be opened up in place to show more passages with the found words. | Passages exist only for VANTA's index and sources that send them. | missing | | | |
| D25 | Details by type: rating, price, author, recipe, film, book, question, software | [Brave][b-types], [Google][g-rich] | Details that the page itself states in its structured data are one line under the snippet, and never guessed. | | missing | | | |
| D26 | Featured snippet | [Brave][b-snip] (places, lists, direct answers), Google not confirmed in detail | A passage answering the question stands first, word for word, with its page and date; if the passage isn't clear there is none. | | missing | | | |
| D27 | Card about a person, place or thing | [Brave][b-types] (infobox), Google (knowledge panel, named in [its help][g-aio]) | A clear subject gets one card with name, a few words, a picture, facts and its source. | Open data such as Wikidata. | missing | | | |
| D28 | Questions others ask, with answers | [Google][g-vis], [Bing][m-how], [Brave][b-types] (`faq`) | Each question opens in place to an answer quoted from a linked page; opening one adds no new ones. | Real pages only, so often fewer than four. | missing | | | |
| D29 | Related searches | [Google][g-vis], [Bing][m-how] | Up to eight, at the end of the page, made from real titles and links between subjects. | | missing | | | |
| D30 | Top stories | Google ([favourites][g-pref]), [Brave][b-types] (`news`) | A question about something current shows up to four news results as one group, each with outlet and time. | Needs a news source. | missing | | | |
| D31 | Chosen favourite outlets | [Google][g-pref], all languages since its [expansion][g-pref-lang] | A site the person ranks higher (P40) is also higher in news. | One mechanism, not two. | missing | | | |
| D32 | Pictures and videos inside web results | [Google][g-vis], [Brave][b-types] | A group stands where its place by rank is, keeps that place, and its heading opens that view. | | missing | | | |
| D33 | Discussions and forum threads | [Brave][b-disc] (Reddit, StackExchange; shown when freshness, popularity and quality say so), Google (Forums filter, [help][g-filters]) | Threads are a group on the web page when they help and a view of their own; each has forum, date and number of answers when known. | Reddit needs an agreement and a key. Stack Exchange is open with credit. | missing | | | |
| D34 | Discussions can be switched off | [Brave][b-disc] | With it off the group never appears; the view stays. | | missing | | | |
| D35 | Duplicates merged | Google not confirmed | The same page from two sources is one result naming both. | | missing | | | |
| D36 | One site may not fill the page | not confirmed | At most two of the first ten are from one site, unless `site:` or the site's name was asked for. | | missing | | | |
| D37 | More results | [Brave][b-over] (pages) | Pages with numbers and "Next"; page 2 has no result of page 1; the page number is in the address. | No endless scrolling: the place would be lost. Brave's service stops after ten pages (not confirmed). | missing | | | |
| D38 | Number of results per page | Google had it; users report 10 now ([users][gu-ten]) | Ten per page. | `no` setting until someone needs it. | no | | | |
| D39 | Say what you think of a result | [Brave][b-feedback] (icons; anonymous), [Google][g-about] | "Good" or "Not good" with an optional note is kept on this computer and can be deleted. | Sent nowhere unless switched on, and there is nowhere yet. | missing | | | |
| D40 | About this result and its site | [Google][g-about] (what Wikipedia and others say; some regions) | The result's menu says who runs the site when open data knows it, since when it is in the index, and which source found it. | | missing | | | |

### Views and filters

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| D50 | Views: web, images, videos, news, maps, shopping, discussions | [Brave][b-over], [Google][g-filters] | The seven views keep one fixed order; changing view keeps the words, language, region and date. | Google's order changes with the question; VANTA's does not. | missing | | | |
| D51 | Only text links | [Google][g-webf] ("Web", no AI Overview, no pictures) | One setting, "Plain results", shows links only, and stays on. | | missing | | | |
| D52 | Short videos, books | [Google][g-filters] | No view of their own. | `no`: short videos are entertainment; books can be found with the other views. | no | | | |
| D53 | Date | [Brave][b-over] (24 hours, 7, 31, 365 days, from–to in [its service][b-news-api]), Google Tools ([help][g-filters], [users][gu-range]) | Any time, 24 hours, 7 days, 31 days, a year, or two dates of one's own; only pages with a known date are kept, and the page says how many were left out. | Google's filter is reported to let undated pages through ([users][gu-tools]). | missing | | | |
| D54 | Region of the results | [Brave][b-set], Google ([users][gu-region]), [Bing][m-how] | The region can be changed on the page without opening settings; Kuwait is in it; "everywhere" exists. | Brave's documented list for its service has [about 37 countries][b-codes] and Kuwait wasn't seen in it. | missing | | | |
| D55 | Language of the results | [Brave][b-set], `lang:` | Results can be any language, Arabic, English or both. | | missing | | | |
| D56 | Language of the page | [Brave][b-set] | The page is fully English or fully Arabic, independent of the results' language. | | missing | | | |
| D57 | SafeSearch | [Brave][b-safe] (off, moderate, strict), [Google][g-safe] (Filter and others), [Bing][m-safe] | Off, moderate (default: no explicit pictures and videos, text stays) and strict (nothing explicit, and nothing that can't be judged); the state is readable on the page. | Each source must be asked with the same level; one that has no such switch is left out at strict. | missing | | | |
| D58 | SafeSearch fixed by an administrator | [Brave][b-safe] (network), [Google][g-lock], [Bing][m-safe]; also [Brave's own addresses][b-sub] without AI, safe, or both | With the Windows policy set, the level can't be changed in VANTA and the page says who set it. | Needs the program to read the policy (registry). The network tricks of the three don't apply: VANTA has no server to redirect. | missing | | | |
| D59 | AI fixed off by an administrator | [Brave][b-sub] | With the policy set, no AI control appears at all. | Same. | missing | | | |
| D60 | Filters show and can be cleared | [Google][g-filters] ("Clear") | Each active filter is a word on the page with its own ✕; "Clear" removes all filters and keeps the words. | | missing | | | |
| D61 | Images: size, colour, type, licence, file type, shape | [Google][g-adv], [licence][g-img], Bing [filters][m-img] and [its service][m-img-api] | Each filter changes the results; a filter no active source can answer is not offered. | Brave said in 2023 such filters [would come later][b-img]; not confirmed since. | missing | | | |
| D62 | Images: people in them | [Bing][m-img] (faces) | | `no`: needs face detection, and helps little. | no | | | |
| D63 | Image preview beside the grid | Brave (side panel, [users][bu-img]) | A picture opens beside the grid with arrows to the next, its page, size, author and licence; Esc returns to the same picture in the grid. | | missing | | | |
| D64 | Videos: length, date, quality, captions, source | [Google][g-filters] (duration, time, quality, captions), [Bing][m-vid] (under 4, 4 to 20, over 20 minutes; quality; date; source) | Length, date and source filter the list; quality and captions only when a source knows them. | | missing | | | |
| D65 | Video preview on hover | Bing not confirmed | | `no`: moves, makes noise and asks the video site before a click. | no | | | |
| D66 | News by date and outlet | [Brave][b-news-api] (date) | News can be ordered by relevance or newest first, and limited to one outlet. | | missing | | | |
| D67 | Shopping: price, category, brand, sale, in stock nearby | [Google][g-shop], [stock][g-stock], [Bing][m-shop] | Real offers with price, currency, shop and the time the price was seen; filter by price and shop. | No open source of offers for Kuwait is known. Without one the view says so and offers the search elsewhere. | missing | | | |
| D68 | Price history, price alerts | [Google][g-price] (United States), [Bing][m-shop2] | The view says it has no price history, or shows nothing about it. | Needs a licensed price history. `blocked` until there is one. | missing | | | |
| D69 | Coupons, cashback, reward points | [Bing][m-shop2] | | `no`: selling, not finding. | no | | | |
| D70 | Products a local shop has | [Brave][b-new] | Under a place, only products its own page or a source lists, with the date. | No open data in Kuwait known. | missing | | | |

## 2. Power tools

### Operators

What the three document, and what VANTA accepts. Names work in any case; `AND`, `OR` and `NOT` only in capitals ([Brave][b-ops-api], [Bing][m-opt]
require it too). No space after the colon ([Google][g-ops]).

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| P01 | `"exact words"` | all ([Brave][b-ops-api], [Google][g-ops], [Bing][m-opt]) | Only pages with these words in this order; also with “ ” and « »; a missing end quote means to the end. | Sources that can't do it are checked again by VANTA on title and snippet. | missing | | | |
| P02 | `+word` | [Brave][b-ops], [Bing][m-opt]; Google dropped it in 2011 ([press][x-verb]) | Only pages with exactly this word. | | missing | | | |
| P03 | `-word` | all | No page with this word in title, address or text; `-"two words"` and `-site:x` work; the minus inside `e-mail` does not count. | Users report that Bing [doesn't always obey][mu-not]. | missing | | | |
| P04 | `AND` | [Brave][b-ops-api], [Bing][m-opt] (also `&`) | `a AND b` has only pages with both; a plain space prefers them but may show pages with one. | At Bing every space is an AND. | missing | | | |
| P05 | `OR` | [Brave][b-ops-api], [Bing][m-opt] (also the bar) | `a OR b` has pages with either; the bar is accepted as `OR`. | Google not confirmed. | missing | | | |
| P06 | `NOT` | [Brave][b-ops-api], [Bing][m-opt] | The same as `-`. | | missing | | | |
| P07 | Brackets and precedence | [Bing][m-opt]: brackets, quotes, then `NOT` `-` `+`, then `AND`, then `OR` | `(a OR b) c` and `a OR b c` differ as that order says; an unclosed bracket is closed at the end. | That brackets come first was seen in other languages of the page only. Brave doesn't document brackets. | missing | | | |
| P08 | `site:` | all | This domain and everything under it; an ending like `site:gov.kw` works; `site:x.com/docs` limits the path; two with `OR` work. | | missing | | | |
| P09 | `filetype:` and `ext:` | [Brave][b-ops] both, [Google][g-ops] `filetype:`, [Bing][m-kw] both | Both mean the same: the document's type, by what the source says or the address ends in. | | missing | | | |
| P10 | `intitle:` | [Brave][b-ops], [Bing][m-kw] (one word each), Google ([users][gu-ops]) | One word or a phrase in quotes, in the title. | | missing | | | |
| P11 | `inbody:` | [Brave][b-ops], [Bing][m-kw] | In the text, not in the title only. | External sources send no full text; then the snippet decides and the page says so. | missing | | | |
| P12 | `inpage:` | [Brave][b-ops-api] | In the title or the text. | | missing | | | |
| P13 | `lang:` `language:` | [Brave][b-ops-api] `lang:` with two letters (ISO 639-1); [Bing][m-kw] `language:` | `lang:ar` keeps Arabic pages and wins over the language filter. | `language:` at Brave not confirmed. | missing | | | |
| P14 | `loc:` `location:` | [Brave][b-ops-api] `loc:` with two letters (ISO 3166-1), [Bing][m-kw] both | `loc:kw` keeps pages from Kuwait and wins over the region filter. | `location:` at Brave not confirmed. | missing | | | |
| P15 | `before:` `after:` | [Google][g-ops] (by when the page was last changed) | `after:2024`, `after:2024-05`, `after:2024-05-01`; `before:` that day, `after:` from that day on. | Other engines don't have it. | missing | | | |
| P16 | `contains:` `inanchor:` `ip:` `prefer:` `feed:` `hasfeed:` `url:` | [Bing][m-kw] | Searched as plain words, without an error. | `no`: links to files, link texts, servers and feeds are not in VANTA's index. | no | | | |
| P17 | `inurl:` `intext:` `*` | Google ([users][gu-ops]) | `inurl:` is a word in the address; `intext:` is `inbody:`; `*` inside quotes stands for one word. | Cheap to have, nobody documents them officially. | missing | | | |
| P18 | What an operator did is visible | not confirmed for any | Each understood operator is a labelled word above the results that can be removed with one click. | | missing | | | |
| P19 | A wrong operator | Brave's service can [fall back][b-web-get] to results without operators | `lang:xx1` or `site:` without a value is searched as plain words, and the page says so. | | missing | | | |
| P20 | Nothing found with operators | the same | The page says nothing matches and offers the search without them; it never drops them silently. | | missing | | | |
| P21 | A form for all of it | [Google][g-adv] (Advanced Search) | "Exact words", "without", "site", "file type" can be filled in by hand and write the same operators into the field. | | missing | | | |
| P22 | Very long searches | [Bing][m-opt] uses only the first 10 words | Up to 32 words and 400 characters are used; the page says when something was cut. | Each source has its own limit. | missing | | | |

### `!` shortcuts

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| P30 | `!w otters` goes to that site's search | [Brave][b-bang] (thousands; `!w`, `!r`, `!a`, `!tw`) | Enter opens Wikipedia's own search for `otters`; no source of VANTA is asked. | https only. | missing | | | |
| P31 | Where it may stand | Brave not documented | As the first or the last word, in any case; elsewhere, in quotes or unknown it is a plain word (`css !important`). | | missing | | | |
| P32 | It says where Enter leads | not confirmed for any | While typing, the first row reads "Search Wikipedia for otters" before Enter is pressed. | Going to another search engine is only ever an open, asked-for step. | missing | | | |
| P33 | Without words | not documented | `!w` alone opens the site's front page. | | missing | | | |
| P34 | Searchable directory | [Brave][b-bangs] (a flat list), [DuckDuckGo][x-ddg] | A page lists every shortcut by name, site and subject, and finds `yt` and `youtube`. | VANTA's own short list, made by hand. Copying someone's list of thousands needs its licence. | missing | | | |
| P35 | One's own | Brave: none found; [DuckDuckGo][x-ddgnew] by submission (`{{{s}}}`); [Kagi][x-kagi] own ones (`$1`, `$2`, the rest in `$N`) | Name, address with `%s` once, try, save; one's own wins over a built-in of the same name; delete brings the built-in back. | | missing | | | |
| P36 | By country | [DuckDuckGo][x-ddg] | `!w` opens Arabic Wikipedia when the page is Arabic. | Only where the site has it. | missing | | | |
| P37 | Straight to the first result (`!` and a space) | [DuckDuckGo][x-ddg] | | `no`: opens a page nobody has seen. | no | | | |
| P38 | Also in the address bar | [Brave][b-bang] | The address bar, new tab, sidebar and Ctrl+K understand the same shortcuts. | In the Windows program, later. | missing | | | |
| P39 | Switch off | asked for by [users][bu-bang] | One setting; then `!w` is a word. | | missing | | | |

### Sites higher, lower, never

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| P40 | Raise a site | [Brave][b-rr], [post][b-rr-blog] | From the result's menu, `docs.rs` goes one or two steps higher in all later searches, and at once on this page. | Brave shows no steps in what was seen; VANTA has -2 to 2. | missing | | | |
| P41 | Lower a site | not found at Brave (only raise and remove) | The same, downwards; the site still appears. | | missing | | | |
| P42 | Never show a site | [Brave][b-rr] | It disappears at once from all views, with everything under it; the page says "1 hidden" and can show it once. | `site:` for a hidden site still finds it, and says it is hidden. | missing | | | |
| P43 | Undo | [Brave][b-rr] ("at any time") | Right after each change an "Undo" stands for ten seconds and with Ctrl+Z, and gives the earlier order exactly. | | missing | | | |
| P44 | List and reset | [Brave][b-rr] (in settings) | One page lists all sites with their weight, each can be changed, and "Reset all" asks once and can be undone. | | missing | | | |
| P45 | Kept safely | Brave keeps them in cookies; cleared cookies [lose settings][bu-reset] | Clearing browsing data keeps them unless they are ticked. | | missing | | | |
| P46 | They aren't a mark of the person | Brave [warns][b-rr] that a rare set of rules could identify someone | Rules are applied on this computer and sent to no source. | | missing | | | |

### Lenses (Brave: Goggles)

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| P50 | A text of rules changes the order | [Brave][b-gs] (read) | A lens with `$boost=3,site=docs.rs` puts docs.rs higher and marks it as moved. | Works on what the sources found; it can't bring pages nobody found. Brave [says the same][b-faq] (read). | missing | | | |
| P51 | One rule per line; empty lines and `!` lines are skipped | [Brave][b-qs] (read) | The same. | | missing | | | |
| P52 | Plain text is a part of the address | [Brave][b-qs] (read) | `/r/rust/` matches every address containing it; without an action it raises. | | missing | | | |
| P53 | `*` | [Brave][b-qs] (read): zero or more characters, at most 2 in a rule | The same. | | missing | | | |
| P54 | `^` | [Brave][b-qs] (read): one character that is not a letter, digit, `_`, `.`, `%` or `-`, or the end; at most 2 | The same; `/foo.js^` matches `/foo.js?x=1` and not `/foo.jsx`. | | missing | | | |
| P55 | the bar at the start or end | [Brave][b-qs] (read) | Start or end of the address; both at once mean the whole address. | | missing | | | |
| P56 | `$site=` | [Brave][b-qs] (read); their Rust example uses `site=rs` for a whole ending | The domain and what is under it; alone or after a pattern. | That it covers subdomains is read from the example, not stated. | missing | | | |
| P57 | `$boost` `$boost=1…10` | [Brave][b-qs] (read) | The same; without a number it is 1. | | missing | | | |
| P58 | `$downrank` `$downrank=1…10` | [Brave][b-qs] (read) | The same. | | missing | | | |
| P59 | `$discard` | [Brave][b-gs] (read) | The result isn't shown. | | missing | | | |
| P60 | `$discard` alone | [Brave][b-gs] (read) | Everything no other rule matches is dropped; other rules win over it. | | missing | | | |
| P61 | `$intitle` `$indescription` `$incontent` `$inurl` | [Brave][b-qs] (read): announced "in the future", `$inurl` is the default | `$intitle` and `$indescription` look in title and snippet; `$incontent` is refused with a sentence. | Brave had not built them when that text was written. | missing | | | |
| P62 | Two rules on one result | [Brave][b-gs] (read): discard, then boost (higher first), then downrank (lower first) | Exactly this order; one rule decides, they never add up. | Brave's [service page][b-gog-api] says higher first for both. VANTA follows the guide that was read. | missing | | | |
| P63 | Head of the file | [Brave][b-gs] (read): `name`, `description`, `public`, `author` needed; `homepage`, `issues`, `transferred_to`, `avatar` (a hex colour), `license` optional | `name` is needed, the rest is read when there; unknown heads are comments. | `transferred_to` is shown as a link and never followed by itself. | missing | | | |
| P64 | Limits | [Brave][b-gs] (read): 2 MB, 100,000 rules, 500 characters a rule | The same; more is refused with the line and the reason. | | missing | | | |
| P65 | A mistake in a rule | [Brave][b-qs] (read): submitting fails, with feedback | The lens can't be saved; every wrong line is named with its number and what is wrong. | | missing | | | |
| P66 | Make and edit | Brave: a file on GitHub, Gist or GitLab, [no editor][b-faq] (read) | An editor on the page: add a rule by form or as text, both show the same rules. | | missing | | | |
| P67 | Try before saving | Brave: change, submit, look again | The results on the screen move while editing; "Cancel" gives the old order back exactly. | | missing | | | |
| P68 | Import and export | Brave: the file is the lens | A `.goggle` or text file can be opened and saved; out and in again gives the same bytes. | Brave's own examples work, as far as their licence allows using them. | missing | | | |
| P69 | From an address | [Brave][b-gs] (read): an https address of a file | Opening an https address shows name, author and number of rules first; nothing is used before a yes. | 2 MB, ten seconds, text only. | missing | | | |
| P70 | Discover | [Brave][b-gs] (read): public ones, search, popular | A list comes with VANTA and can be searched. | A community list needs a server somebody runs. Until then files and addresses. Popularity isn't shown, because nobody counts it. | missing | | | |
| P71 | Follow | [Brave][b-gs] (read): kept in the browser | A followed lens is checked for changes when asked; changes are shown before they are used. | | missing | | | |
| P72 | Use one for a search | Brave: one at a time on the page ([read][b-faq]), up to three in [its service][b-gog-api] | One lens or none is chosen next to the filters and is in the address; it ends with a new search unless pinned. | | missing | | | |
| P73 | It also works on news, videos, discussions | [Brave][b-qs] (read) | The same. | | missing | | | |
| P74 | Why it moved | [Brave][b-gs] (read) explains results a rule changed | "Moved up by 'Rust programming', rule 12: …" | | missing | | | |
| P75 | Lens and one's own sites together | not documented | "Never" by the person wins over every lens; otherwise the lens decides first, then the person's weight is added. | | missing | | | |
| P76 | Share | [Brave][b-gs] (read): a link with the address of the file | The lens's file or address can be copied. | | missing | | | |
| P77 | Delete | Brave: delete the file, then submit again | One click, with undo. | | missing | | | |
| P80 | Why this result stands here | Google names the words that matched (not confirmed) | The menu lists up to five reasons with their weight; they add up to the order that is shown. | | missing | | | |

## 3. AI and research

All of it is off until asked for, and comes with Ask and Boards, later. Each row needs a model: the person's own key, a local model or a
service somebody hosts. Ordinary search may not wait for any of it.

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| A01 | Short answer above results | [Brave][b-ai], [Google][g-aio] (also [in Arabic][g-aio-ar]), [Bing][m-cop] | With it on, a place of fixed height is kept; results are readable first and do not move when the answer comes. | | missing | | | |
| A02 | Off really means off | [Brave][b-sub] (setting; separate address), [Google][g-aio] (cannot be switched off), Bing (only partly, [users][mu-ai]) | Off is the default, survives restarts and clearing data, and then no AI request is ever made. | | missing | | | |
| A03 | Every sentence has its source | [Bing][m-cop] (links on whole sentences), Google (links) | Each sentence links to the page it is from, and to the passage; a sentence without one isn't shown. | | missing | | | |
| A04 | It admits not knowing | not confirmed for any | With too little in the sources it says so instead of answering. | | missing | | | |
| A05 | Ask mode | [Brave][b-ask], [Google][g-aim], [Bing][m-cop] | A conversation at its own address, opened by a button or `??` at the end. | `??` is Brave's, in the address bar ([post][b-ask]). | missing | | | |
| A06 | Follow-up questions | all three | A follow-up knows what came before; suggested ones are only offered. | | missing | | | |
| A07 | Deep research | [Brave][b-ask] (dozens of searches, thousands of pages), Google ([hundreds of searches][g-io], in 2025 not for all) | Shows its plan, steps and pages read, can be stopped, and ends in a text with sources. | Cost and limits of the model and sources are shown first. | missing | | | |
| A08 | Questions about a picture | Brave ([page][b-askpage]: gif, jpeg, png, webp), [Google][g-aim] | A dropped picture is sent only to the chosen model, after saying so. | Needs a model that sees. | missing | | | |
| A09 | Questions about a file | [Google][g-aim] (PDF; regions limited) | The same for PDF and text. | | missing | | | |
| A10 | Search with a picture | [Google Lens][g-lens], [Bing][m-feat] | With a licensed index: a dropped picture finds the same and similar ones. Until then the field refuses pictures with a sentence. | Needs such an index and its key. `blocked`. | missing | | | |
| A11 | Cards in answers: videos, news, products, places | [Brave][b-ask] | Only things the ordinary sources returned, with their source. | | missing | | | |
| A12 | Voice, camera, live talk | Google ([help][g-aim]) | | `no` for now: not search. | no | | | |
| A13 | Making pictures | [Bing][m-creator] | | `no`: not search. | no | | | |
| A14 | Delete a conversation | [Google][g-aim]; Brave: by itself after 24 hours without use ([help][b-share]), a button not confirmed | One or all, at once, from this computer. | What a provider keeps is its own matter and is said. | missing | | | |
| A15 | Share a conversation | Brave ([help][b-share]: kept up to 7 days) | Only by a deliberate step that shows exactly what will be shared. | A link needs a host. Without one: export as a file. | missing | | | |
| A16 | Conversations stay private | [Brave][b-share]: encrypted, the key on the device | Kept in VANTA's own storage; private windows keep none. | | missing | | | |
| A20 | Board beside the chat | [Brave][b-boards] (trips, dinners, moves) | A document beside the conversation that both can change. | | missing | | | |
| A21 | A question before the plan | [Brave][b-boards]: one tap, own words or skip | The same; never more than three. | | missing | | | |
| A22 | Send a passage, list or table to the board | [Brave][b-boards] | The selection arrives in the board with its sources. | | missing | | | |
| A23 | `/` menu: headings, lists, tables, checklists | [Brave][b-boards] | The same, by keyboard too. | | missing | | | |
| A24 | Move, copy, delete blocks and sections | [Brave][b-boards] | By dragging and with Alt+↑ and Alt+↓. | | missing | | | |
| A25 | Place cards and pins on a map | [Brave][b-boards] | Each place in the board is a pin; choosing one shows the other. | Map data: see N03. | missing | | | |
| A26 | Changes wait for a yes | [Brave][b-boards]: when one change touches other parts it offers "Update" or "Dismiss" | The same; the change is shown before it is made. | | missing | | | |
| A27 | Versions | [Brave][b-boards]: who changed what, back to any | The same, and going back is itself a version. | | missing | | | |
| A28 | Undo and redo | not confirmed | Ctrl+Z and Ctrl+Y for text, blocks and accepted changes alike. | | missing | | | |
| A29 | Saved locally | [Brave][b-boards] | A crash loses at most the last two seconds. | | missing | | | |
| A30 | Encrypted read-only link | [Brave][b-boards]: updates when published; Brave can't read it | The file is encrypted before it leaves; the key is only in the link after `#`. | Needs a host. `blocked` until there is one; until then an encrypted file. | missing | | | |
| A31 | A copy of one's own | [Brave][b-boards]: not connected to the original | The same. | | missing | | | |
| A32 | Stop sharing | not confirmed | One click; afterwards the link leads nowhere. | With A30. | missing | | | |
| A33 | Search without AI | [Brave][b-sub] | With the model away, every test of the other chapters still passes. | | missing | | | |

## 4. Near and now

A card is shown only when the words clearly ask for it. Brave [says][b-new] it cut cards in wrong places by about 80%: they are a known
nuisance. Each card names its source, the time the data is from, and what is missing.

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| N01 | Places with the same name | [Brave][b-new] (Paris in France or Texas) | `salmiya` and `paris texas` go to the right one; for a doubtful name the others are one click away. | | missing | | | |
| N02 | Full addresses and quarters | [Brave][b-new] | An Arabic and an English address in Kuwait with area, block and street give the same place. | Kuwait's open address data is thin; then the street or block, and it says so. | missing | | | |
| N03 | Map view | [Brave][b-new], [Google][g-maps], Bing | Places as a list and as pins that belong together; the map can be moved and searched again there. | OpenStreetMap data with credit. Its public tile server is not for programs: tiles need a provider or a file of one's own. | missing | | | |
| N04 | One's own place | Brave: by network address, by hand or by the browser ([help][b-loc], [notes][b-new]); [Google][g-loc] | Off until asked for; a town can be typed instead; the network address is never used to guess. | | missing | | | |
| N05 | The page says which place it used | [Google][g-loc] (at the foot) | "Near Salmiya" stands on the page and can be changed there. | | missing | | | |
| N06 | Details of a business: hours, phone, site, rating, photos | [Brave][b-place] (its service), Google ([filters][g-filters]) | Each detail only when the source has it; "open now" only from hours that were read, in the place's own time. | Ratings and photos need a licensed source. | missing | | | |
| N07 | Filter places: open now, rating, price | [Google][g-filters] | "Open now" and kind of place. | Rating and price only with a source. | missing | | | |
| N08 | Nearest and best-known first | [Google][g-loc] (relevance, distance, prominence) | For `pharmacy` near Salmiya the order follows name, distance, then how complete the entry is. | | missing | | | |
| N09 | 3D buildings | [Brave][b-new], [Google][g-3d] | Where OpenStreetMap has heights, when tilted. | Few heights in Kuwait. Needs vector tiles. | missing | | | |
| N10 | Terrain | [Brave][b-new], [Google][g-maps] | Shading from open height data. | | missing | | | |
| N11 | Transit stops and lines | [Brave][b-new], [Google][g-maps] | Stops from OpenStreetMap; no times. | No open timetable for Kuwait is known. | missing | | | |
| N12 | Road signs | [Brave][b-new] | Only where a source with a fitting licence has them. | Mapillary has them; needs a free account and token. | missing | | | |
| N13 | Street photos | [Brave][b-new], [Google][g-sv], [Bing][m-maps] (not everywhere) | The same. | The same. | missing | | | |
| N14 | Traffic, aerial pictures, cycling, air, fires | [Google][g-maps], [Bing][m-maps] | | `no` for now: no open live data. | no | | | |
| N15 | Directions | Google, Bing (not confirmed here) | A link that opens the route in a map service of the person's choice. | Routing of one's own: a server. | missing | | | |
| N20 | Weather, with sunrise and sunset | [Brave][b-new], [Google][g-tips] | `weather kuwait` and `طقس الكويت`: now, hours, seven days, sunrise and sunset, in the chosen units. | | missing | | | |
| N21 | Sums | [Brave][b-rich], [Google][g-calc] | `15% of 80` and `٣ + ٤` are worked out here while typing and can be copied. | `vanta-core` can do it; not joined yet. | missing | | | |
| N22 | Units | Brave ([older page][b-codes2]), [Google][g-calc] | `5 ft in cm` is worked out here; `10 miles` offers the other system. | | missing | | | |
| N23 | Metric or imperial | [Brave][b-cook] | Follows the region at first, one setting after. | | missing | | | |
| N24 | Time there, time zones | Bing and Google not confirmed | `time in tokyo` is worked out here. | | missing | | | |
| N25 | What a word means | [Brave][b-rich] (Wordnik), [Google][g-tips] (`define`) | `define ephemeral` and `معنى كلمة`: meaning, kind of word, source. | Wiktionary, CC BY-SA. Arabic entries are fewer. | missing | | | |
| N26 | Translation | [Brave][b-new], [Bing][m-trans] | `translate good morning to arabic`. | A service that permits it, or Ask. None without a key is known to allow it. | missing | | | |
| N27 | Currencies | [Brave][b-rich] (Fixer) | `100 usd to kwd` with the day of the rate. | Many free sources lack the dinar. Daily rates, not live. | missing | | | |
| N28 | Stocks | [Brave][b-rich] (FMP), Google ([tips][g-20]) | Price, change, exchange, time, delay. | Needs a key. Boursa Kuwait needs a licence. | missing | | | |
| N29 | Crypto | [Brave][b-rich] (CoinGecko) | Price, change in 24 hours, time. | Credit and limits. | missing | | | |
| N30 | Sports | [Brave][b-rich]: football, American football, baseball, basketball, cricket, ice hockey, Formula 1 (two providers); [Google][g-20] | Next, running and last match, table, with the time of the data. | Live scores need a key; free data is late. | missing | | | |
| N31 | Elections | [Brave][b-new] (United States midterms) | Date and official source; numbers only from the official body, with the time and the share counted. | No common source. Otherwise ordinary results. | missing | | | |
| N32 | Events | [Google][g-ev] (coming ones only; name, date and place needed) | Coming events that a page states in its structured data, soonest first. | Only pages that were read. | missing | | | |
| N33 | Recipes | [Brave][b-new], [Google][g-ev] | Time, portions and ingredients that the page states; the steps are read there. | | missing | | | |
| N34 | Films, books, music | [Brave][b-types] | In the card about a thing (D27). | | missing | | | |
| N35 | Flights, parcels | [Google][g-20] (parcels), [Bing][m-flight] | A parcel number of a known form offers that carrier's own page and is sent to no source; a flight number searches as words. | Flight state needs a paid key. | missing | | | |
| N36 | Hotels, jobs, flights to buy | [Google][g-rich] (jobs) | | `no`: markets, not answers; web results find them. | no | | | |
| N37 | Programming help | Brave had CodeLLM, now in its answers ([post][b-cl]) | An error message in quotes finds documentation and questions with an accepted answer, code shown as code. | Stack Exchange, with credit. | missing | | | |
| N38 | Small tools: colour codes, dice, timers | [Google][g-calc] (colour codes) | `#1e90ff` shows the colour and its values. | The others are left out: toys. | missing | | | |
| N39 | Translate or read a word in Arabic script | not documented | Card labels and numbers follow the page's language; codes, prices and addresses keep their direction. | | missing | | | |

## 5. Privacy and the index

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| I01 | No account needed | [Brave][b-priv]; Google and Bing work without, with more when signed in | There is no account. | | missing | | | |
| I02 | Nobody builds a profile | Brave: no; [Google][g-auto] and [Bing][m-how] use earlier searches | The same words, settings and place give the same order, whatever was searched before. | | missing | | | |
| I03 | What is stored about a search | Brave [says][b-priv] it keeps the words, system, country, language and day, without the person | VANTA has no server, so nothing. What each source gets is listed in its entry (`sees`). | A hosted service would have to state its own. | missing | | | |
| I04 | The words don't leak to the visited page | Brave sends only its origin since 2022 ([help][b-ref]) | A site opened from results gets no referrer at all. | | missing | | | |
| I05 | Results aren't counted by a redirect | not confirmed | A result's link is the real address; copying it gives exactly that. | | missing | | | |
| I06 | Pictures don't tell sites who searches | not confirmed | Small pictures come only from the source that was asked anyway. | | missing | | | |
| I07 | Search history: see, delete, switch off | [Google][g-del] (also by itself after 3, 18 or 36 months, [users][gu-15]; the last 15 minutes, [post][g-15]), [Bing][m-hist] | Searches are in VANTA's history, can be deleted one by one or by time, and can be off. | | missing | | | |
| I08 | Private windows | not a matter of the engine | After closing one, no file of VANTA's holds a word that was searched in it. | | missing | | | |
| I09 | Settings without an account | Brave keeps them in cookies: `safesearch`, `country`, `units`, `theme`, `useLocation`, `geoloc`, `goggles_discard` and more ([list][b-cook]) | In VANTA's own settings; clearing cookies changes none. | | missing | | | |
| I10 | Counting use | [Brave][b-metrics]: counts only, **on** unless switched off | Off unless switched on. | Nowhere to send it yet, so no switch is shown. | missing | | | |
| I11 | Helping the index with visited pages | [Brave][b-wdp] (Web Discovery Project, opt-in) | Nothing about visited pages ever leaves the computer. | Helping needs a server and careful anonymity. Not before there is one; then opt-in. | missing | | | |
| I12 | Results from another engine mixed in | Brave: Google, opt-in, with a measure of its independence ([page][b-search]) | A second source only when switched on and allowed by its terms, with its name on each of its results. | Authorised services only. | missing | | | |
| I13 | How much is one's own | the same | The page says how many of these results came from VANTA's index and how many from whom. | Never a claim about the whole web. | missing | | | |
| I14 | How fresh and how big | [Brave][b-faq] (read): about 12 billion pages in June 2022 | Number of pages, languages, and the day of the newest, on the page about the index. | | missing | | | |
| I15 | Ask for a page to be read again | [Brave][b-contact], Google ([post][g-refresh]) | A result can be marked "out of date"; the index builder reads marked pages first. | On this computer only until somebody hosts the index. | missing | | | |
| I16 | Removal | [Brave][b-rtbf] (names, explanation, address), [Google][g-remove], [Bing][m-pol] | How to ask is written on the page about the index; the builder keeps a list of addresses never to take again. | Needs an address to write to, from the owner. | missing | | | |
| I17 | Pages that are gone or say no | [Brave][b-contact]: 404, 410 and `noindex` remove; `robots.txt` alone doesn't | 404, 410, `noindex` and `robots.txt` all remove the page at the next visit. | Stricter than Brave. | missing | | | |
| I18 | The crawler says what it is | Brave's [doesn't][b-crawl] name itself | A user agent that says it is automated and follows robots.txt. | Without the product's name, by the owner's rule. | missing | | | |
| I19 | Protection against robots | [Brave][b-priv] (addresses kept for seconds; a [calculation puzzle][b-pow]) | `vanta-index serve` limits requests for each address and keeps no list of them. | Only for the hosted service. | missing | | | |
| I20 | No ads | [Brave][b-prem] (paid), Google (["Hide sponsored results"][g-hide] in 2025) | There are none, and no place for one. | | missing | | | |
| I21 | If ever: by the words alone, labelled, apart from ranking | [Brave][b-ads], [Google][g-hide] | The ranking code has no input an advertiser could reach. | | missing | | | |
| I22 | Alerts when personal data appears | [Google][g-you] | | `no`: needs a watch over the whole web. | no | | | |

## 6. The page itself

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| U01 | The field stays and can be changed | all three | The field is on top with the full words; changing and Enter searches again in the same tab. | Users report Bing [losing the words][mu-bar]. | missing | | | |
| U02 | Nothing moves | Bing [jumps][mu-jump] (users) | After the first frame no result changes its place, whatever arrives; measured as layout shift 0. | | missing | | | |
| U03 | First results at once | Brave: [20 to 35% faster][b-new] than before | The first frame has results of VANTA's index. | | missing | | | |
| U04 | Keys | Google not confirmed; Brave none found, [asked for][bu-keys] | `/` the field, `j` `k` or ↓ ↑ the results, Enter open, Ctrl+Enter new tab, `x` select, `c` compare, `h` hide, `w` why, `?` the list; letters never act while writing. | | missing | | | |
| U05 | Tab order | [Google][g-acc] (links to jump) | The first Tab stop is "To the results", then filters, results, the side card. | | missing | | | |
| U06 | Screen readers | [Google][g-acc] | Results are a list with headings; "12 results" and a correction are announced once; late groups aren't. | | missing | | | |
| U07 | Open links here or in a new tab | [Brave][b-cook] (`olnt`, off), [Google][g-set] | One setting, off at first; the middle button and Ctrl always open a new tab. | | missing | | | |
| U08 | Light, dark, as the system | [Brave][b-cook], [Google][g-set] | Follows VANTA's theme. | No own setting. | missing | | | |
| U09 | Right to left | not documented | On an Arabic page everything is mirrored except addresses, numbers, code and players; each title takes its own direction. | | missing | | | |
| U10 | Back | Bing [goes to the top][mu-jump] (users) | Back from a result has the same place, filters, selection and opened questions, without a new request. | | missing | | | |
| U11 | The address is the search | not confirmed | Opening a copied `vanta://search/` address gives the same words, view, filters, page and lens. | Opens only in VANTA. | missing | | | |
| U12 | Visited | not confirmed | Visited results are marked by more than colour. | From VANTA's history; not in private windows. | missing | | | |
| U13 | Open beside, compare | none found | A result opens beside the results; two to four selected ones open side by side. | | missing | | | |
| U14 | Save a search or a result | [Bing][m-coll] (collections) | A search can be kept in a Space and opens with its filters. | | missing | | | |
| U15 | Large type and 400% zoom | not confirmed | At 400% there is one column, nothing is cut off and nothing scrolls sideways. | | missing | | | |
| U16 | Less movement, high contrast | not confirmed | With the Windows setting nothing moves; in high contrast every state is visible. | | missing | | | |
| U17 | Nothing found | not confirmed | Says which sources were asked, what filters are on, offers to drop them, and another engine by name. | | missing | | | |
| U18 | A source is slow or away | not confirmed | Results of the others stay; the page names the one that failed; no endless waiting sign. | | missing | | | |
| U19 | The same words elsewhere | Brave had links to others (not confirmed) | At the end: the words in an engine of one's choice, named as another site. | Only on a click. | missing | | | |
| U20 | Things on the front page: pictures, news, points | Bing | | `no`: the new tab is VANTA's own. | no | | | |
| U21 | All settings in one place | [Brave][b-set] | One page; every setting works at once; "Reset" for all. | | missing | | | |

## Brave's release notes, as far as they could be seen

From summaries of [the notes][b-new] and [the posts][b-cat]; the page itself couldn't be opened, so this isn't complete and "back to the beginning" is not done.

| When | What | Row |
|---|---|---|
| June 2022 | Goggles; discussions; local results without storing the address ([post][b-year]) | P50, D33, N04 |
| March 2023 | First short AI answers ([post][b-sum]) | A01 |
| April 2023 | All web results from its own index ([post][b-ind]) | I13 |
| August 2023 | Own image and video search ([post][b-img]) | D61, D64 |
| January and August 2024 | Programming answers, then one "Answer with AI" ([post][b-cl]) | N37, A01 |
| November 2024 | Follow-up questions ([post][b-chat]) | A06 |
| January 2025 | Rerank ([post][b-rr-blog]) | P40 |
| September 2025 | Ask Brave, deep research ([post][b-ask]) | A05, A07 |
| By the end of 2026, days not seen | Maps view; same-named places; what shops sell; cards for more subjects, fewer in wrong places; sunrise and sunset; faster pages; new ranking; better pictures and SafeSearch; addresses without AI, safe, and for schools | N01–N13, N20–N33, U03, D14–D16, D61, D57, D58 |
| December 2026 | Boards ([post][b-boards]) | A20–A31 |

## The twenty that matter most for finding an answer quickly

The order is a judgement, not a measurement. The fixed questions will show whether it is right.

1. **First results at once (U03).** An empty page is time in which nothing else on this list can help.
2. **Ranking: the site itself, the document for the error, the near, the fresh (D14–D16).** The measure is whether one of the first three solves it.
3. **Enough real coverage (D20, I13).** No ranking helps when the page isn't known. This is VANTA's weakest point.
4. **Nothing moves (U02).** A result that moves under the pointer costs a wrong click and a way back.
5. **Suggestions without delay, honest about what Enter does (D01, D02, D08).** A page already known needs no search at all.
6. **Spelling with undo (D10–D13).** Saves a second search; without undo it costs one.
7. **Snippets with the found words, host and date (D20–D22).** People decide here whether to click at all.
8. **A direct answer in its source's words (D26).** The fastest answer needs no click, and the source shows whether to trust it.
9. **Sums, units, time and currency (N21–N24, N27).** Clear questions with one right answer, mostly without any network.
10. **Back is exactly as it was (U10).** Looking at three results is the normal case.
11. **Date filter that means it (D53).** Old results are of no use for prices, rules and software, and a filter that leaks doesn't help.
12. **Arabic forms and mixed words (D18, D19).** The same Arabic word is written in several ways, and one question often mixes both languages.
13. **Quotes, minus and `site:` that always hold (P01, P03, P08).** One exception and people stop trusting them.
14. **Places near, with hours (N01, N05, N06).** A list without distance and hours leaves the question open.
15. **Hide and raise sites (P40–P43).** One annoying site spoils every search until it is gone.
16. **`!` shortcuts (P30–P32).** When one knows where the answer is, the results page is the detour.
17. **Discussions (D33).** For "is it worth it" and "how did you fix it" the answer is in a thread.
18. **Keys (U04).** From question to page without the mouse.
19. **Open beside and compare (U13).** Two sources next to each other end a doubt faster than going to and fro. None was found in the three.
20. **Merged duplicates and several sites (D35, D36).** Ten different chances instead of three.

AI isn't among them: an answer with sources (A03) is only as good as what these find, and comes after them.

## Traps

| What people complain about | Where it was seen | VANTA instead |
|---|---|---|
| The AI answer fills the first screen | Google (several opinion pieces, [one of them][x-ap]); it [can't be switched off][g-aio] | Off. When on, a fixed small place, never above a clear direct answer. |
| AI comes back after it was switched off | Brave ([users][bu-reset]), Bing ([users][mu-ai]) | The setting is kept outside cookies, and a test restarts and looks (A02). |
| The page jumps to the top, or to a chat field | Bing ([users][mu-jump], [users][mu-jump2]) | No script ever scrolls the page except for a key or a click. |
| Panels fly out over the results | Bing ([users][mu-float]) | Nothing opens by hovering or scrolling. |
| Ads look like results | Google (press and opinion pieces; the [new grouping][x-sponsor] of 2025) | No ads. |
| Settings vanish with the cookies | Brave ([users][bu-reset]) | Settings belong to the browser. |
| The date filter shows undated or other pages | Google ([users][gu-tools]) | Unknown date means left out, and counted. |
| `-word` is ignored | Bing ([users][mu-not]) | VANTA checks every result again itself. |
| A correct rare name is "corrected" | Google ([users][gu-spell], [users][gu-hibachi]) | A word known to the index, the history or the bookmarks isn't corrected; in doubt only offered. |
| The order of views changes, the wanted one is under "More" | Google ([help][g-filters]; "Web" [moved][x-webmore]) | One fixed order, all visible. |
| Filters are lost on the way | No report was found; the owner asks for it | View, page, back and restart keep them; the address has them all. |
| Cards where nobody asked | Brave fixed it [itself][b-new] | A card needs clear words; each kind has tests for questions that must not show it. |
| Wrong place, guessed from the network | Google ([users][gu-place]) | Never guessed. The place is on the page and can be changed there. |
| Pictures in a restless layout | Brave ([users][bu-img2]) | Even rows, fixed heights, sizes known before loading. |
| Enter does something else than expected | Brave: Ask instead of Search ([users][bu-ask]) | Enter always searches. Ask has its own button. |
| A page that was removed still appears | Bing ([users][mu-removed]) | 404 and 410 remove at the next visit; "out of date" puts it first in line. |

## Still to be read

By a person in a browser, or from a computer whose network allows `search.brave.com`, `brave.com`, `support.google.com` and `support.microsoft.com`:

1. [Brave's settings][b-set]: all entries and their exact choices. Known so far: region, display language, SafeSearch, theme, units, links in a new tab,
   local results, place by hand, discussions, AI answers, usage counts, Google mixing, Rerank. Others are likely.
2. [Brave's release notes][b-new] in full, with days.
3. [Boards][b-boards]: undo, limits, what stays when the browser's data is cleared, phones, ending a share.
4. `!` at Brave: where it may stand, what an unknown one does, whether there are regional or own ones.
5. Filters for images and videos at Brave today.
6. Google: Verbatim, the choices of SafeSearch, "Did you mean", the order of news by date, keys.
7. Bing: links in a new tab, spelling, date filter for web results, labels on ads, which cards it has today (what was found is from 2009 to 2018).

A feature compared on paper isn't compared in use. That is done by people with the fixed questions in `search-tests/`, and hasn't been done.

[b-gs]: https://github.com/brave/goggles-quickstart/blob/main/getting-started.md
[b-qs]: https://github.com/brave/goggles-quickstart/blob/main/goggles/quickstart.goggle
[b-readme]: https://github.com/brave/goggles-quickstart/blob/main/README.md
[b-faq]: https://github.com/brave/goggles-quickstart/blob/main/faq.md
[b-over]: https://search.brave.com/help/index
[b-set]: https://search.brave.com/settings
[b-new]: https://brave.com/whats-new/search/
[b-cat]: https://brave.com/category/brave-search-news/
[b-boards]: https://brave.com/blog/ask-brave-boards/
[b-ask]: https://brave.com/blog/ask-brave/
[b-askpage]: https://search.brave.com/ask
[b-ai]: https://search.brave.com/help/ai
[b-share]: https://search.brave.com/help/sharing-conversations-with-ai
[b-ops]: https://search.brave.com/help/operators
[b-ops-api]: https://api-dashboard.search.brave.com/documentation/resources/search-operators
[b-bang]: https://search.brave.com/help/bangs
[b-bangs]: https://search.brave.com/bangs
[b-rr]: https://search.brave.com/help/rerank
[b-rr-blog]: https://brave.com/blog/search-rerank/
[b-gog-api]: https://api-dashboard.search.brave.com/documentation/resources/goggles
[b-llm]: https://api-dashboard.search.brave.com/api-reference/ai/llm_context/get
[b-suggest]: https://api-dashboard.search.brave.com/documentation/services/suggest
[b-news-api]: https://api-dashboard.search.brave.com/documentation/services/news-search
[b-web-api]: https://api-dashboard.search.brave.com/documentation/services/web-search
[b-web-get]: https://api-dashboard.search.brave.com/api-reference/web/search/get
[b-types]: https://api.search.brave.com/app/documentation/web-search/responses
[b-codes]: https://api.search.brave.com/app/documentation/image-search/codes
[b-codes2]: https://api-dashboard.search.brave.com/app/documentation/web-search/codes
[b-rich]: https://api-dashboard.search.brave.com/api-reference/web/rich_search
[b-place]: https://api-dashboard.search.brave.com/documentation/services/place-search
[b-snip]: https://search.brave.com/help/featured-snippets
[b-disc]: https://search.brave.com/help/discussions
[b-feedback]: https://search.brave.com/help/feedback
[b-safe]: https://search.brave.com/help/safesearch
[b-sub]: https://brave.com/blog/search-subdomains/
[b-img]: https://brave.com/blog/image-video-search/
[b-loc]: https://search.brave.com/help/anonymous-local-results
[b-cook]: https://search.brave.com/help/anonymous-cookies
[b-priv]: https://search.brave.com/help/privacy-policy
[b-metrics]: https://search.brave.com/help/usage-metrics
[b-ref]: https://search.brave.com/help/referrer
[b-wdp]: https://support.brave.app/hc/en-us/articles/36223995501709-What-is-the-Web-Discovery-Project-in-Brave
[b-search]: https://brave.com/search/
[b-contact]: https://search.brave.com/help/contact
[b-rtbf]: https://search.brave.com/help/brave-search-index-right-to-be-forgotten
[b-crawl]: https://search.brave.com/help/brave-search-crawler
[b-pow]: https://search.brave.com/help/pow-captcha
[b-prem]: https://search.brave.com/help/premium
[b-ads]: https://search.brave.com/help/ads
[b-year]: https://brave.com/blog/search-anniversary/
[b-sum]: https://brave.com/blog/ai-summarizer/
[b-ind]: https://brave.com/blog/search-independence/
[b-cl]: https://brave.com/blog/answer-with-ai/
[b-chat]: https://brave.com/blog/brave-search-chat-mode/
[bu-img]: https://community.brave.app/t/feature-request-allow-standard-image-previews-as-the-default-in-brave-desktop-image-search/663623
[bu-img2]: https://community.brave.app/t/brave-images-are-chaotic-dont-be-bing-structure-the-results/499954
[bu-bang]: https://community.brave.com/t/bangs-should-be-optional/262095/4
[bu-keys]: https://community.brave.app/t/allow-j-k-keys-to-move-through-search-results/644291
[bu-reset]: https://community.brave.app/t/brave-ai-setting-constantly-reactivates/652776
[bu-ask]: https://community.brave.app/t/how-to-restore-the-regular-search-button-in-the-search-bar-instead-of-the-ask-button/653807
[g-ops]: https://support.google.com/websearch/answer/2466433?hl=en
[g-adv]: https://support.google.com/websearch/answer/35890?hl=en
[g-filters]: https://support.google.com/websearch/answer/142143?hl=en
[g-auto]: https://support.google.com/websearch/answer/106230?hl=en
[g-safe]: https://support.google.com/websearch/answer/510?hl=en
[g-lock]: https://support.google.com/websearch/answer/186669?hl=en
[g-set]: https://support.google.com/websearch/answer/2539428?hl=en
[g-pref]: https://support.google.com/websearch/answer/16379181?hl=en
[g-pref-lang]: https://blog.google/products-and-platforms/products/search/preferred-sources-language-expansion/
[g-about]: https://support.google.com/websearch/answer/11127743?hl=en
[g-aio]: https://support.google.com/websearch/answer/14901683?hl=en
[g-aio-ar]: https://blog.google/intl/en-mena/product-updates/explore-get-answers/bringing-ai-overviews-to-mena-and-in-arabic-globally/
[g-aim]: https://support.google.com/websearch/answer/16011537?hl=en
[g-io]: https://blog.google/products-and-platforms/products/search/google-search-ai-mode-update/
[g-lens]: https://blog.google/products-and-platforms/devices/google-lens/google-lens-features/
[g-img]: https://support.google.com/websearch/answer/29508?hl=en
[g-vis]: https://developers.google.com/search/docs/appearance/visual-elements-gallery
[g-rich]: https://developers.google.com/search/docs/appearance/structured-data/search-gallery
[g-ev]: https://developers.google.com/search/docs/appearance/enriched-search-results
[g-webf]: https://searchengineland.com/google-adds-web-filter-to-only-show-text-based-links-in-google-search-results-440519
[g-hide]: https://blog.google/products/ads-commerce/google-search-sponsored-results-label/
[g-shop]: https://support.google.com/googleshopping/answer/9128904?hl=en-GB
[g-stock]: https://blog.google/products-and-platforms/products/shopping/search-on-2021-shopping/
[g-price]: https://support.google.com/faqs/answer/10675605?hl=en
[g-maps]: https://support.google.com/maps/answer/3092439?hl=en
[g-sv]: https://support.google.com/maps/answer/3093484?hl=en
[g-3d]: https://support.google.com/maps/answer/3273406
[g-loc]: https://support.google.com/websearch/answer/179386?hl=en
[g-tips]: https://support.google.com/websearch/answer/134479?hl=en
[g-calc]: https://support.google.com/websearch/answer/3284611?hl=en
[g-20]: https://blog.google/products-and-platforms/products/search/20-things-you-didnt-know-you-could-do-search/
[g-del]: https://support.google.com/websearch/answer/6096136?hl=en
[g-remove]: https://support.google.com/websearch/answer/9673730?hl=en
[g-you]: https://support.google.com/websearch/answer/12719076?hl=en
[g-refresh]: https://blog.google/feed/results-about-you-new-design/
[g-acc]: https://support.google.com/websearch/answer/181196?hl=en
[g-15]: https://blog.google/products-and-platforms/products/search/new-privacy-tool-search/
[gu-15]: https://support.google.com/websearch/thread/105565803/somehow-my-search-history-has-been-set-to-delete-my-search-history-every-15-minutes-how-can-i-remove?hl=en
[gu-trend]: https://support.google.com/websearch/thread/206615477/how-to-turn-off-trending-searches?hl=en
[gu-spell]: https://support.google.com/websearch/thread/284916536/strange-search-results-say-showing-results-for-when-there-was-no-typo?hl=en
[gu-hibachi]: https://support.google.com/business/thread/480346888
[gu-ten]: https://support.google.com/websearch/thread/291344437/my-results-per-page-have-suddenly-gone-from-100-to-10-on-google-and-there-seems-to-no-way-to-fix?hl=en
[gu-range]: https://support.google.com/websearch/thread/192708080/how-could-i-get-search-results-from-a-certain-year?hl=en
[gu-tools]: https://support.google.com/chrome/thread/456322902/the-tools-search-controls-don-t-refine-or-limit-search-results-as-requested?hl=en
[gu-region]: https://support.google.com/websearch/thread/25322493/how-to-make-google-search-use-worldwide-instead-of-my-local-ip-region?hl=en
[gu-place]: https://support.google.com/websearch/thread/316880434/google-showing-wrong-location?hl=en
[gu-ops]: https://support.google.com/websearch/thread/285402637/advanced-google-search-techniques-to-master?hl=en
[m-kw]: https://support.microsoft.com/en-us/bing/advanced-search-keywords
[m-opt]: https://support.microsoft.com/en-us/bing/advanced-search-options
[m-safe]: https://support.microsoft.com/en-us/bing/blocking-explicit-content-with-safesearch
[m-suggest]: https://support.microsoft.com/en-us/bing/turn-search-suggestions-off-or-on
[m-hist]: https://support.microsoft.com/en-us/bing/turn-search-history-off-or-on
[m-how]: https://support.microsoft.com/en-us/bing/how-bing-delivers-search-results
[m-pol]: https://www.bing.com/bingpolicies/archives
[m-cop]: https://blogs.bing.com/search/April-2025/Introducing-Copilot-Search-in-Bing
[m-img]: https://blogs.bing.com/search/June-2012/Bing-Image-Search-Updates-Roll-Out-Today
[m-img-api]: https://learn.microsoft.com/en-us/python/api/azure-cognitiveservices-search-imagesearch/azure.cognitiveservices.search.imagesearch.operations.imagesoperations?view=azure-python
[m-vid]: https://explore.microsoft.com/en-us/bing/features/video-search
[m-feat]: https://explore.microsoft.com/en-us/bing/features
[m-coll]: https://explore.microsoft.com/en-us/bing/features/collections
[m-creator]: https://www.microsoft.com/en-us/bing/features/bing-image-creator/
[m-shop]: https://blogs.bing.com/search/2021_04/New-product-comparison-features-on-Bing-Shopping
[m-shop2]: https://support.microsoft.com/en-us/edge/changes-to-shopping-in-edge
[m-maps]: https://learn.microsoft.com/en-us/bingmaps/getting-started/google-maps-to-bing-maps-migration-guide/key-features-in-bing-maps
[m-trans]: https://explore.microsoft.com/en-us/bing/features/translator
[m-flight]: https://blogs.bing.com/search/january-2018/This-month-on-Bing-flight-status-and-entertainment-sports-predictions
[mu-not]: https://learn.microsoft.com/en-us/answers/questions/5973013/exclude-a-term-from-bing-video-search
[mu-ai]: https://learn.microsoft.com/en-us/answers/questions/5511810/where-is-the-option-to-disable-copilot-on-bing-sea
[mu-jump]: https://answers.microsoft.com/en-us/microsoftedge/forum/all/edges-result-page-automaticly-switches-to-the-top/7962f5d1-6ae3-445c-8ac4-6d36d156f0f0
[mu-jump2]: https://answers.microsoft.com/en-us/bing/forum/all/why-is-my-bing-search-results-jumping-to-the/14345f51-78bf-46a9-91df-4138f99882db
[mu-float]: https://learn.microsoft.com/en-us/answers/questions/2390605/how-to-get-rid-of-related-searches-floating-bubble
[mu-bar]: https://learn.microsoft.com/en-us/answers/questions/2396490/bing-search-not-remaining-in-search-bar
[mu-removed]: https://learn.microsoft.com/en-us/answers/questions/5836961/how-to-remove-deleted-images-that-still-appear-in
[x-verb]: https://searchengineland.com/responding-to-complaints-google-adds-verbatim-search-results-101226
[x-ddg]: https://duckduckgo.com/duckduckgo-help-pages/features/bangs
[x-ddgnew]: https://duckduckgo.com/newbang
[x-kagi]: https://help.kagi.com/kagi/features/bangs.html
[x-ap]: https://www.androidpolice.com/im-finally-ditching-google-search-after-its-latest-ai-experiment/
[x-sponsor]: https://www.searchenginejournal.com/google-redesigns-how-search-ads-are-labeled/558173/
[x-webmore]: https://momenticmarketing.com/blog/verbatim-search-query-fan-out

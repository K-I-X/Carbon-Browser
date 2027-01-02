# What Brave Search, Google Search and Bing can do, and what VANTA Search does about it

From the first letter typed to the answer. Only the search engines, not their browsers. How VANTA Search works: [SEARCH.md](SEARCH.md).
Audited on 2 January 2027.

## How this was found out, and what that is worth

No results page of any search engine was opened, read or automated, and nothing was asked of any of them. What was read, on
2 January 2027, with a pause between the pages:

- **Brave:** the whole help (29 articles), the settings page, the release notes, the page on maps, the list of `!` shortcuts, the front page of Ask,
  18 posts from March 2021 to December 2026, and the Goggles guide on GitHub.
- **Google and Microsoft:** the help articles the tables link to.

How the links are marked:

- **No mark:** the page was read in full; of the [post of April 2024][b-cl] only the article, not all of the recorded talk in it.
- **(words)** means the labels and sentences which Brave sends along with its settings page for its whole site. They show that
  something exists there; not when it appears, where, or for whom.
- **(summary):** not opened, because the host isn't open from here. A web search tool returned a title and a written summary. It can be wrong or old.
- **(users):** reports in forums, not documentation, and not opened either.
- "Nothing in the help" means exactly that, not that the feature is missing there.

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
| D01 | Suggestions while typing | Google ([how][g-how]: real searches of others, by language, place, trend and one's own past), [Bing][m-suggest] (by popularity, history, place, [language][m-how]), Brave ([its service][b-suggest] (summary)) | Typing two letters lists at most eight rows, the first ones from this computer, without waiting for the network. | Suggestions from outside need a source that permits it. Brave's service needs a key. | partial | `vanta/src/search.rs`, `vanta/src/areas/address.rs` | `test_search.py::test_letters_typed_go_outside_only_when_allowed` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): eight rows at most, those of this computer first. How long that takes wasn't measured there |
| D02 | Suggestions name their kind | not confirmed for any | Each row says in words what it is: open tab, bookmark, history, site, sum, shortcut, web search. | | verified | `ui/src/address/List.tsx` | `test_search.py::test_letters_typed_go_outside_only_when_allowed` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): history and searches; the other kinds have the same words and weren't all looked at |
| D03 | Suggestions about a thing, with a picture and a few words | [Brave][b-suggest] (summary) ("rich": type, title, description, picture) | When a title in VANTA's index equals the text, its row also shows a few words about it. | At Brave only on some plans. | missing | | | |
| D04 | Trending searches before anything is typed | [Google][g-auto]; can be switched off | An empty field shows the person's own recent searches or nothing, never what others search for. | `no` for trends: distracting, and nobody asked. | no | | | |
| D05 | Suggestions can be switched off | [Google][g-auto] (trends, personal and related ones; nothing about the rest, which [users][gu-trend] can't switch off), [Bing][m-suggest] (one tick) | With "Suggestions from outside" off, typing sends no request at all; local rows still come. | Bing forgets the choice when cookies are cleared. VANTA keeps it in its settings. | verified | `vanta/src/search.rs` | `test_search.py::test_letters_typed_go_outside_only_when_allowed`, `test_search.py::test_a_ghost_window_leaves_nothing_of_a_search` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): nothing was asked while it was off, and never from a Ghost window |
| D06 | Report a suggestion | [Google][g-auto] ("Report this"; may stay all the same) | A local row can be deleted from the list with Shift+Delete and does not come back. | Nobody to report to; local rows are the person's. | missing | | | |
| D07 | Late suggestions are dropped | not confirmed for any | After the text changed, an answer to the older text never changes the list. | | missing | | | |
| D08 | The highlighted row stays put | not confirmed for any | When rows arrive late, the selected row keeps its place and Enter does what was visible when it was pressed. | | missing | | | |

### Understanding

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| D10 | Spelling corrected, with undo | Brave: "Showing results for … Search instead for …" ([words][b-set]); Google: the help only says that [spelling doesn't matter][g-tips], the same two lines were seen by [users][gu-spell]; Bing's help says nothing | `kuwiat weather` searches `kuwait weather`, says so above the results, and one click or Enter on "Search for kuwiat weather" gives the words as typed. | | verified | `vanta-search/src/spell.rs` | `run::tests::a_slip_is_corrected_and_the_way_back_is_open`, `test_search.py::test_the_page_says_what_it_did_with_the_words` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): `oters` showed the results for `otters` and said so. The way back was there; only the engine's own test takes it |
| D11 | Spelling offered, not applied | Brave: "Did you mean:" ([words][b-set]); Google and Bing: nothing in the help | When the corrected words are less certain, results stay those of the typed words and the correction is a link. | | untested | `vanta-search/src/spell.rs` | `spell::tests::what_may_be_meant_stays` | The engine does it in its test (sample); not seen on the page yet |
| D12 | Words are left alone when asked | Google: quotes, and [Verbatim][g-filters] among the search tools ("exact words or phrases"); Bing: [quotes and `+`][m-opt] also keep small words and signs it drops otherwise | Words in quotes, after `+`, or with "as typed" on are never corrected, stemmed or replaced. | | verified | `vanta-search/src/understand.rs` | `run::tests::a_slip_is_corrected_and_the_way_back_is_open`, `run::tests::every_filter_holds` | 2 January 2027, by its test (sample) |
| D13 | The choice "as typed" lasts | not confirmed for any | "As typed" stays on for changes of kind, filter and page, and ends with new words. | | missing | | | |
| D14 | The site itself first when its name is asked for | [Brave][b-new] ("better at predicting when you look for a specific website") | `kuwait airways` and `الخطوط الكويتية` have the airline's own site first. | Only for sites VANTA's sources know. | untested | `vanta-search/src/rank.rs` | `rank::tests::the_official_site_answers_its_name` | The engine does it in its test (sample); not seen on the page yet |
| D15 | Fresh results when the question asks for it | [Brave][b-new], [Bing][m-how], [Google][g-tips] ("published recently" as a reason) | `election results` ranks by date more than `photosynthesis` does, and the reason says "recent". | Only pages with a known date. | verified | `vanta-search/src/rank.rs` | `rank::tests::new_things_come_first_only_when_they_are_wanted` | 2 January 2027, by its test (sample) |
| D16 | The country is understood from the words | [Brave][b-new], [Google][g-tips] | `مطاعم حولي` and `restaurants hawally` put places in Kuwait first even with the region set to everywhere. | | verified | `vanta-search/src/places.rs` | `run::tests::arabic_and_english_find_each_other` | 2 January 2027, by its test (sample) |
| D17 | Meaning, not only the same words | [Bing][m-how] (synonyms, abbreviations), [Google][g-tips] (jogging finds running) | `كراج` also finds `ورشة سيارات`, ranked below exact matches. | A small list of word groups, not a model. | verified | `vanta-search/src/names.rs` | `run::tests::arabic_and_english_find_each_other`, `names::tests::a_name_leads_to_its_other_spellings` | 2 January 2027, by its test (sample); 47 groups of words and 130 names |
| D18 | Arabic forms | not documented by any | `الكويت`, `كويت`, `اَلْكُوَيْت` and `الكويـت` find the same pages, and the exact form ranks first. | | verified | `vanta-search/src/words.rs` | `run::tests::arabic_and_english_find_each_other`, `words::tests::arabic_is_one_however_it_is_written` | 2 January 2027, by its test (sample) |
| D19 | Mixed Arabic and English | not documented by any | `شروط visa kuwait` finds pages in both languages. | | verified | `vanta-search/src/look.rs` | `run::tests::arabic_and_english_find_each_other` | 2 January 2027, by its test (sample) |

### Results

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| D20 | Web results | all three ([Brave][b-over], [Google][g-vis] (summary), [Bing][m-how]) | Each result has the site's name and address, title, snippet with the found words marked, and nothing that is an ad. | Coverage is VANTA's index plus the sources switched on. Not the whole web. | verified | `vanta/src/search.rs`, `ui/src/search/Result.tsx` | `test_search.py::test_words_in_the_address_bar_find_something` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources) |
| D21 | Site icon, name and address on each result | [Google][g-vis] (summary) ("attribution") | The real host is always visible; a name given by the page never replaces it. | Icons only from this computer or the source, never fetched from the site before a visit. | missing | | | |
| D22 | Date on a result | [Brave][b-web-api] (summary) (`age`) | A date is shown only when the page or source gives one; otherwise there is none. | | verified | `ui/src/search/Result.tsx` | `test_search.py::test_words_in_the_address_bar_find_something` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): the index's pages have their date, Wikipedia's has none |
| D23 | Inner links under a site's own result | [Google][g-vis] (summary) (sitelinks) | When the site itself was asked for, up to six pages of it from the index stand under it. | Sites in VANTA's index only. | missing | | | |
| D24 | Longer and richer descriptions | [Brave][b-snip]; its descriptions are [partly written by a model][b-ai]; up to five extra excerpts in [its service][b-web-api] (summary); rich results at [Google][g-rich] (summary) | A result can be opened up in place to show more passages with the found words. Passages are the page's own words, never written by a model. | Passages exist only for VANTA's index and sources that send them. | missing | | | |
| D25 | Details by type: rating, price, author, recipe, film, book, question, software | [Brave][b-types] (summary), [Google][g-rich] (summary) | Details that the page itself states in its structured data are one line under the snippet, and never guessed. | | missing | | | |
| D26 | Featured snippet | [Brave][b-snip] (places, lists, direct answers), Google not confirmed in detail | A passage answering the question stands first, word for word, with the answer itself marked in it, and with its page and date; if the passage isn't clear there is none. | | untested | `vanta-search/src/answer.rs` | `answer::tests::a_sentence_answers_only_when_it_really_does` | The engine does it in its test (sample); not seen on the page yet |
| D27 | Card about a person, place or thing | [Brave][b-types] (summary) (infobox), Google (knowledge panel, named in [its help][g-aio]) | A clear subject gets one card with name, a few words, a picture, facts and its source. | Open data such as Wikidata. | untested | `vanta-search/src/answer.rs` | `run::tests::the_index_alone_answers` | The engine does it in its test (sample); not seen on the page yet |
| D28 | Questions others ask, with answers | [Google][g-vis] (summary), [Bing][m-how], Brave ("People also ask", [words][b-set]) | Each question opens in place to an answer quoted from a linked page; opening one adds no new ones. | Real pages only, so often fewer than four. | untested | `vanta-search/src/answer.rs` | `answer::tests::questions_come_from_headings_that_ask` | The engine does it in its test (sample); not seen on the page yet |
| D29 | Related searches | [Google][g-ops], [Bing][m-how], Brave ("Related queries", [words][b-set]) | Up to eight, at the end of the page, made from real titles and links between subjects. | | untested | `vanta-search/src/answer.rs` | `run::tests::names_passages_questions_and_the_other_language` | The engine does it in its test (sample); not seen on the page yet |
| D30 | Top stories | [Google][g-pref] (when the words are about news), [Brave][b-new] (25 languages and regions, new every 5 minutes), [Bing][m-how] | A question about something current shows up to four news results as one group, each with outlet and time. | Needs a news source. | missing | | | |
| D31 | Chosen favourite outlets | [Google][g-pref], all languages since its [expansion][g-pref-lang] (summary); also for its AI answers | A site the person ranks higher (P40) is also higher in news. | One mechanism, not two. | missing | | | |
| D32 | Pictures and videos inside web results | [Google][g-vis] (summary), [Brave][b-types] (summary) | A group stands where its place by rank is, keeps that place, and its heading opens that view. | | missing | | | |
| D33 | Discussions and forum threads | [Brave][b-disc] (Reddit and the Stack Exchange sites; shown when freshness, popularity, quality and fit say so), Google ([Forums filter][g-ops]) | Threads are a group on the web page when they help and a view of their own; each has forum, date and number of answers when known. | Reddit needs an agreement and a key. Stack Exchange is open with credit. | missing | | | |
| D34 | Discussions can be switched off | [Brave][b-set] (on unless switched off) | With it off the group never appears; the view stays. | | missing | | | |
| D35 | Duplicates merged | Google not confirmed | The same page from two sources is one result naming both. | | verified | `vanta-search/src/rank.rs` | `rank::tests::one_page_from_two_sources_is_one_result` | 2 January 2027, by its test (sample) |
| D36 | One site may not fill the page | not confirmed | At most two of the first ten are from one site, unless `site:` or the site's name was asked for. | | partial | `vanta-search/src/rank.rs` | `run::tests::no_site_fills_the_page` | A third result of a site stands there only when it is clearly better than all others, so it can happen |
| D37 | More results | [Brave][b-over] (pages; "Next", "Previous", [words][b-set]), [Google][g-acc] (endless scrolling that can be switched off) | Pages with numbers and "Next"; page 2 has no result of page 1; the page number is in the address. | No endless scrolling: the place would be lost. Brave's service stops after ten pages (not confirmed). | untested | `vanta-search/src/run.rs` | `run::tests::the_next_page_goes_on_where_the_last_one_ended` | The engine does it in its test (sample); not seen on the page yet |
| D38 | Number of results per page | Google: its help still [names the setting][g-filters], users report [ten and no choice][gu-ten] | Ten per page. | `no` setting until someone needs it. | no | | | |
| D39 | Say what you think of a result | [Brave][b-feedback]: for the whole page or one set of results, not for one result; each card has its own "… is wrong" ([words][b-set]); Google: [each result][g-tips], each [AI answer][g-aio] | "Good" or "Not good" on a single result or card, with an optional note, is kept on this computer and can be deleted. | Sent nowhere unless switched on, and there is nowhere yet. | missing | | | |
| D40 | About this result and its site | [Google][g-about] (what Wikipedia says, or a description written by a model; some regions) | The result's menu says who runs the site when open data knows it, since when it is in the index, and which source found it. | | missing | | | |
| D41 | Too few good results is said | [Google][g-good] (a notice above the results), Brave: "Not many great matches came back" ([words][b-set]) | When fewer than three results have all the words, one line above them says so and offers fewer words. | | partial | `vanta-search/src/run.rs` | `run::tests::every_filter_holds` | The engine says it in its test (sample) and the page has the line; it doesn't offer fewer words, and it wasn't seen on the page yet |
| D42 | Groups nobody wants go away | Brave: "Disable this feature", "These products are irrelevant" ([words][b-set]) | Every group and card (pictures, news, questions, discussions, products, weather …) has "Don't show this", with undo; it then stays away, and the settings list it. | Asked for in part 04 of the request. | missing | | | |
| D43 | Several outlets on one event are one group | in none of the help pages that were read | Reports of the same event stand together under one heading, newest first, with the number of outlets; a single report is no group. | Needs a news source. | missing | | | |

### Views and filters

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| D50 | Views: web, images, videos, news, maps, shopping, discussions | [Brave][b-askpage]: Ask, All, Images, News, Videos, Maps, Goggles (**no** view for shopping or discussions); [Google][g-ops]: Books, Forums, Images, Maps, News, Shopping, Short Videos, Videos, Web | The seven views keep one fixed order; changing view keeps the words, language, region and date. | Google's order changes with the question; VANTA's does not. | missing | | | |
| D51 | Only text links | [Google][g-aio] ("Web" filter: text links, no AI answer; chosen anew for each search) | One setting, "Plain results", shows links only, and stays on. | | missing | | | |
| D52 | Short videos, books | [Google][g-ops] | No view of their own. | `no`: short videos are entertainment; books can be found with the other views. | no | | | |
| D53 | Date | Brave: past day, week, month, year, own range ([words][b-set]); Google: [publish date][g-filters]; Bing: nothing in the help | Any time, 24 hours, 7 days, 31 days, a year, or two dates of one's own; only pages with a known date are kept, and the page says how many were left out. | Google's filter is reported to let undated pages through ([users][gu-tools]). | partial | `ui/src/search/Filters.tsx`, `vanta-search/src/run.rs` | `run::tests::every_filter_holds`, `test_search.py::test_words_in_the_address_bar_find_something` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): a year, kept when one comes back. The other spans and one's own dates weren't tried there |
| D54 | Region of the results | [Brave][b-set]: 38 countries and "All regions", and a warning that quality varies by country ([words][b-set]); Google: [place and region][g-tips]; [Bing][m-how] | The region can be changed on the page without opening settings; Kuwait is in it; "everywhere" exists. | **Kuwait isn't in Brave's list**, Saudi Arabia is. | missing | | | |
| D55 | Language of the results | Google: [one or several languages][g-lang], all together and not one by one; Brave: **no such setting**, only `lang:` | Results can be any language, Arabic, English or both. | | missing | | | |
| D56 | Language of the page | [Brave][b-set] (50, Arabic among them) | The page is fully English or fully Arabic, independent of the results' language. | | partial | `ui/src/search/words.ts` | `test_search.py::test_a_search_in_arabic` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): Arabic words bring a page that is Arabic and reads from the right. Setting a language by hand wasn't tried there |
| D57 | SafeSearch | [Brave][b-safe]: off, moderate (default: no adult pictures among web results, but the Images view **does** show them), strict; no AI answers for adult content below strict. [Google][g-safe]: filter, blur (default: pictures blurred, text stays), off. [Bing][m-safe]: strict, moderate (default: no pictures and videos, text stays), off | Off, moderate (default: no explicit pictures and videos in any view, text stays) and strict (nothing explicit, and nothing that can't be judged); the state is readable on the page, and so is the number of results it hid. | Each source must be asked with the same level; one that has no such switch is left out at strict. Google may ask for an account or proof of age, by country. | missing | | | |
| D58 | SafeSearch fixed by an administrator | By network name: [Brave][b-safe] (`forcesafe`), [Google][g-lock], [Bing][m-safe]; [Brave's own addresses][b-sub] lock AI off, strict, or both; Google [shows a lock and who set it][g-safe] | With the Windows policy set, the level can't be changed in VANTA and the page says who set it. | Needs the program to read the policy (registry). The network tricks of the three don't apply: VANTA has no server to redirect. | missing | | | |
| D59 | AI fixed off by an administrator | [Brave][b-sub]: two addresses (no AI; for schools), where the setting has no effect | With the policy set, no AI control appears at all. | Same. | missing | | | |
| D60 | Filters show and can be cleared | [Google][g-filters] ("Clear"); Brave: "Clear filter to show all search results" ([words][b-set]) | Each active filter is a word on the page with its own ✕; "Clear" removes all filters and keeps the words. | | missing | | | |
| D61 | Images: size, colour, type, licence, file type, shape | Brave: small, medium, large, wallpaper; square, tall, wide; colour, black and white, transparent, single colours; photo, clip art, animated; five licences ([words][b-set]). Google: [size, colour, type, time, usage rights][g-filters] ([two kinds][g-img]). Bing: [the same five licences][m-lic], more [filters][m-img] (summary) and [its service][m-img-api] (summary) | Each filter changes the results; a filter no active source can answer is not offered. | Brave's post of 2023 [announced them][b-img]. All three say: check the licence at the source. | missing | | | |
| D62 | Images: people in them | [Bing][m-img] (summary) (faces) | | `no`: needs face detection, and helps little. | no | | | |
| D63 | Image preview beside the grid | Brave (side panel, [users][bu-img]) | A picture opens beside the grid with arrows to the next, its page, size, author and licence; Esc returns to the same picture in the grid. | | missing | | | |
| D64 | Videos: length, date, quality, captions, source | Brave: under 5, 5 to 20, over 20 minutes; 360p to 1080p ([words][b-set]); Google: [length, time, quality, captions, source][g-filters]; [Bing][m-vid] (summary) (under 4, 4 to 20, over 20 minutes; quality; date; source) | Length, date and source filter the list; quality and captions only when a source knows them. | | missing | | | |
| D65 | Video preview on hover | Bing not confirmed | | `no`: moves, makes noise and asks the video site before a click. | no | | | |
| D66 | News by date and outlet | [Brave][b-news-api] (summary) (date); order by date: in none of the help pages | News can be ordered by relevance or newest first, and limited to one outlet. | | missing | | | |
| D67 | Shopping: price, category, brand, sale, in stock nearby | [Google][g-shop], [stock][g-stock] (summary), [Bing][m-shop] (summary) | Real offers with price, currency, shop and the time the price was seen; filter by price and shop. | No open source of offers for Kuwait is known. Without one the view says so and offers the search elsewhere. At Google payment may [change order and grouping][g-shop] of offers marked "Sponsored". | missing | | | |
| D68 | Price history, price alerts | [Google][g-price] (low, typical, high, 30-day low; United States only); at Microsoft it is now [part of the browser's assistant][m-shop2], not of Bing | The view says it has no price history, or shows nothing about it. | Needs a licensed price history. `blocked` until there is one. | missing | | | |
| D69 | Coupons, cashback, reward points | [Bing][m-how] (coupons), [Edge][m-shop2] | | `no`: selling, not finding. | no | | | |
| D70 | Products a local shop has | [Brave][b-maps] | Under a place, only products its own page or a source lists, with the date. | No open data in Kuwait known. | missing | | | |
| D71 | Chapters of a video | [Google][g-vid] ("Key Moments", by the maker or found by Google) | Chapters that the page states stand under the video and open it at that time. | Only from structured data; nothing is guessed. | missing | | | |
| D72 | Kinds of news: opinion, analysis, fact check, satire | [Bing][m-news] (ten labels, from the publisher or a scan) | A label stands only when the page itself states it. | | missing | | | |
| D73 | Speaking instead of typing | [Google][g-tips], Brave ("Start voice input", [words][b-set]) | | `no`: Windows writes speech into the field (Win+H). | no | | | |

## 2. Power tools

### Operators

What the three document, and what VANTA accepts. Names work in any case; `AND`, `OR` and `NOT` only in capitals ([Bing][m-opt] requires it for
`OR` and `NOT`; Brave's examples have them). No space after the colon ([Google][g-ops], [Bing][m-kw]). They may stand anywhere ([Brave][b-ops], which
calls them "experimental").

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| P01 | `"exact words"` | all ([Brave][b-ops], [Google][g-ops], [Bing][m-opt]) | Only pages with these words in this order; also with “ ” and « »; a missing end quote means to the end. | Sources that can't do it are checked again by VANTA on title and snippet. | verified | `vanta-search/src/understand.rs` | `understand::tests::words_and_operators`, `run::tests::every_filter_holds`, `run::tests::what_is_in_quotes_is_checked_again_for_sources` | 2 January 2027, by its test (sample) |
| P02 | `+word` | [Brave][b-ops] (in title or text), [Bing][m-opt] (also keeps words it would drop); Google dropped it ([press][x-verb] (summary)) | Only pages with exactly this word. | | verified | `vanta-search/src/understand.rs` | `understand::tests::words_and_operators` | 2 January 2027, by its test (sample) |
| P03 | `-word` | all | No page with this word in title, address or text; `-"two words"` and `-site:x` work; the minus inside `e-mail` does not count. | Users report that Bing [doesn't always obey][mu-not]. | verified | `vanta-search/src/understand.rs` | `understand::tests::words_and_operators`, `run::tests::every_filter_holds` | 2 January 2027, by its test (sample) |
| P04 | `AND` | [Brave][b-ops] (also between operators: `loc:gb AND lang:en`), [Bing][m-opt] (also `&`) | `a AND b` has only pages with both; a plain space prefers them but may show pages with one. | At Bing every space is an AND. | verified | `vanta-search/src/understand.rs` | `understand::tests::words_and_operators`, `run::tests::every_filter_holds` | 2 January 2027, by its test (sample) |
| P05 | `OR` | [Brave][b-ops], [Bing][m-opt] (also the bar); not in Google's help | `a OR b` has pages with either; the bar is accepted as `OR`. | Google not confirmed. | verified | `vanta-search/src/understand.rs` | `understand::tests::words_and_operators` | 2 January 2027, by its test (sample) |
| P06 | `NOT` | [Brave][b-ops] (also before an operator: `NOT site:brave.com`), [Bing][m-opt] | The same as `-`. | | verified | `vanta-search/src/understand.rs` | `understand::tests::words_and_operators`, `understand::tests::filters` | 2 January 2027, by its test (sample) |
| P07 | Brackets and precedence | [Bing][m-opt]: brackets, quotes, then `NOT` `-` `+`, then `AND`, then `OR` | `a OR b c` is `(a OR b) c`; `a OR (b c)` needs its brackets; an unclosed bracket is closed at the end. | Bing joins the words first, VANTA the `OR`: who types `cafe OR restaurant salmiya` means both in Salmiya. | verified | `vanta-search/src/understand.rs` | `understand::tests::words_and_operators` | 2 January 2027, by its test (sample) |
| P08 | `site:` | all; [Bing][m-kw] down to two folders | This domain and everything under it; an ending like `site:gov.kw` works; `site:x.com/docs` limits the path; two with `OR` work. | | verified | `vanta-search/src/understand.rs` | `understand::tests::filters`, `run::tests::every_filter_holds` | 2 January 2027, by its test (sample) |
| P09 | `filetype:` and `ext:` | [Brave][b-ops] both, [Google][g-ops] `filetype:`, [Bing][m-kw] both | Both mean the same: the document's type, by what the source says or the address ends in. | | verified | `vanta-search/src/understand.rs` | `understand::tests::filters` | 2 January 2027, by its test (sample) |
| P10 | `intitle:` | [Brave][b-ops], [Bing][m-kw] (one word each), Google ([users][gu-ops], not in its help) | One word or a phrase in quotes, in the title. | | verified | `vanta-search/src/understand.rs` | `understand::tests::words_and_operators`, `run::tests::every_filter_holds` | 2 January 2027, by its test (sample) |
| P11 | `inbody:` | [Brave][b-ops] (also a phrase in quotes), [Bing][m-kw] (one word) | In the text, not in the title only. | External sources send no full text; then the snippet decides and the page says so. | partial | `vanta-search/src/understand.rs` | `understand::tests::words_and_operators` | VANTA's own index keeps to it. Of an external result only title and snippet are known, and the page doesn't say so |
| P12 | `inpage:` | [Brave][b-ops] (also a phrase in quotes) | In the title or the text. | | verified | `vanta-search/src/understand.rs` | `understand::tests::words_and_operators` | 2 January 2027, by its test (sample) |
| P13 | `lang:` `language:` | [Brave][b-ops] both, two letters (ISO 639-1); [Bing][m-kw] `language:` | `lang:ar` keeps Arabic pages and wins over the language filter. | | verified | `vanta-search/src/understand.rs` | `understand::tests::filters`, `run::tests::every_filter_holds` | 2 January 2027, by its test (sample) |
| P14 | `loc:` `location:` | [Brave][b-ops] both, two letters (ISO 3166-1); [Bing][m-kw] both | `loc:kw` keeps pages from Kuwait and wins over the region filter. | Brave accepts any country code here, though its settings have no Kuwait. | verified | `vanta-search/src/understand.rs` | `understand::tests::filters` | 2 January 2027, by its test (sample) |
| P15 | `before:` `after:` | [Google][g-ops] (by when the page was last changed) | `after:2024`, `after:2024-05`, `after:2024-05-01`, `after:2024/05/01`; `before:` that day, `after:` from that day on; both together are a range. | Other engines don't have it. | verified | `vanta-search/src/understand.rs` | `understand::tests::filters`, `time::tests::dates_and_clocks` | 2 January 2027, by its test (sample) |
| P16 | `contains:` `inanchor:` `ip:` `prefer:` `feed:` `hasfeed:` `url:` | [Bing][m-kw] | Searched as plain words, without an error. | `no`: links to files, link texts, servers and feeds are not in VANTA's index. | no | | | |
| P17 | `inurl:` `intext:` `*` | Google ([users][gu-ops]) | `inurl:` is a word in the address; `intext:` is `inbody:`; `*` inside quotes stands for one word. | Cheap to have, nobody documents them officially. | verified | `vanta-search/src/understand.rs` | `understand::tests::words_and_operators`, `run::tests::every_filter_holds` | 2 January 2027, by its test (sample) |
| P18 | What an operator did is visible | Brave names only those it did **not** use (P19); nobody shows what was understood | Each understood operator is a labelled word above the results that can be removed with one click. | | missing | | | |
| P19 | A wrong operator | Brave: "… were not applied" ([words][b-set]); [its service][b-web-get] (summary) can fall back to results without operators; Bing [ignores][m-opt] small `or` and `not` without a word | `lang:xx1` or `site:` without a value is searched as plain words, and the page says so. | | verified | `vanta-search/src/understand.rs` | `understand::tests::what_makes_no_sense_is_words_and_said` | 2 January 2027, by its test (sample) |
| P20 | Nothing found with operators | Brave: "Ignore operators" ([words][b-set]) | The page says nothing matches and offers the search without them; it never drops them silently. | | missing | | | |
| P21 | A form for all of it | [Google][g-ops] (Advanced Search, under "Tools"; its fields aren't described) | "Exact words", "without", "site", "file type" can be filled in by hand and write the same operators into the field. | | missing | | | |
| P22 | Very long searches | [Bing][m-opt]: only the first 10 words count | Up to 40 words and 1,000 letters are used; the page says when something was cut. | Each source has its own limit. | verified | `vanta-search/src/understand.rs` | `understand::tests::nothing_typed_can_break_it` | 2 January 2027, by its test (sample) |

### `!` shortcuts

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| P30 | `!w otters` goes to that site's search | [Brave][b-bang] (thousands; `!w`, `!r`, `!a`, `!x`) | Enter opens Wikipedia's own search for `otters`; no source of VANTA is asked. | https only. | missing | | | |
| P31 | Where it may stand | Brave only ever shows it in front; nothing about other places or unknown ones | As the first or the last word, in any case; elsewhere, in quotes or unknown it is a plain word (`css !important`). | | verified | `vanta-search/src/shortcuts.rs` | `shortcuts::tests::a_shortcut_is_taken_from_either_end_and_only_when_it_is_known` | 2 January 2027, by its test (sample) |
| P32 | It says where Enter leads | not confirmed for any | While typing, the first row reads "Search Wikipedia for otters" before Enter is pressed. | Going to another search engine is only ever an open, asked-for step. | missing | | | |
| P33 | Without words | not documented | `!w` alone opens the site's front page. | | verified | `vanta-search/src/shortcuts.rs` | `shortcuts::tests::the_usual_ones_work` | 2 January 2027, by its test (sample) |
| P34 | Searchable directory | [Brave][b-bangs] (12,474 with sign and name, can be searched; `!i` `!n` `!v` `!m` open its own views), [DuckDuckGo][x-ddg] (summary) | A page lists every shortcut by name, site and subject, and finds `yt` and `youtube`; `!i` `!n` `!v` `!m` open VANTA's own views. | The list is Kagi's public one (MIT licence), https addresses only. | partial | `vanta-search/src/shortcuts.rs` | `shortcuts::tests::the_directory_is_searched_by_name_title_and_site`, `shortcuts::tests::four_letters_open_vantas_own_views`, `page::tests::a_shortcut_leads_to_a_site_or_to_a_view` | In the service that runs on this computer, by its test (sample); the program doesn't ask the engine yet |
| P35 | One's own | Brave: none, neither in the help nor in the settings; [DuckDuckGo][x-ddgnew] (summary) by submission (`{{{s}}}`); [Kagi][x-kagi] (summary) own ones (`$1`, `$2`, the rest in `$N`) | Name, address with `%s` once, try, save; one's own wins over a built-in of the same name; delete brings the built-in back. | | partial | `vanta-search/src/mine.rs`, `vanta/src/search.rs` | `test_search.py::test_shortcuts_lead_to_other_sites_from_everywhere` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): one of one's own is kept and used. The form, and one that takes the place of a built-in one, weren't tried there |
| P36 | By country | Brave: [a sign for each language][b-bangs] (`!war` is Arabic Wikipedia); [DuckDuckGo][x-ddg] (summary) | `!w` opens Arabic Wikipedia when the page is Arabic. | Only where the site has it. | verified | `vanta-search/src/shortcuts.rs` | `shortcuts::tests::a_shortcut_is_taken_from_either_end_and_only_when_it_is_known` | 2 January 2027, by its test (sample); only for Wikipedia |
| P37 | Straight to the first result (`!` and a space) | [DuckDuckGo][x-ddg] (summary) | | `no`: opens a page nobody has seen. | no | | | |
| P38 | Also in the address bar | [Brave][b-bangs] (when it is the default engine) | The address bar, new tab, sidebar and Ctrl+K understand the same shortcuts. | In the Windows program, later. | verified | `vanta/src/search.rs` | `test_search.py::test_shortcuts_lead_to_other_sites_from_everywhere` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): the address bar, a new tab and the results page. The sidebar and Ctrl+K send the same message and weren't tried |
| P39 | Switch off | asked for by [users][bu-bang] | One setting; then `!w` is a word. | | missing | | | |

### Sites higher, lower, never

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| P40 | Raise a site | [Brave][b-rr] ("Raise"; a panel on the results page lists the sites of these results, [post][b-rr-blog]) | From the result's menu, `docs.rs` goes one or two steps higher in all later searches, and at once on this page. | Brave has one step; VANTA has -2 to 2. | partial | `vanta-search/src/rules.rs` | `run::tests::hidden_sites_weights_and_lenses`, `test_search.py::test_what_was_decided_about_searching_lasts` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): a site two steps higher stands first from the next search on, also after a restart; the line in the menu was not clicked. The page that is open doesn't change at once |
| P41 | Lower a site | not at Brave: [only raise and discard][b-rr] | The same, downwards; the site still appears. | | untested | `vanta-search/src/rules.rs` | `rank::tests::the_persons_weights_move_a_site` | The engine does it in its test (sample); not seen on the page yet |
| P42 | Never show a site | [Brave][b-rr] | It disappears at once from all views, with everything under it; the page says "1 hidden" and can show it once. | `site:` for a hidden site still finds it, and says it is hidden. | verified | `vanta-search/src/run.rs`, `ui/src/search/do.ts` | `run::tests::hidden_sites_weights_and_lenses`, `test_search.py::test_what_was_decided_about_searching_lasts`, `test_search.py::test_the_page_says_what_it_did_with_the_words` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): gone at once, still gone after a restart, and back for one search |
| P43 | Undo | [Brave][b-rr-blog] ("at any time") | Right after each change an "Undo" stands for ten seconds and with Ctrl+Z, and gives the earlier order exactly. | | partial | `ui/src/search/do.ts` | `test_search.py::test_what_was_decided_about_searching_lasts` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): Undo brought the site back to its place. Ctrl+Z and the ten seconds weren't tried |
| P44 | List and reset | [Brave][b-rr-blog] (cleared in the settings; two lists, [words][b-set]) | One page lists all sites with their weight, each can be changed, and "Reset all" asks once and can be undone. | | missing | | | |
| P45 | Kept safely | [Brave][b-cook]: in the cookies `goggles_boost` and `goggles_discard`; cleared cookies [lose settings][bu-reset] | Clearing browsing data keeps them unless they are ticked. | | missing | | | |
| P46 | They aren't a mark of the person | Brave [warns][b-rr] that a rare set of rules could identify someone | Rules are applied on this computer and sent to no source. | | partial | `vanta-search/src/rules.rs` | `sources::tests` for Brave | True for all sources but one: Brave's API gets them as a Goggle when the person has switched it on with a key, because its terms forbid changing its order |
| P47 | Off for one search | Brave: only as a side effect, while a Goggle is used ([words][b-set]) | One click shows this search without one's own sites and lens, a second one brings them back; nothing saved changes. | `rules=0` in the address. | verified | `vanta-search/src/run.rs` | `run::tests::hidden_sites_weights_and_lenses`, `test_search.py::test_the_page_says_what_it_did_with_the_words` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources) |

### Lenses (Brave: Goggles)

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| P50 | A text of rules changes the order | [Brave][b-gs] | A lens with `$boost=3,site=docs.rs` puts docs.rs higher and marks it as moved. | Works on what the sources found; it can't bring pages nobody found. Brave [says the same][b-faq]. | verified | `vanta-search/src/rules.rs` | `run::tests::hidden_sites_weights_and_lenses` | 2 January 2027, by its test (sample) |
| P51 | One rule per line; empty lines and `!` lines are skipped | [Brave][b-qs] | The same. | | verified | `vanta-search/src/rules.rs` | `rules::tests::faults_are_named_with_their_line` | 2 January 2027, by its test (sample) |
| P52 | Plain text is a part of the address | [Brave][b-qs] | `/r/rust/` matches every address containing it; without an action it raises. | | verified | `vanta-search/src/rules.rs` | `rules::tests::patterns_as_the_goggles_guide_explains_them` | 2 January 2027, by its test (sample) |
| P53 | `*` | [Brave][b-qs]: zero or more characters, at most 2 in a rule | The same. | | verified | `vanta-search/src/rules.rs` | `rules::tests::patterns_as_the_goggles_guide_explains_them` | 2 January 2027, by its test (sample) |
| P54 | `^` | [Brave][b-qs]: one character that is not a letter, digit, `_`, `.`, `%` or `-`, or the end; at most 2 | The same; `/foo.js^` matches `/foo.js?x=1` and not `/foo.jsx`. | | verified | `vanta-search/src/rules.rs` | `rules::tests::patterns_as_the_goggles_guide_explains_them` | 2 January 2027, by its test (sample) |
| P55 | the bar at the start or end | [Brave][b-qs] | Start or end of the address; both at once mean the whole address. | | verified | `vanta-search/src/rules.rs` | `rules::tests::patterns_as_the_goggles_guide_explains_them` | 2 January 2027, by its test (sample) |
| P56 | `$site=` | [Brave][b-qs]; their Rust example uses `site=rs` for a whole ending | The domain and what is under it; alone or after a pattern. | That it covers subdomains is read from the example, not stated. | verified | `vanta-search/src/rules.rs` | `rules::tests::actions_sites_and_conflicts` | 2 January 2027, by its test (sample) |
| P57 | `$boost` `$boost=1…10` | [Brave][b-qs] | The same; without a number it is 1. | | verified | `vanta-search/src/rules.rs` | `rules::tests::actions_sites_and_conflicts` | 2 January 2027, by its test (sample) |
| P58 | `$downrank` `$downrank=1…10` | [Brave][b-qs] | The same. | | verified | `vanta-search/src/rules.rs` | `rules::tests::actions_sites_and_conflicts` | 2 January 2027, by its test (sample) |
| P59 | `$discard` | [Brave][b-gs] | The result isn't shown. | | verified | `vanta-search/src/rules.rs` | `rules::tests::actions_sites_and_conflicts` | 2 January 2027, by its test (sample) |
| P60 | `$discard`, `$boost`, `$downrank` alone | [Brave][b-gs]; its pages also say "Raises all other results" and "Lowers all other results" ([words][b-set]) | Applies to everything no other rule matches; other rules win over it. | | verified | `vanta-search/src/rules.rs` | `rules::tests::actions_sites_and_conflicts` | 2 January 2027, by its test (sample) |
| P61 | `$intitle` `$indescription` `$incontent` `$inurl` | [Brave][b-qs]: announced "in the future", `$inurl` is the default | `$intitle` and `$indescription` look in title and snippet; `$incontent` is refused with a sentence. | Brave had not built them when that text was written. | verified | `vanta-search/src/rules.rs` | `rules::tests::actions_sites_and_conflicts`, `rules::tests::faults_are_named_with_their_line` | 2 January 2027, by its test (sample) |
| P62 | Two rules on one result | [Brave][b-gs]: discard, then boost (higher first), then downrank (lower first) | Exactly this order; one rule decides, they never add up. | Brave's [service page][b-gog-api] (summary) says higher first for both. VANTA follows the guide that was read. | verified | `vanta-search/src/rules.rs` | `rules::tests::actions_sites_and_conflicts` | 2 January 2027, by its test (sample) |
| P63 | Head of the file | [Brave][b-gs]: `name`, `description`, `public`, `author` needed; `homepage`, `issues`, `transferred_to`, `avatar` (a hex colour), `license` optional; not public means: only who has the address sees it ([words][b-set]) | `name` is needed, the rest is read when there; unknown heads are comments. | `transferred_to` is shown as a link and never followed by itself. | verified | `vanta-search/src/rules.rs` | `rules::tests::faults_are_named_with_their_line` | 2 January 2027, by its test (sample) |
| P64 | Limits | [Brave][b-gs]: 2 MB, 100,000 rules, 500 characters a rule | The same; more is refused with the line and the reason. | | verified | `vanta-search/src/rules.rs` | `rules::tests::faults_are_named_with_their_line` | 2 January 2027, by its test (sample) |
| P65 | A mistake in a rule | [Brave][b-qs]: submitting fails, with feedback; named are: too many rules, too many wildcards, an option twice, `$site` without a value or with a wrong character, a missing head, wrong encoding ([words][b-set]) | The lens can't be saved; every wrong line is named with its number and what is wrong. | | verified | `vanta-search/src/rules.rs` | `rules::tests::faults_are_named_with_their_line` | 2 January 2027, by its test (sample) |
| P66 | Make and edit | Brave: a file on [GitHub, Gist or GitLab][b-gog], [no editor][b-faq] | An editor on the page: add a rule by form or as text, both show the same rules. | | missing | | | |
| P67 | Try before saving | Brave: change, submit, look again | The results on the screen move while editing; "Cancel" gives the old order back exactly. | | untested | `vanta-search/src/run.rs` | `run::tests::hidden_sites_weights_and_lenses` | The engine does it in its test (sample); not seen on the page yet |
| P68 | Import and export | Brave: the file is the lens | A `.goggle` or text file can be opened and saved; out and in again gives the same bytes. | Brave's own examples work, as far as their licence allows using them. | missing | | | |
| P69 | From an address | [Brave][b-gs]: an https address of a file | Opening an https address shows name, author and number of rules first; nothing is used before a yes. | 2 MB, ten seconds, text only. | partial | `vanta/src/areas/search.rs`, `vanta-search/src/mine.rs` | `mine::tests::a_fetched_lens_stays_one_however_often_it_is_fetched`, `test_search.py::test_a_lens_from_an_address` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): https only, two million letters at most, and what isn't a lens is refused. It is kept and offered at once, without the question before |
| P70 | Discover | [Brave][b-gs]: public ones, search, popular ones with "Applied to … queries per day" ([words][b-set]) | A list comes with VANTA and can be searched. | A community list needs a server somebody runs. Until then files and addresses. Popularity isn't shown, because nobody counts it. | missing | | | |
| P71 | Follow | [Brave][b-gog]: kept in the browser | A followed lens is checked for changes when asked; changes are shown before they are used. | | missing | | | |
| P72 | Use one for a search | Brave: one at a time on the page, up to three in [its service][b-gog-api] (summary); it also works on answers ([words][b-set]) | One lens or none is chosen next to the filters and is in the address; it ends with a new search unless pinned. | | missing | | | |
| P73 | It also works on news, videos, discussions | [Brave][b-qs] | The same. | | missing | | | |
| P74 | Why it moved | [Brave][b-gs] explains results a rule changed; its page on a Goggle counts "… boosted, … hidden, … downranked" ([words][b-set]) | "Moved up by 'Rust programming', rule 12: …"; the lens says how many results on this page it moved and hid. | | untested | `vanta-search/src/run.rs` | `run::tests::hidden_sites_weights_and_lenses` | The engine does it in its test (sample); not seen on the page yet |
| P75 | Lens and one's own sites together | Brave: one's own sites are **off** while a Goggle is used ([words][b-set]) | "Never" by the person wins over every lens; otherwise the lens decides first, then the person's weight is added. | | verified | `vanta-search/src/run.rs` | `run::tests::hidden_sites_weights_and_lenses` | 2 January 2027, by its test (sample) |
| P76 | Share | [Brave][b-gs]: a link with the address of the file | The lens's file or address can be copied. | | missing | | | |
| P77 | Delete | Brave: delete the file, then submit again | One click, with undo. | | missing | | | |
| P78 | Change someone else's | [Brave][b-rr-blog] ("copy-and-modify") | "Copy and edit" makes a lens of one's own that names the one it came from; the original stays followed. | | missing | | | |
| P79 | Back to unfiltered results | Brave: "Clear Goggle", "See global results" ([words][b-set]) | The ✕ on the lens shows at once the order without it; the same place on the page stays in view. | With P47. | missing | | | |
| P80 | Why this result stands here | [Google][g-tips] ("Your search & this result": your words or related ones are in it, other sites link to it with them, language, region, near you, recent) | The menu lists up to five reasons with their weight; they add up to the order that is shown. | | partial | `vanta-search/src/run.rs`, `ui/src/search/Why.tsx` | `run::tests::hidden_sites_weights_and_lenses`, `test_search.py::test_the_page_says_what_it_did_with_the_words` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources). Only the five strongest reasons are listed, so they add up to most of the order, not all |

## 3. AI and research

All of it is off until asked for, and comes with Ask and Boards, later. Each row needs a model: the person's own key, a local model or a
service somebody hosts. Ordinary search may not wait for any of it.

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| A01 | Short answer above results | [Brave][b-ai] (on by default, [one switch][b-set]), [Google][g-aio] (also [in Arabic][g-aio-ar] (summary)), [Bing][m-how] | With it on, a place of fixed height is kept; results are readable first and do not move when the answer comes. | | missing | | | |
| A02 | Off really means off | [Brave][b-sub] (setting; separate address), [Google][g-aio] ("cannot be turned off"; only the "Web" filter avoids it), Bing (only partly, [users][mu-ai]) | Off is the default, survives restarts and clearing data, and then no AI request is ever made. | | missing | | | |
| A03 | Every sentence has its source | [Bing][m-cop] (summary) (links on whole sentences), Google (links) | Each sentence links to the page it is from, and to the passage; a sentence without one isn't shown. | | missing | | | |
| A04 | It admits not knowing | [Google][g-aim]: only links when it isn't sure enough | With too little in the sources it says so instead of answering. | | missing | | | |
| A05 | Ask mode | [Brave][b-ask], [Google][g-aim] (also in Kuwait and in Arabic), [Bing][m-cop] (summary) | A conversation at its own address, opened by a button or `??` at the end. | `??` is Brave's, in the address bar ([post][b-ask]). | missing | | | |
| A06 | Follow-up questions | all three | A follow-up knows what came before; suggested ones are only offered. | | missing | | | |
| A07 | Deep research | [Brave][b-ask] (dozens of searches, thousands of pages; shows its steps, [words][b-set]), Google ([hundreds of searches][g-io] (summary)) | Shows its plan, steps and pages read, can be stopped, and ends in a text with sources. | Cost and limits of the model and sources are shown first. | missing | | | |
| A08 | Questions about a picture | Brave ([page][b-askpage]: gif, jpeg, png, webp), [Google][g-aim] (one or several; dropped or pasted too) | "Add a picture" is a visible button; dropping and pasting work too. Before the first one is sent, the page says to whom it goes. | Needs a model that sees. | missing | | | |
| A09 | Questions about a file | [Google][g-aim] (PDF, other files, the address of a page), Brave ("Add document", [words][b-set]) | The same for PDF and text. | | missing | | | |
| A10 | Search with a picture | [Google Lens][g-lens] (summary), [Bing][m-visual] (drop, paste, address, camera; the pictures may be used to improve Bing) | With a licensed index: a dropped picture finds the same and similar ones. Until then the field refuses pictures with a sentence. | Needs such an index and its key. `blocked`. | missing | | | |
| A11 | Cards in answers: videos, news, products, places | [Brave][b-ask] | Only things the ordinary sources returned, with their source. | | missing | | | |
| A12 | Voice, camera, live talk | [Google][g-aim] | | `no` for now: not search. | no | | | |
| A13 | Making pictures | [Bing][m-creator] (summary) | | `no`: not search. | no | | | |
| A14 | Delete a conversation | [Google][g-aim]; Brave: by itself [after 24 hours without use][b-share]; deleting one by hand isn't described | One or all, at once, from this computer. | What a provider keeps is its own matter and is said. | missing | | | |
| A15 | Share a conversation | Brave ([help][b-share]: kept up to 7 days; anyone with the link can read it) | Only by a deliberate step that shows exactly what will be shared. | A link needs a host. Without one: export as a file. | missing | | | |
| A16 | Conversations stay private | [Brave][b-priv]: kept encrypted on its servers, the key on the device; the model runs at another company that keeps nothing | Kept in VANTA's own storage; private windows keep none. | | missing | | | |
| A17 | How long conversations stay | Brave: always 24 hours without use, or a chat that isn't kept at all ([words][b-set]); Google: [by time, by hand][g-del] | A setting: not at all, 24 hours, 30 days, until deleted. Each conversation says when it ends. | What a provider keeps is named beside it. | missing | | | |
| A18 | One's own sites count for answers too | [Brave][b-rr-blog] (partly; the page says whether, [words][b-set]) | A site that is never shown is never a source of an answer; the answer names the lens that was on. | | missing | | | |
| A20 | Board beside the chat | [Brave][b-boards] (trips, dinners, moves) | A document beside the conversation that both can change. | | missing | | | |
| A21 | A question before the plan | [Brave][b-boards]: one tap, own words or skip; later it suggests next steps and waits | The same; never more than three. | | missing | | | |
| A22 | Send a passage, list or table to the board | [Brave][b-boards]; the chat says what changed on the board | The selection arrives in the board with its sources. | | missing | | | |
| A23 | `/` menu: headings, lists, tables, checklists | [Brave][b-boards], with "Ask AI" in the same menu | The same, by keyboard too. | | missing | | | |
| A24 | Move, copy, delete blocks and sections | [Brave][b-boards] | By dragging and with Alt+↑ and Alt+↓. | | missing | | | |
| A25 | Place cards and pins on a map | [Brave][b-boards] | Each place in the board is a pin; choosing one shows the other. | Map data: see N03. | missing | | | |
| A26 | Changes wait for a yes | [Brave][b-boards]: when one change touches other parts it offers "Update" or "Dismiss" | The same; the change is shown before it is made. | | missing | | | |
| A27 | Versions | [Brave][b-boards]: each change says what and who, back to any | The same, and going back is itself a version. | | missing | | | |
| A28 | Undo and redo | [Brave][b-boards]; "Undo this and the 3 newer changes" ([words][b-set]) | Ctrl+Z and Ctrl+Y for text, blocks and accepted changes alike. | | missing | | | |
| A29 | Saved locally | [Brave][b-boards]: in the browser it was made in, nowhere else ([words][b-set]) | A crash loses at most the last two seconds. | What stays at Brave when browser data is cleared isn't said. | missing | | | |
| A30 | Encrypted read-only link | [Brave][b-boards]: updates when published; Brave can't read it; ends 24 hours after the last update ([words][b-set]) | The file is encrypted before it leaves, with an established, reviewed library and nothing of our own; the key is only in the link after `#`. | Needs a host. `blocked` until there is one; until then an encrypted file. | missing | | | |
| A31 | A copy of one's own | [Brave][b-boards]: not connected to the original | The same. | | missing | | | |
| A32 | Stop sharing | Brave: "Stop sharing"; deleting the board also ends it ([words][b-set]) | One click; afterwards the link leads nowhere. | With A30. | missing | | | |
| A33 | Search without AI | [Brave][b-sub] | With the model away, every test of the other chapters still passes. | | missing | | | |
| A34 | Delete a board | [Brave][b-boards]: cannot be recovered | One click, with undo for ten seconds and thirty days in the history. Deleting also ends a shared link. | | missing | | | |
| A35 | Take a board along | Brave: copy as Markdown, a table as CSV ([words][b-set]) | A board can be saved as Markdown and as a page, a table as CSV. | Works without any host. | missing | | | |
| A36 | Write in the board, or ask at that spot | [Brave][b-boards] | A click into any block writes there; "Ask" in the `/` menu changes only that block, after a yes. | | missing | | | |

## 4. Near and now

A card is shown only when the words clearly ask for it. Brave [says][b-new] it cut cards in wrong places by about 80%: they are a known
nuisance. Each card names its source, the time the data is from, and what is missing.

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| N01 | Places with the same name | [Brave][b-maps] (Paris in France or Texas) | `salmiya` and `paris texas` go to the right one; for a doubtful name the others are one click away. | | missing | | | |
| N02 | Full addresses and quarters | [Brave][b-maps] (addresses, quarters, towns) | An Arabic and an English address in Kuwait with area, block and street give the same place. | Kuwait's open address data is thin; then the street or block, and it says so. | missing | | | |
| N03 | Map view | [Brave][b-maps], [Google][g-maps], [Bing][m-how] | Places as a list and as pins that belong together; the map can be moved and searched again there. | OpenStreetMap data with credit. Its public tile server is not for programs: tiles need a provider or a file of one's own. | missing | | | |
| N04 | One's own place | Brave: by network address, **on by default** ([settings][b-set], [help][b-loc]), by the device or by hand; the place is cut to [three decimals][b-cook], about 100 m; Google [always estimates an area][g-loc] of more than 3 km² | Off until asked for; a town can be typed instead; the network address is never used to guess. | | missing | | | |
| N05 | The page says which place it used | [Google][g-loc] (at the foot: from the device, one's places, past activity or the internet address), Brave (the same kinds, [words][b-set]) | "Near Salmiya" stands on the page and can be changed there. | | missing | | | |
| N16 | How exact, and who gets it | [Google][g-loc] explains area and exact place | Before the first use the page says: the town, the quarter, or the exact point, and names each source that receives it. Sent is at most two decimals, about 1 km. | Asked for in part 07 of the request. | missing | | | |
| N06 | Details of a business: hours, phone, site, rating, photos | [Brave][b-place-post]: address, hours, phone, e-mail, time zone, rating, prices, kitchen, photos, from about 200 million places; Google ([filters][g-filters]) | Each detail only when the source has it; "open now" only from hours that were read, in the place's own time. | Ratings and photos need a licensed source. | missing | | | |
| N07 | Filter places: open now, rating, price | [Google][g-filters]: visited, rating, kitchen, price, hours | "Open now" and kind of place. | Rating and price only with a source. | missing | | | |
| N08 | Nearest and best-known first | Not in the help pages that were read | For `pharmacy` near Salmiya the order follows name, distance, then how complete the entry is. | | missing | | | |
| N09 | 3D buildings | [Brave][b-maps], [Google][g-3d] (while driving, and the globe) | Where OpenStreetMap has heights, when tilted. | Few heights in Kuwait. Needs vector tiles. | missing | | | |
| N10 | Terrain | [Brave][b-maps], [Google][g-maps] (with contour lines and heights) | Shading from open height data. | | missing | | | |
| N11 | Transit stops and lines | [Brave][b-maps], [Google][g-maps] (lines, and the next departures at a stop) | Stops from OpenStreetMap; no times. | No open timetable for Kuwait is known. | missing | | | |
| N12 | Road signs | [Brave][b-maps] | Only where a source with a fitting licence has them. | Mapillary has them; needs a free account and token. | missing | | | |
| N13 | Street photos | [Brave][b-maps], [Google][g-sv] (also from earlier years), [Bing][m-maps] (summary) (not everywhere) | The same. | The same. | missing | | | |
| N14 | Traffic, aerial pictures, cycling, air, fires | [Google][g-maps], [Bing][m-maps] (summary) | | `no` for now: no open live data. | no | | | |
| N15 | Directions | Google, Bing (not confirmed here) | A link that opens the route in a map service of the person's choice. | Routing of one's own: a server. | missing | | | |
| N20 | Weather, with sunrise and sunset | [Brave][b-new] (also warnings and averages, [words][b-set]), [Google][g-tips] | `weather kuwait` and `طقس الكويت`: now, hours, seven days, sunrise and sunset, in the chosen units. | | missing | | | |
| N21 | Sums | Brave ([words][b-set]), [Google][g-calc] (also graphs and geometry) | `15% of 80` and `٣ + ٤` are worked out here while typing and can be copied. | `vanta-core` can do it; not joined yet. | missing | | | |
| N22 | Units | [Google][g-calc] (also dunams and troy ounces), Brave ([older page][b-codes2] (summary)) | `5 ft in cm` is worked out here; `10 miles` offers the other system. | | missing | | | |
| N23 | Metric or imperial | [Brave][b-cook] (imperial unless changed) | Follows the region at first, one setting after. | | missing | | | |
| N24 | Time there, time zones | Brave: "… is 3 hours ahead of …", worded from a pattern ([words][b-set]); not in the help of the others | `time in tokyo` is worked out here. | | missing | | | |
| N25 | What a word means | [Brave][b-new] (Wordnik, [its service][b-rich] (summary)), [Google][g-tips] (`define`) | `define ephemeral` and `معنى كلمة`: meaning, kind of word, source. | Wiktionary, CC BY-SA. Arabic entries are fewer. | missing | | | |
| N26 | Translation | [Brave][b-new], [Bing][m-trans] (summary) | `translate good morning to arabic`. | A service that permits it, or Ask. None without a key is known to allow it. | missing | | | |
| N27 | Currencies | [Brave][b-fin] (Fixer), [Google][g-calc] (Kuwaiti dinars too) | `100 usd to kwd` with the day of the rate. | Many free sources lack the dinar. Daily rates, not live. | missing | | | |
| N28 | Stocks | [Brave][b-fin] (FMP; may be late, nothing is checked), Google ([tips][g-20] (summary)) | Price, change, exchange, time, delay. | Needs a key. Boursa Kuwait needs a licence. | missing | | | |
| N29 | Crypto | [Brave][b-fin] (CoinGecko) | Price, change in 24 hours, time. | Credit and limits. | missing | | | |
| N30 | Sports | [Brave][b-new] names Formula 1 and basketball; tables, line-ups and live events for more, cricket among them ([words][b-set]); seven sports from two providers in [its service][b-rich] (summary); [Google][g-tips] (not in all regions) | Next, running and last match, table, with the time of the data. | Live scores need a key; free data is late. | missing | | | |
| N31 | Elections | [Brave][b-new]: United States and Spain, with share counted, "provisional", the source and the time, and how to vote ([words][b-set]) | Date and official source; numbers only from the official body, with the time and the share counted. | No common source. Otherwise ordinary results. | missing | | | |
| N32 | Events | [Brave][b-new], [Google][g-ev] (summary) (coming ones only; name, date and place needed) | Coming events that a page states in its structured data, soonest first. | Only pages that were read. | missing | | | |
| N33 | Recipes | [Brave][b-new], [Google][g-ev] (summary) | Time, portions and ingredients that the page states; the steps are read there. | | missing | | | |
| N34 | Films, books, music | [Brave][b-types] (summary) | In the card about a thing (D27). | | missing | | | |
| N35 | Flights, parcels | Brave: [flights, with a link that pays Brave][b-int], parcels ([words][b-set]); [Google][g-20] (summary) (parcels), [Bing][m-flight] (summary) | A parcel number of a known form offers that carrier's own page and is sent to no source; a flight number searches as words. | Flight state needs a paid key. | missing | | | |
| N36 | Hotels, jobs, flights to buy | [Google][g-rich] (summary) (jobs), [Brave][b-int] (hotels, by partners) | | `no`: markets, not answers; web results find them. | no | | | |
| N37 | Programming help | Brave had CodeLLM, since August 2024 part of its answers ([post][b-code]) | An error message in quotes finds documentation and questions with an accepted answer, code shown as code. | Stack Exchange, with credit. | missing | | | |
| N38 | Small tools: colour codes, dice, timers | [Google][g-calc] (colour codes), Brave (timer, stopwatch, [words][b-set]) | `#1e90ff` shows the colour and its values. | The others are left out: toys. | missing | | | |
| N39 | Translate or read a word in Arabic script | not documented | Card labels and numbers follow the page's language; codes, prices and addresses keep their direction. | | missing | | | |
| N40 | Balance of a crypto address | Brave ([words][b-set]) | | `no`: it would tell a service which address one cares about. | no | | | |
| N41 | Source and time on every card | Brave: election cards have both ([words][b-set]), prices "may be delayed" ([help][b-fin]) | No card is drawn without the name of its source and the time of its data; older than its kind allows, it says "old" or stays away. | Each kind has its own limit: minutes for prices, hours for weather, none for definitions. | missing | | | |

## 5. Privacy and the index

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| I01 | No account needed | [Brave][b-priv]; Google and Bing work without, with more when signed in | There is no account. | | missing | | | |
| I02 | Nobody builds a profile | Brave: [no][b-priv]; [Google][g-pers] (interests, age, home, past places; can be switched off) and [Bing][m-how] do | The same words, settings and place give the same order, whatever was searched before. | | missing | | | |
| I03 | What is stored about a search | Brave [says][b-priv] it keeps the words, system, country, language and day, without the person | VANTA has no server, so nothing. What each source gets is listed in its entry (`sees`). | A hosted service would have to state its own. | missing | | | |
| I04 | The words don't leak to the visited page | Brave sends only its origin since 2022 ([help][b-ref]) | A site opened from results gets no referrer at all. | | missing | | | |
| I05 | Results aren't counted by a redirect | Brave since November 2026 and Google: links on the page [lead through a redirect][b-goto] against robots; a copied link can expire. Brave built it so that it doesn't learn which one was clicked | A result's link is the real address; copying it gives exactly that. | | missing | | | |
| I06 | Pictures don't tell sites who searches | Brave serves them [from its own address][b-rtbf] | Small pictures come only from the source that was asked anyway. | | missing | | | |
| I07 | Search history: see, delete, switch off | [Google][g-del] (one by one, by date, by service, by itself), [Bing][m-hist] (off, one, all); the [last 15 minutes][g-15] (summary) | Searches are in VANTA's history, can be deleted one by one or by time, and can be off. | | missing | | | |
| I08 | Private windows | not a matter of the engine | After closing one, no file of VANTA's holds a word that was searched in it. | | missing | | | |
| I09 | Settings without an account | Brave keeps them in cookies: `safesearch`, `country`, `units`, `theme`, `useLocation`, `geoloc`, `goggles_discard` and more ([list][b-cook]) | In VANTA's own settings; clearing cookies changes none. | | missing | | | |
| I10 | Counting use | [Brave][b-metrics]: counts only (visits, searches, their mean length, system), **on** unless switched off | Off unless switched on. | Nowhere to send it yet, so no switch is shown. | missing | | | |
| I11 | Helping the index with visited pages | [Brave][b-wdpost]: opt-in; an address is only sent when many people were there | Nothing about visited pages ever leaves the computer. | Helping needs a server and careful anonymity. Not before there is one; then opt-in. | missing | | | |
| I12 | Results from another engine mixed in | Brave: [Google][b-fall], opt-in, only in its own browser; mixed there, and **sent back to Brave** | A second source is used only when results are thin and only after it was switched on; before that the page says what it covers, costs and receives. Its name is on each of its results. | Authorised services only. | missing | | | |
| I13 | How much is one's own | Brave: a measure for everybody and for oneself (87% at the start and [92% a year later][b-year], [all web results since April 2023][b-ind]) | The page says how many of these results came from VANTA's index and how many from whom. | Never a claim about the whole web. | missing | | | |
| I14 | How fresh and how big | Brave: about 12 billion pages in [June 2022][b-faq], over 35 billion in [September 2025][b-ask] | Number of pages, languages, and the day of the newest, on the page about the index. | | missing | | | |
| I15 | Ask for a page to be read again | [Brave][b-contact], Google ([post][g-refresh] (summary)) | A result can be marked "out of date"; the index builder reads marked pages first. | On this computer only until somebody hosts the index. | missing | | | |
| I16 | Removal | [Brave][b-rtbf] (names, reasons, address, up to 30 days; [copyright][b-dmca] apart), [Google][g-remove], [Bing][m-pol] (summary) | How to ask is written on the page about the index; the builder keeps a list of addresses never to take again. | Needs an address to write to, from the owner. | missing | | | |
| I17 | Pages that are gone or say no | [Brave][b-contact]: 404, 410 and `noindex` remove. Since 30 December 2026 `robots.txt` keeps its robot [from reading][b-crawl]; the front page's address may still be shown | 404, 410, `noindex` and `robots.txt` all remove the page at the next visit. | Stricter than Brave: no address of a page that says no. | missing | | | |
| I18 | The crawler says what it is | Brave's [does since 30 December 2026][b-crawl] (`BraveSearchBot`); [before, it didn't][b-old] | A user agent that says it is automated and follows robots.txt. | Without the product's name, by the owner's rule. | missing | | | |
| I19 | Protection against robots | [Brave][b-priv] (addresses kept for seconds; a [calculation][b-pow] in the background instead of pictures) | `vanta-index serve` limits requests for each address and keeps no list of them. | Only for the hosted service. | missing | | | |
| I20 | No ads | [Brave][b-prem] (paid, only in its own browser), Google (["Hide sponsored results"][g-hide] (summary) in 2025) | There are none, and no place for one. | | missing | | | |
| I21 | If ever: by the words alone, labelled, apart from ranking | [Brave][b-ads] (by the words, the country and the kind of device, [post][b-psa]), [Google][g-hide] (summary); at [Bing][m-ad] also age, sex and visited sites | The ranking code has no input an advertiser could reach. | | missing | | | |
| I22 | Alerts when personal data appears | [Google][g-you] | | `no`: needs a watch over the whole web. | no | | | |
| I23 | Pages whose text may not go to AI | [Brave][b-crawl]: `Content-Usage: ai-use=n` in robots.txt keeps a page in web results and out of AI answers; Google and Bing have or plan the same | `vanta-index` keeps that line with the page; the page can be found, but its text is never given to a model. | The line is a draft of the IETF and may change. | missing | | | |

## 6. The page itself

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| U01 | The field stays and can be changed | all three | The field is on top with the full words; changing and Enter searches again in the same tab. | Users report Bing [losing the words][mu-bar]. | missing | | | |
| U02 | Nothing moves | Bing [jumps][mu-jump] (users) | After the first frame no result changes its place, whatever arrives; measured as layout shift 0. | | missing | | | |
| U03 | First results at once | Brave: [20 to 35% faster][b-new] than before | The first frame has results of VANTA's index. | | missing | | | |
| U04 | Keys | [Google][g-acc] and [Bing][m-access]: only Tab and Enter; Brave: none, [asked for][bu-keys] | `/` the field, `j` `k` or ↓ ↑ the results, Enter open, Ctrl+Enter new tab, `x` select, `c` compare, `h` hide, `w` why, `?` the list; letters never act while writing. | | missing | | | |
| U05 | Tab order | [Google][g-acc], [Bing][m-access] ("Skip to content") | The first Tab stop is "To the results", then filters, results, the side card. | | missing | | | |
| U06 | Screen readers | [Google][g-acc] (headings of three levels), [Bing][m-access] (landmarks and headings) | Results are a list with headings; "12 results" and a correction are announced once; late groups aren't. | | missing | | | |
| U07 | Open links here or in a new tab | [Brave][b-set] (off), [Google][g-set] (pictures always in a new tab); Bing: nothing in the help | One setting, off at first; the middle button and Ctrl always open a new tab. | | missing | | | |
| U08 | Light, dark, as the system | [Brave][b-set], [Google][g-set], [Bing][m-access] | Follows VANTA's theme, which is chosen in VANTA's settings; the page has a link there. | No own setting. | missing | | | |
| U09 | Right to left | not documented | On an Arabic page everything is mirrored except addresses, numbers, code and players; each title takes its own direction. | | missing | | | |
| U10 | Back | Google [adds results][g-ops] after coming back; Bing [goes to the top][mu-jump] (users) | Back from a result has the same place, filters, selection and opened questions, without a new request. | | missing | | | |
| U11 | The address is the search | not confirmed | Opening a copied `vanta://search/` address gives the same words, view, filters, page and lens. | Opens only in VANTA. | missing | | | |
| U12 | Visited | not confirmed | Visited results are marked by more than colour. | From VANTA's history; not in private windows. | missing | | | |
| U13 | Open beside, compare | none found | A result opens beside the results; two to four selected ones open side by side. | | missing | | | |
| U14 | Save a search or a result | [Bing][m-save] (pictures, videos, places, offers; without an account lost with the cookies), [Google][g-save] (with an account) | A search can be kept in a Space and opens with its filters. | | missing | | | |
| U15 | Large type and 400% zoom | not confirmed | At 400% there is one column, nothing is cut off and nothing scrolls sideways. | | missing | | | |
| U16 | Less movement, high contrast | not confirmed | With the Windows setting nothing moves; in high contrast every state is visible. | | missing | | | |
| U17 | Nothing found | Brave: "Find elsewhere" ([words][b-set]) | Says which sources were asked, what filters are on, offers to drop them, and another engine by name. | | missing | | | |
| U18 | A source is slow or away | not confirmed | Results of the others stay; the page names the one that failed; no endless waiting sign. | | missing | | | |
| U19 | The same words elsewhere | Brave had links to Google and Bing for [pictures and videos][b-img] in 2023 | At the end: the words in an engine of one's choice, named as another site. | Only on a click. | missing | | | |
| U20 | Things on the front page: pictures, news, points | Bing | | `no`: the new tab is VANTA's own. | no | | | |
| U21 | All settings in one place | [Brave][b-set]: page language, region, theme, SafeSearch, AI answers, new tab, units, local results, discussions, usage counts; nothing else is on that page | One page; every setting works at once; "Reset" for all. | | missing | | | |
| U22 | It is a page like any other | all three, by being web pages | Back, Forward, find in page, zoom and printing work as everywhere; the print has all results with their addresses and no controls. | | missing | | | |
| U23 | One search everywhere | not comparable | The same words give the same results from the address bar, the new tab, the sidebar and selected text. | Needs the Windows program. | verified | `vanta/src/search.rs`, `vanta/src/app/book.rs` | `test_search.py::test_shortcuts_lead_to_other_sites_from_everywhere`, `test_search.py::test_words_in_the_address_bar_find_something` | 2 January 2027, in the built Windows program (sample: a small index and a local site in place of the sources): the address bar, a new tab, the results page and words chosen on a page. The sidebar sends the same message and wasn't tried |

## Brave's release notes, from the first entry

[The notes][b-new] have ten entries and **no dates**, and older ones aren't kept there. Days are from [the posts][b-cat], which go back to the beginning.

| When | What | Row |
|---|---|---|
| 3 March 2021 | The engine is bought ([post][b-start]) | |
| 22 June 2021 | Open to everybody, with a measure of its independence ([post][b-beta]) | I13 |
| 19 October 2021 | Default in its own browser; helping the index, opt-in ([post][b-wdpost]) | I11 |
| 20 April 2022 | Discussions ([post][b-disc-post]) | D33 |
| 22 June 2022 | Goggles ([post][b-year]) | P50 |
| 15 July 2022 | Visited sites learn only the engine's address ([help][b-ref]) | I04 |
| 1 December 2022 | Ads, and a paid version without ([post][b-psa]) | I20 |
| 2 March 2023 | First short AI answers ([post][b-sum]) | A01 |
| 27 April 2023 | All web results from its own index ([post][b-ind]) | I13 |
| 3 August 2023 | Own image and video search ([post][b-img]) | D61, D64 |
| 10 January 2024 | Programming answers; on 23 August 2024 merged into the others ([post][b-code]) | N37 |
| 17 April 2024 | "Answer with AI" ([post][b-cl]) | A01 |
| 21 November 2024 | Follow-up questions ([post][b-chat]) | A06 |
| 23 January 2025 | Rerank ([post][b-rr-blog]) | P40 |
| 29 September 2025 | Ask Brave, deep research ([post][b-ask]) | A05, A07 |
| 11 November 2026 | Links on the page become redirects ([post][b-goto]) | I05 |
| 7 December 2026 | Addresses without AI, safe, and for schools ([post][b-sub]) | D58, D59 |
| 17 December 2026 | Boards ([post][b-boards]) | A20 to A36 |
| 30 December 2026 | A robot with a name, and rules for AI ([help][b-crawl]) | I17, I18, I23 |
| In the notes, without a date | Maps view ([entry][b-maps]); cards for more subjects, 80% fewer in wrong places; top stories; pages 20 to 35% faster; better ranking, pictures and SafeSearch; shorter and faster AI answers; captcha in the background; choice in Chrome; its service | N01 to N13, N20 to N33, D14 to D16, D30, D57, D61, U03, I19 |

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
| The AI answer fills the first screen | Google (several opinion pieces, [one of them][x-ap] (summary)); it ["cannot be turned off"][g-aio] | Off. When on, a fixed small place, never above a clear direct answer. |
| AI comes back after it was switched off | Brave ([users][bu-reset]), Bing ([users][mu-ai]) | The setting is kept outside cookies, and a test restarts and looks (A02). |
| The page jumps to the top, or to a chat field | Bing ([users][mu-jump], [users][mu-jump2]) | No script ever scrolls the page except for a key or a click. |
| Panels fly out over the results | Bing ([users][mu-float]) | Nothing opens by hovering or scrolling. |
| Ads look like results | Google (press and opinion pieces; the [new grouping][x-sponsor] (summary) of 2025) | No ads. |
| Settings vanish with the cookies | Brave ([users][bu-reset]) | Settings belong to the browser. |
| The date filter shows undated or other pages | Google ([users][gu-tools]) | Unknown date means left out, and counted. |
| `-word` is ignored | Bing ([users][mu-not]) | VANTA checks every result again itself. |
| A correct rare name is "corrected" | Google ([users][gu-spell], [users][gu-hibachi]) | A word known to the index, the history or the bookmarks isn't corrected; in doubt only offered. |
| The order of views changes, the wanted one is under "More" | Google ([help][g-filters]; "Web" [moved][x-webmore] (summary)) | One fixed order, all visible. |
| Filters are lost on the way | No report was found; the owner asks for it | View, page, back and restart keep them; the address has them all. |
| Cards where nobody asked | Brave fixed it [itself][b-new] | A card needs clear words; each kind has tests for questions that must not show it. |
| A copied link isn't the page's address, and may expire | Google and Brave, since autumn 2026 ([Brave's own post][b-goto] names it as a side effect) | The link is the real address (I05). |
| Coming back shows other results than before | Google [adds some][g-ops] after a visit | Exactly as it was (U10). |
| "Moderate" still shows adult pictures in the image view | Brave ([its help][b-safe]) | In no view (D57). |
| Counting and place by network address are on without asking | Brave ([settings][b-set]) | Both are off (I10, N04). |
| Wrong place, guessed from the network | Google ([users][gu-place]) | Never guessed. The place is on the page and can be changed there. |
| Pictures in a restless layout | Brave ([users][bu-img2]) | Even rows, fixed heights, sizes known before loading. |
| Enter does something else than expected | Brave: Ask instead of Search ([users][bu-ask]) | Enter always searches. Ask has its own button. |
| A page that was removed still appears | Bing ([users][mu-removed]) | 404 and 410 remove at the next visit; "out of date" puts it first in line. |

## 7. Proof

The checks that the request names itself (part 09). They need the built program; a recorded answer counts as "(sample)" only.

| Id | Feature | Who has it | VANTA does | Limits, and what is missing | State | Where | Test | Seen |
|---|---|---|---|---|---|---|---|---|
| T01 | The same questions, English and Arabic | Google, Bing, Brave, **by a person's hand** | For each fixed question is noted: solved by the first three, seconds to the page that helped, searches needed. | No program may read their results pages. Questions: `search-tests/`. | missing | | | |
| T02 | Exact words with a domain | P01, P08 | `"civil id" site:paci.gov.kw` has only pages of that site with these words. | | missing | | | |
| T03 | A `!` shortcut | P30, P32 | `!w otters` says where it goes, goes there, and no source of VANTA was asked. | | missing | | | |
| T04 | A hidden site after a restart | P42, P45 | Hidden, program closed and opened, cookies cleared: still hidden; undo brings it back. | | missing | | | |
| T05 | A lens that can be taken off | P72, P79 | With it the order changes and says why; without it the order is the one from before. | | missing | | | |
| T06 | Back from a place on the map | U10, N03 | Same map part, same chosen place, same filters. | | missing | | | |
| T07 | An answer against its sources | A03 | For ten questions a person opens every link and finds the sentence supported; the number that isn't is written down. | Needs a model. | missing | | | |
| T08 | A board | A20 to A36 | Made, changed, undone, closed, opened again: nothing is lost. | | missing | | | |
| T09 | A whole search without AI and without a place | A33, N04 | From typing to the page that helps; no request went to a model and none carried a place. | | missing | | | |
| T10 | Network away | U18 | With the cable out, VANTA's own index still answers, and the page says which sources didn't. | | missing | | | |
| T11 | Key missing | U18, I12 | A source without its key is off and says what it needs; nothing else changes. | | missing | | | |
| T12 | Live or sample | I13 | Every result in a report says which of the two it is. | | missing | | | |

### The request's nine parts and their rows

| Part | Rows |
|---|---|
| 01 Preferences and discovery | D01 to D13, D18, D19, D33, D34, D37, D42, D50 to D60, D67, N23, U07 to U09, U21, A01, A02 |
| 02 Operators and shortcuts | P01 to P22, P30 to P39 |
| 03 Personal and community ranking | P40 to P47, P50 to P80 |
| 04 Results that answer | D24 to D30, D33, D39, D42, D43, N20 to N34, N41, D67 |
| 05 AI and deep research | A01 to A18, A33 |
| 06 Boards | A20 to A36 |
| 07 Places and maps | N01 to N16, D70 |
| 08 Privacy and index | I01 to I23 |
| 09 Proof | T01 to T12 |

## Still to be read

1. **Hosts that aren't open from here,** known from summaries only: the documentation of Brave's service (`api-dashboard.search.brave.com`), its browser help
   (`support.brave.app`), `blog.google`, `developers.google.com`, `blogs.bing.com`, `explore.microsoft.com`, `learn.microsoft.com`, and all forum posts.
2. **What no page says:** where Brave accepts a `!` and what an unknown one does; what stays of Brave's boards when browser data is cleared; whether `loc:kw`
   finds anything at Brave; keys on a results page beyond Tab and Enter; the order of news by date; what Bing's date filter for web results offers.
3. **Google is changing its settings** for history and personal results; several of its articles say that they may not fit what one sees.
4. Bing's help has little on results: its cards, filters for videos and pictures are from posts of 2009 to 2018 and may be gone.

A feature compared on paper isn't compared in use. That is done by people with the fixed questions in `search-tests/`, and hasn't been done.

[b-gs]: https://github.com/brave/goggles-quickstart/blob/main/getting-started.md
[b-qs]: https://github.com/brave/goggles-quickstart/blob/main/goggles/quickstart.goggle
[b-faq]: https://github.com/brave/goggles-quickstart/blob/main/faq.md
[b-over]: https://search.brave.com/help
[b-set]: https://search.brave.com/settings
[b-new]: https://brave.com/whats-new/search/
[b-cat]: https://brave.com/category/brave-search-news/
[b-boards]: https://brave.com/blog/ask-brave-boards/
[b-ask]: https://brave.com/blog/ask-brave/
[b-askpage]: https://search.brave.com/ask
[b-ai]: https://search.brave.com/help/ai
[b-share]: https://search.brave.com/help/sharing-conversations-with-ai
[b-ops]: https://search.brave.com/help/operators
[b-bang]: https://search.brave.com/help/bangs
[b-bangs]: https://search.brave.com/bangs
[b-rr]: https://search.brave.com/help/rerank
[b-rr-blog]: https://brave.com/blog/search-rerank/
[b-gog-api]: https://api-dashboard.search.brave.com/documentation/resources/goggles
[b-suggest]: https://api-dashboard.search.brave.com/documentation/services/suggest
[b-news-api]: https://api-dashboard.search.brave.com/documentation/services/news-search
[b-web-api]: https://api-dashboard.search.brave.com/documentation/services/web-search
[b-web-get]: https://api-dashboard.search.brave.com/api-reference/web/search/get
[b-types]: https://api.search.brave.com/app/documentation/web-search/responses
[b-codes2]: https://api-dashboard.search.brave.com/app/documentation/web-search/codes
[b-rich]: https://api-dashboard.search.brave.com/api-reference/web/rich_search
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
[b-maps]: https://brave.com/whats-new/local-search-and-maps/
[b-gog]: https://search.brave.com/help/goggles
[b-fall]: https://search.brave.com/help/google-fallback
[b-fin]: https://search.brave.com/help/finance-disclaimer
[b-int]: https://search.brave.com/help/integrations
[b-dmca]: https://search.brave.com/help/copyright-dmca
[b-old]: https://search.brave.com/help/deprecated-v1-brave-search-crawler
[b-goto]: https://brave.com/blog/google-goto-anti-scraping/
[b-code]: https://brave.com/blog/codellm/
[b-place-post]: https://brave.com/blog/place-search-improved/
[b-psa]: https://brave.com/blog/private-search-ads/
[b-wdpost]: https://brave.com/blog/search-and-web-discovery/
[b-disc-post]: https://brave.com/blog/discussions-in-brave-search/
[b-beta]: https://brave.com/blog/brave-search-beta/
[b-start]: https://brave.com/blog/brave-search/
[bu-img]: https://community.brave.app/t/feature-request-allow-standard-image-previews-as-the-default-in-brave-desktop-image-search/663623
[bu-img2]: https://community.brave.app/t/brave-images-are-chaotic-dont-be-bing-structure-the-results/499954
[bu-bang]: https://community.brave.com/t/bangs-should-be-optional/262095/4
[bu-keys]: https://community.brave.app/t/allow-j-k-keys-to-move-through-search-results/644291
[bu-reset]: https://community.brave.app/t/brave-ai-setting-constantly-reactivates/652776
[bu-ask]: https://community.brave.app/t/how-to-restore-the-regular-search-button-in-the-search-bar-instead-of-the-ask-button/653807
[g-ops]: https://support.google.com/websearch/answer/2466433?hl=en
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
[g-del]: https://support.google.com/accounts/answer/465?hl=en
[g-remove]: https://support.google.com/websearch/answer/9673730?hl=en
[g-you]: https://support.google.com/websearch/answer/12719076?hl=en
[g-refresh]: https://blog.google/feed/results-about-you-new-design/
[g-acc]: https://support.google.com/websearch/answer/181196?hl=en
[g-15]: https://blog.google/products-and-platforms/products/search/new-privacy-tool-search/
[g-how]: https://support.google.com/websearch/answer/7368877?hl=en
[g-lang]: https://support.google.com/websearch/answer/13485060?hl=en
[g-vid]: https://support.google.com/websearch/answer/11216447?hl=en
[g-pers]: https://support.google.com/websearch/answer/17026260?hl=en
[g-save]: https://support.google.com/websearch/answer/9217379?hl=en
[g-good]: https://support.google.com/websearch/answer/12395529?hl=en
[gu-trend]: https://support.google.com/websearch/thread/206615477/how-to-turn-off-trending-searches?hl=en
[gu-spell]: https://support.google.com/websearch/thread/284916536/strange-search-results-say-showing-results-for-when-there-was-no-typo?hl=en
[gu-hibachi]: https://support.google.com/business/thread/480346888
[gu-ten]: https://support.google.com/websearch/thread/291344437/my-results-per-page-have-suddenly-gone-from-100-to-10-on-google-and-there-seems-to-no-way-to-fix?hl=en
[gu-tools]: https://support.google.com/chrome/thread/456322902/the-tools-search-controls-don-t-refine-or-limit-search-results-as-requested?hl=en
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
[m-creator]: https://www.microsoft.com/en-us/bing/features/bing-image-creator/
[m-shop]: https://blogs.bing.com/search/2021_04/New-product-comparison-features-on-Bing-Shopping
[m-shop2]: https://support.microsoft.com/en-us/edge/changes-to-shopping-in-edge
[m-maps]: https://learn.microsoft.com/en-us/bingmaps/getting-started/google-maps-to-bing-maps-migration-guide/key-features-in-bing-maps
[m-trans]: https://explore.microsoft.com/en-us/bing/features/translator
[m-flight]: https://blogs.bing.com/search/january-2018/This-month-on-Bing-flight-status-and-entertainment-sports-predictions
[m-lic]: https://support.microsoft.com/en-us/bing/filter-images-by-license-type
[m-news]: https://support.microsoft.com/en-us/bing/get-the-latest-news
[m-save]: https://support.microsoft.com/en-us/bing/save-search-results-with-bing
[m-visual]: https://support.microsoft.com/en-us/bing/using-bing-visual-search
[m-ad]: https://support.microsoft.com/en-us/bing/why-am-i-seeing-this-ad
[m-access]: https://support.microsoft.com/en-us/topic/de80d808-fa7c-46c7-ad53-02f8b1bc9df7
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

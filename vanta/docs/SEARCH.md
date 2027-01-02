# VANTA Search

VANTA's own search engine: its own index, its own ranking, its own results page. It is compared with Google Search, Bing and
Brave Search from the first letter typed to the answer found; feature by feature in [SEARCH-AUDIT.md](SEARCH-AUDIT.md). It is never a redirect to them, never reads their pages, and never shows a result it
didn't get from a source it may use. The messages are in `crates/vanta-core/src/api/search.rs`.

## One pipeline

The address bar, the search field of a new tab, "Search for" on selected text, the sidebar and Ctrl+K all ask the same code.

    what was typed ─ understood ─┬─ this computer: open tabs, bookmarks, history, sums, units      (never leaves it)
                                 ├─ VANTA's own index                                              (answers at once)
                                 └─ external sources that are switched on, each one labelled       (answer one by one)
                                        │
                              one list: duplicates merged, ranked by VANTA, spread over sites

- **Understood** first: an address, a command, a sum, a conversion, or a search with its operators, language and place.
- **The first results never wait for the slowest source.** VANTA's own index answers from this computer. What arrives later is
  added below what is on the screen or into places kept for it; nothing already shown moves.
- A newer search stops the older one. A late answer to an old question is dropped.

## The results page is a page

`vanta://search/?q=…&kind=…` is loaded in the tab's own web view through a scheme that only VANTA answers, so going back, the
place on the page, find, zoom, printing, split view and restoring after a crash are the engine's own and work as on any site.
The whole state is in the address: the words, the kind, filters, page. What is selected for comparing is kept in the page's own
history entry. Rust puts the first results into the page before sending it, so they are in the first frame.

Only the person, VANTA and that page itself can open it; a website can't link, frame or fetch it. Its commands are accepted from
that address alone, which the engine reports, and only the commands of the area `search`. It gets no other data than it shows.

## Sources

Every source is public, allows this use, and is listed in [SEARCH-SOURCES.md](SEARCH-SOURCES.md) with its terms, its limits and
what it gets to see. Each can be switched off. Each result says where it came from; VANTA's own index and external sources are
told apart in words, not only by colour. The credit a source asks for is shown.

- A source that needs a key is off until there is one, says so, and says what the key adds. Keys are never in the program.
  There are two ways to have one: a search service (`vanta-index serve`, a small server in this repository that keeps the key on
  its side and can be hosted by anyone), or the person's own key, which is kept in Windows' protected storage.
- With no key at all, search is VANTA's index plus the public sources that need none. The page says plainly what that covers, and
  offers the same words in a search engine of the person's choice, labelled as another site.
- Whether a source still answers in the form VANTA reads is checked with real questions in every run of `vanta-search.yml`
  (`vanta-index live`): one that is down is a warning, one that has changed is a failure.
- Ghost windows keep nothing: no history, no saved searches, no suggestions from outside.
- New profiles search with VANTA Search. Whoever used VANTA before it keeps the engine they had, and any of them can be chosen.

### Running a search service

`vanta-index serve` is for somebody who has a provider's key and wants to share what it gives without handing the key out. VANTA
runs none and comes with the address of none. Before you run one for others, read the provider's terms: they decide whether you
may, and what it costs you. Brave's forbid to keep or resell results, and want whoever searches with your key to agree to conditions
like its own ([SEARCH-SOURCES.md](SEARCH-SOURCES.md), part 1).

```
cargo build --release -p vanta-index
VANTA_KEY_BRAVE=... target/release/vanta-index serve --port 8091 --behind-proxy
```

- **Keys** come from the environment only: `VANTA_KEY_BRAVE`, `VANTA_KEY_OPENVERSE`. Put them in the secret store of whatever starts
  the program, not in a file beside it. Without one it doesn't start.
- **HTTPS** is not its work. It listens at 127.0.0.1, so a web server in front of it (Caddy, nginx) has to take the connections, with
  a certificate. With `--behind-proxy` the last address in `X-Forwarded-For` is the caller, so that web server must add it, and nothing
  else may reach the port. VANTA takes only an `https://` address for a service.
- **Limits** are 20 questions a minute and 300 a day for each caller (one IPv4 address, or one IPv6 /64), and 1000 a day for all
  callers and each provider: `--a-minute`, `--a-day`, `--all-a-day`. Multiply the last one by the provider's price to see what a day
  can cost at most. It starts at zero again when the program does, so set a spending limit at the provider too.
- **Addresses**: `GET /v1/sources` (the ids it has keys for), `POST /v1/ask/<id>` and `GET /health`. Everything else is 404. Websites
  are turned away, and the address asked at the provider is made here, never taken from the caller.
- **Kept or written down**: nothing. It prints one line when it starts. Who asks is known only to count, in memory, for a day. The
  provider gets the words and the ranking rules, not the caller's address or place. The web server in front has a log of its own: turn
  it off, or at least see that it holds no bodies.

## VANTA's index

`crates/vanta-index` builds it: a bounded, listed collection of documents whose licence or terms allow it. It asks each site's
robots.txt, is slow on purpose, says honestly what it is, fetches only what changed, and keeps for each page its address, title,
text, language, dates, place and licence. Duplicates and near-duplicates are found by content. What is in the index, how much and
since when is part of it, and the page shows that.

`crates/vanta-search` reads it: words of English and Arabic (and mixtures) brought to a common form, without losing the exact
ones; then ranking by where the words stand and how close, the page's standing, freshness when the question asks for it, and
nearness to the person's region; then one site may not fill the page.

## Ranking rules

1. What solves the task comes first: the site itself when its name is asked for; the documentation for an error message; the
   nearest and the freshest when the words ask for that.
2. No source buys a place, and VANTA's own index gets none it didn't earn.
3. Every factor is in one file with its weight and the reason. A change is kept only if the fixed set of questions gets better.

## The person's own rules

- **Weights**: a site higher, lower or never. Undo after each, and a reset for all.
- **Lenses**: named sets of ranking rules, the person's own or someone else's. A lens is a text of plain rules (a site or part of an
  address, what to do with it, how strongly), read as data with limits on size and count, never run. A lens can be tried on the
  results on the screen before it is kept, and each search can use one.
- Every result can say why it stands where it does, and which rule moved it.
- **`!` shortcuts** go straight to another site's own search (`!w otters`). They are addresses with a place for the words, https only.

## Answers, questions, related searches

A direct answer is worked out on this computer or taken word for word from a page that is named and linked. Questions and related
searches come from real pages and real titles. An AI summary is something else: it is off until asked for, says it is one, links
what it used, and never holds up the results.

## Measured

`search-tests/` holds the fixed questions: English and Arabic, each common, navigational, technical and local. For every question it
says what solves it. `vanta-index check` gives how often one of the first three solves it, time to the first useful result, and
duplicates, for each kind and language. Google, Bing and Brave may not be read by a program, so they are compared by people: the same
questions, the same sheet, blind where possible. What hasn't been compared is written down as not compared.

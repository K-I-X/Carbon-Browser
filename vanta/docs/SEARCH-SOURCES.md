# Where VANTA Search may get its results

Two lists a builder can work from: what VANTA may **ask while somebody searches**, and what may go **into its own index**. Then what it
costs, what the whole web would need, and the never-list. Checked on 2 January 2027; prices and limits are of that day.

## How to read this

This computer's network refuses most hosts, so **how sure** stands behind every source:

- **read**: the text itself was read, on the provider's site or in its own public repository.
- **summary**: a search tool's summary of the provider's page was read, not the page. Quotes from it may be shortened.
- **memory**: known from before, not checked.

| Verdict | Means |
|---|---|
| **use** | terms read, or an open licence beyond doubt. On |
| **switch** | terms read and they allow it, but it is small, slow, or tells somebody more than is needed. The person switches it on |
| **key** | only through the service that keeps keys (`vanta-index serve`) or with the person's own key, and only when the cost is known |
| **off until read** | may be built and tested with made-up samples; stays off, and says so, until a person has read the page that is named |
| **never** | the reason is at the end |

What a source gets to see, unless the table says otherwise: the words searched for and the IP address. No cookie, no referrer, no identifier.
Location is off until the person gives a town or allows it; a source then gets coordinates with two digits, about a kilometre.

**What can be on today**, without a key: Wikipedia, Wikidata, Wikimedia Commons (pictures and videos), Wiktionary, Global Voices (news), GitHub, npm, Hacker News,
Open-Meteo's weather and towns, Frankfurter's exchange rates, exchange-api for crypto, Mapterhorn's terrain. Everything else comes from VANTA's own index, needs one of the
decisions below, or has to be read first.

### Decisions for the owner

**1. A contact address in requests: decided on 2 January 2027.** Requests to the Wikimedia Foundation's sites, and to no others, carry a link to this repository's
public page: `open-search-client/1.0 (+https://github.com/K-I-X/Carbon-Browser)`, and for building the index `open-index-builder/1.0 (+…)` with the same link. That covers
Wikipedia, Wikidata, Wikimedia Commons, Wiktionary, Wikivoyage, Wikinews and `dumps.wikimedia.org`. No name or email address is sent. Everybody else who asks for a
contact stays off, because nobody has agreed to those. Who asks for what:

| Source | Asks for | What happens without |
|---|---|---|
| Wikipedia, Wikidata, Commons, Wiktionary; since 29 June 2026 also `dumps.wikimedia.org`. **Has one now** | a name for the program and a contact: "an email address, a website, or a wiki user" | 10 requests a minute, or "an HTTP 403 error". A program without a contact got 429 after a handful of these very pages |
| Nominatim, OpenStreetMap's own map pictures | the application's name | blocked |
| Transitous | name, version and a contact | blocked |
| Open Food Facts | `AppName/Version (ContactEmail)` | taken for a bot |
| crates.io | a name; a contact is "strongly" suggested | refused |

Pretending to be a browser or another program is no way out: "Do not copy a browser's user agent for your bot."

**2. OpenFreeMap's terms: no longer needed.** VANTA makes its own map of Kuwait from OpenStreetMap's data, and a picture of the world from Natural Earth. OpenFreeMap stays off.
Should it ever be wanted: who builds it into an application must be "at least 18 years old and legally able to enter into this Agreement".

**3. Stack Exchange's dump** (part 2): the best collection for error messages, free by licence, guarded by the company.

**4. A paid provider for the whole web** (parts 3 and 4), or none.

## 1. Sources VANTA may ask while somebody searches

### Web pages, without a key

There is no free source of the whole web that a program on many people's computers may ask. What exists is small:

| Source | Verdict | Ask, and what comes back | Limits, people's own computers | Keep, rerank, credit | Deciding words, how sure |
|---|---|---|---|---|---|
| **Marginalia**, an independent index of small and old sites | off until read by a person: [API page](https://about.marginalia-search.com/article/api/). The site answers 403 to programs, and we leave it at that | `GET https://api2.marginalia-search.com/search?query=…`, header `API-Key: …`. JSON: `query`, `license`, `results[]` with `url`, `title`, `description` | the key `public` is shared by every developer and often at its limit (503): not for a browser | free data CC BY-NC-SA 4.0: credit, not commercial; a paid key without these. Almost only English | summary |
| **Mwmbl**, a small community index | key, off until read: [terms](https://developer.mwmbl.org/terms/) | documented at developer.mwmbl.org, format not read | the key must "not be embedded in public client-side code". 2,000 a month free, 5 a second | no credit asked. Its data set is CC BY-NC-SA 4.0. Mostly English | terms: summary; price: [read](https://github.com/mwmbl/mwmbl) |
| **Stract** | off until read: docs.stract.com and the terms on stract.com | `POST https://stract.com/beta/api/search` (memory) | nothing published was found | nothing found | [README](https://github.com/StractOrg/stract), read: says only that it is hosted |
| **Open Web Index**, an EU project that ended on 28 February 2026 | never, for now | an index to download in pieces, not a service to ask | account at its dashboard | "personal, non-commercial use, research purposes" only; can be ended any time | [licence](https://openwebsearch.eu/owil-current/), summary |
| **YaCy**, peer to peer | never | each peer is a Java server | public peers belong to private people | | memory |
| **DuckDuckGo Instant Answers** | off until read: duckduckgo.com/terms | `GET https://api.duckduckgo.com/?q=…&format=json`: a box of facts, not web pages | nothing published | nearly all of it is Wikipedia, which VANTA has itself: no need | summary |

### Web pages, with a key and money

| Source | Price | Arabic, Kuwait | Keep, rerank, mix, credit | Verdict, how sure |
|---|---|---|---|---|
| **Brave Search API**, its own index of "40+ billion webpages" | $5 per 1,000, prepaid; $5 a month free, about 1,000 searches; a card is needed, a spending limit can be set. 50 a second. Answers $4 per 1,000 and $5 per million tokens. Suggestions $5 per 10,000, spelling the same | pages in Arabic: yes. **Kuwait can't be chosen as the country of the results** (37 can, Saudi Arabia is one), but the person's own country can be given, and there Kuwait is allowed | nothing kept but "transient storage required for operation"; no "derivative works" of results; own order through its rule files (Goggles), part of the plan. Credit is optional. See below | key. Terms of 1 September 2026, prices, countries, format: **read**: [terms](https://api-dashboard.search.brave.com/documentation/resources/terms-of-service), [prices](https://api-dashboard.search.brave.com/documentation/pricing), [interface](https://api-dashboard.search.brave.com/api-reference/web/search/get), [product page](https://brave.com/search/api/) |
| **Mojeek**, its own index | £2 per 1,000 (10 results each, 100,000 a day); £3 (40 results, 400,000 a day); paid in advance | weak outside a few languages (memory): test first | its terms allow merging with other sources, "including other search engines", and changing the data; keeping for one hour, or as long as wanted at £3; no credit asked | key, off until read by a person: [terms](https://www.mojeek.com/about/legal/api-terms.html), [prices](https://www.mojeek.com/services/search/web-search-api/). Its server cuts our connection, so this is a summary. **Cleanest conditions of all, if it holds** |
| **Kagi** | $12 per 1,000 | good (memory); mixes other engines | may be shown in one's own application; no storing beyond the moment; no "proxy" that hands on raw results: ask whether our key service is one | key, off until read: [terms](https://kagi.com/privacy/api), [prices](https://kagi.com/api/pricing), summary |
| **Staan** (Qwant and Ecosia) | €2 per 1,000, 1,000 a month free (read in Mwmbl's source) | made for French and German first | not found | off until read: staan.ai |
| **You.com** | $5 per 1,000 | not found | not found | off until read: summary |
| **Exa**, search by meaning | $4 light, $7 normal, $12 deep, per 1,000 | not found | third parties say: not to keep, not for a rival engine | off until read; probably no. Summary |
| **Tavily** | $8 per 1,000, $16 advanced | not found | keeping allowed; but no "competitive product" | off until read; probably no: [terms](https://tavily.com/terms), summary |
| **Yandex** | about $4 per 1,000 by day | good for Russian | its older terms forbid to "reorder, intermix, obscure, filter" and to store | off until read, probably never: [terms](https://yandex.com/legal/cloud_terms_search_api/en/), [older ones](https://yandex.com/legal/xml/index.html), summary |
| **Google Custom Search** | | | | gone: closed to new customers, switched off on 1 January 2027. What is left searches up to 50 sites one names, or feeds a language model for $14 per 1,000. Brave's guide, **read**; [Google](https://developers.google.com/custom-search/v1/overview), summary |
| **Microsoft Web IQ**, what follows the Bing Search API (gone since 11 August 2025) | $7 per 1,000 for web, news, pictures, videos or places (summary) | an unknown region becomes the US without a word; whether Kuwait is known wasn't read | no keeping, no changing, no other advertising beside it, and fees to news publishers are the customer's affair | **never** as a source of results: they may only be shown "on the same user interface as content from an LLM", and not in a "substitute, competitive or similar service". [Terms](https://www.microsoft.com/en-us/webiq/webiq-legal), 2.3, 2.5, 2.6, 3.2.7, 3.2.15, Exhibit A; [questions](https://learn.microsoft.com/en-us/web-iq/), **read** |

**What Brave's terms allow** (read; the section numbers are theirs):

| Question | Answer |
|---|---|
| Show results in an application, also to others | yes: "use the Search Results with the Customer Applications" (3a). Handing on or reselling them is forbidden (3b xii) |
| Keep them | no: not "store, cache, or create a database of Search Results, in whole or in part, other than transient storage required for operation" (3b i). So no cache in our service, none of it in the index, no history of results. Keeping needs an order of its own |
| Put them in another order | through Brave, yes: up to three Goggles with each request, as text; a person's own weights and a lens can be sent that way. Doing it ourselves isn't named; "derivative works" of results are forbidden (3b ii). **To be asked in writing** |
| Mix them with VANTA's own results | not named. Only "Customer Applications" may be combined with the service (3b ix), and it may not be used to "replicate or attempt to replace" it (3b x). **To be asked in writing.** Until then: a part of the page of its own, in Brave's order |
| Measure VANTA against them | not for anything with AI: no results to "create, evaluate, train … benchmark or otherwise improve artificial intelligence models or services" (3b xiii) |
| One key for everybody | only behind our service; the key goes to nobody else (4a). People who use it must agree to conditions like Brave's own (4c), so VANTA would need terms of use. With the person's own key, the person is Brave's customer |
| What else | Brave can end it with ten days' notice (13b), may name its customers in public (14c), and its terms can change at any time. Credit is optional; if given, "POWERED BY BRAVE" with the logo |
| Kuwait | `country=ALL` with `search_lang=ar` and the header `x-loc-country: KW`. How good the answers are, only a test will show |

**Brave, exactly** (read). `GET https://api.search.brave.com/res/v1/web/search`, headers `X-Subscription-Token: <key>`, `Accept: application/json`. Also
`/news/search`, `/videos/search`, `/images/search` under `/res/v1/`.

| Parameter | Values |
|---|---|
| `q` | the words; operators go in here: `"exact"`, `-word`, `a OR b`, `site:`, `-site:`, `filetype:`, `lang:` |
| `count`, `offset` | up to 20 results; page 0 to 9, so 200 at most |
| `country`, `search_lang`, `ui_lang` | `ALL` for Kuwait, or `SA`; `ar`; `en-US` (it only affects their own labels; there is no Arabic one). `search_lang` prefers, `lang:` restricts |
| header `x-loc-country` | `KW`, where the person is |
| `safesearch` | `off`, `moderate`, `strict` |
| `freshness` | `pd`, `pw`, `pm`, `py`, or `2026-01-01to2026-06-30` |
| `spellcheck`, `text_decorations` | `1`; `false` leaves out the `<strong>` marks |
| `goggles` | its own ranking rules, such as `$site=docs.python.org` and `$discard` on separate lines; at most three values, a fourth gives an error |

Back come `web.results[]` with `title`, `url`, `description` (HTML), `meta_url.netloc`, `thumbnail.src`, `age`, `page_age` ("2025-04-01T13:20:42"); `query.original`,
`query.altered` (the corrected spelling), `query.more_results_available`. News: `results[]` with the same fields. Videos add `video.duration`, `video.creator`,
`video.publisher`. There is no number of all hits: show none. `title` and `description` can be empty when a publisher limits the use of its pages. News gives up to 50 a page.

    {"type": "news", "query": {"original": "munich", "spellcheck_off": false}, "results": [{"type": "news_result",
      "title": "News | Munich tops TD100 ranking for office and retail rents", "url": "https://www.costar.com/article/376440806/…",
      "age": "1 day ago", "page_age": "2025-04-01T13:20:42", "meta_url": {"hostname": "www.costar.com"}}]}

### Facts, people, words

On, with the contact of decision 1. Each can be switched off by the person; the page names it. VANTA's own index holds the same material (part 2), so nothing is lost when one is off or silent.

| Source | Verdict | Ask, and what comes back | Keep, rerank, credit |
|---|---|---|---|
| **Wikipedia** (`en`, `ar`) | use | words: `GET https://ar.wikipedia.org/w/rest.php/v1/search/page?q=…&limit=5`; titles while typing: `/v1/search/title`. `pages[]` with `id`, `key`, `title`, `excerpt` (HTML), `matched_title`, `description`, `thumbnail` with `url`, `width`, `height` ([source](https://github.com/wikimedia/mediawiki/blob/master/includes/Rest/Handler/SearchHandler.php), read). One page: `/api/rest_v1/page/summary/{title}` with `extract`, `content_urls`, `timestamp` (memory) | yes, all. CC BY-SA 4.0: link the page, name the licence. Arabic is good |
| **Wikidata** | use | `GET https://www.wikidata.org/w/api.php?action=wbsearchentities&search=…&language=ar&format=json`, then `action=wbgetentities&ids=Q817&props=labels\|descriptions\|claims\|sitelinks` (memory) | CC0; name it anyway |
| **Wiktionary** | use | `GET https://en.wiktionary.org/api/rest_v1/page/definition/{word}`: per language a list with `partOfSpeech`, `definitions[]` (HTML). English edition only, called experimental ([summary](https://www.mediawiki.org/wiki/Wikimedia_REST_API)) | CC BY-SA 4.0 |

Limits, **read**: 200 a minute with a proper agent, 10 without; at most 3 at once, better one after the other; obey `Retry-After` on 429 and 503, wait five seconds
if there is none. Forbidden: to "circumvent these limits", and an application that "obscures the identity of the ultimate service provider". A person who opens the
application counts for themselves, by address; whoever distributes it is still the "operator" who must follow the rules.
[Agents](https://foundation.wikimedia.org/wiki/Policy:Wikimedia_Foundation_User-Agent_Policy), [guidelines](https://foundation.wikimedia.org/wiki/Policy:Wikimedia_Foundation_API_Usage_Guidelines),
[limits](https://www.mediawiki.org/wiki/Wikimedia_APIs/Rate_limits), [reuse](https://foundation.wikimedia.org/wiki/Policy:Terms_of_Use).

`excerpt`, `definition` and every other field with HTML is text from outside: strip it, never insert it.

### Pictures and videos

| Source | Verdict | Ask, and what comes back | Limits, people's own computers | Keep, rerank, credit | How sure |
|---|---|---|---|---|---|
| **Openverse**, free pictures and sounds | key, free | `GET https://api.openverse.org/v1/images/?q=…&page_size=20&page=1&license_type=commercial&aspect_ratio=wide&size=large&category=photograph&mature=false`, header `Authorization: Bearer …`. See the example below | without a key "a few searches a day to try out the API": **10 a day**, 5 an hour. "If you are building an app, please register". With a free key 100 a minute, 10,000 a day. The secret must stay secret, so: through the service, one key for all. Registering needs a name and an email address | mixing isn't forbidden; no scraping "under all circumstances"; credit per picture, and "prominently indicate that it was made using Openverse but is not endorsed". Arabic is poor: labels are mostly English | [terms](https://github.com/WordPress/openverse/blob/main/documentation/terms_of_service.md), [interface](https://api.openverse.org/v1/), limits in the source: **read** |
| **Wikimedia Commons**, pictures and videos | use. **The first source for videos** | `GET https://commons.wikimedia.org/w/api.php?action=query&generator=search&gsrnamespace=6&gsrsearch=…&prop=imageinfo&iiprop=url\|size\|mime\|extmetadata&iiurlwidth=320&format=json` (memory). `filetype:video` before the words finds videos (memory). Licence and author are in `extmetadata` | as Wikipedia; pictures two at once, only the standard widths ([summary](https://wikitech.wikimedia.org/wiki/Robot_policy)) | every file has its own licence: author, licence, link. Arabic fair | limits read, rest as marked |
| **Sepia Search**, videos on PeerTube | off until read: [legal notice](https://framasoft.org/en/legals/) and [terms](https://framasoft.org/en/cgu/) of Framasoft, who run it | `GET https://sepiasearch.org/api/v1/search/videos?search=…&start=0&count=10&sort=-match&nsfw=false&languageOneOf[]=ar&startDate=…`. `data[]`: `name`, `url`, `duration`, `publishedAt`, `thumbnailUrl`, `channel`, `licence` | nothing published; it has no robots.txt | close to a yes: its own [description for search programs](https://sepiasearch.org/opensearch.xml) says `SyndicationRight: open`, and also that it holds adult content. Each video has its licence. Few Arabic videos | description and [interface](https://github.com/Chocobozzz/PeerTube/blob/develop/support/doc/api/openapi.yaml) **read**; terms not |
| **Internet Archive** | off until read by a person: [terms](https://archive.org/about/terms), a page that stays empty without JavaScript | `GET https://archive.org/advancedsearch.php?q=…+AND+mediatype:movies&fl[]=identifier,title,date&rows=20&output=json` | an agent with the tool's name and version, no contact; pause between requests, obey 429, keep answers | its collections are for non-commercial use (a text of 2014, summary); catalogues that lead there count as such. Each item has its own rights | [for programs](https://archive.org/developers/bots.html), **read**; terms summary |
| **Dailymotion** | off until read: the terms for its API | `GET https://api.dailymotion.com/videos?search=…&fields=id,title,url,duration,created_time,thumbnail_240_url&limit=20` | public data needs no sign-in; no limit published | not found | [documentation](https://developers.dailymotion.com), summary |
| **YouTube Data API** | key, off until read | `GET https://www.googleapis.com/youtube/v3/search?part=snippet&type=video&q=…&relevanceLanguage=ar&regionCode=KW&key=…` | **100 searches a day** per project: too few to share | not longer than 30 days; conditions for mixing: [policies](https://developers.google.com/youtube/terms/developer-policies), III.E | summary |

Openverse's own example, shortened (read):

    {"result_count": 10000, "page_count": 20, "page_size": 20, "page": 1, "results": [{"id": "4bc43a04-ef46-4544-a0c1-63c63f56e276",
      "title": "Tree Bark Photo", "foreign_landing_url": "https://stocksnap.io/photo/XNVBVXO3B7", "url": "https://cdn.stocksnap.io/img-thumbs/960w/XNVBVXO3B7.jpg",
      "creator": "Tim Sullivan", "license": "cc0", "license_version": "1.0", "license_url": "https://creativecommons.org/publicdomain/zero/1.0/", "source": "stocksnap"}]}

### News

| Source | Verdict | Ask, and what comes back | Limits | Keep, rerank, credit | How sure |
|---|---|---|---|---|---|
| **GDELT**, the world's news in 65 languages, Arabic too | off until read: gdeltproject.org/about.html. On 2 January its whole site only led on to blog.gdeltproject.org, which this network refuses | `GET https://api.gdeltproject.org/api/v2/doc/doc?query=…%20sourcelang:arabic&mode=artlist&format=json&maxrecords=50&timespan=3d`; Kuwait's papers: `sourcecountry:kuwait` (memory). **It finds English words only**, in English translations of every article; Arabic words no longer work. `articles[]`: `url`, `title`, `seendate`, `socialimage`, `domain`, `language`, `sourcecountry` | "one every 5 seconds"; else 429 | "unlimited and unrestricted use"; "must include a citation to the GDELT Project and a link" | summary |
| **Global Voices**, reports by volunteers from many countries | use. **The first news source** | words: `GET https://globalvoices.org/?s=…&feed=rss2`, newest: `/feed/`; Arabic the same on `ar.globalvoices.org`. RSS, 15 stories, newest first: `title`, `link`, `dc:creator`, `pubDate`, `description`; the whole text in `content:encoded`, so an answer is 260 KB | its robots.txt asks for 10 seconds between requests: never while typing, keep an answer for an hour | CC BY, also commercially: author, link to the story and to the licence. Pictures and videos in it may belong to others: leave them out | [policy](https://globalvoices.org/about/global-voices-attribution-policy/), robots.txt, both English feeds **read**; Arabic: summary |
| **UN News**, Arabic | off until read: [terms](https://www.un.org/en/about-us/terms-of-use) | `https://news.un.org/feed/subscribe/ar/news/all/rss.xml` (memory) | | general terms: "personal, non-commercial use", no passing on | summary |
| **Alhurra**, Arabic | off until read: [terms](https://alhurra.com/en/terms-of-use) | not found | | welcomes republishing its texts, not commercially, may be taken back. Its broadcasts ended; whether new texts still come is unknown | summary |
| **Al Jazeera** | off until read: its feeds' own terms | `https://www.aljazeera.net/rss`, `https://www.aljazeera.com/xml/rss/all.xml` | | "only for your own personal, non-commercial use" | [terms](https://www.aljazeera.com/terms-and-conditions/), summary |
| **BBC** | off until read | | | its site refuses the tool we read with, so nothing is known | not read |
| **KUNA** | never | no feed found | | "solely for your own non-commercial use" | [terms](https://www.kuna.net.kw/CMSPage.aspx?CategoryID=83&Language=en), summary |
| **Kuwait Times** | never without permission | | | asks for permission | [copyright](https://kuwaittimes.com/copyright/), summary |
| **Wikinews** | no | | | closed: all languages read-only since 4 May 2026. Its old reports are free (CC BY), but none is news | [summary](https://meta.wikimedia.org/wiki/Wikinews) |

So **Global Voices comes first, and it is small**. From 23 December to 2 January it brought 15 stories in English, and search finds at least nine in Arabic for the second half
of December. They are background and reports, hardly ever the news of the hour. The word "Kuwait" brought four stories for all of 2026. The News view has to say that, and that
breaking news is missing. GDELT would be the next one to add; Arabic words need translating for it first (on this computer, see Translation), then `sourcelang:arabic`. A person who
adds a feed themselves reads it, and isn't served it by us; that is allowed and stays.

### Discussions and code

| Source | Verdict | Ask, and what comes back | Limits, people's own computers | Keep, rerank, credit | How sure |
|---|---|---|---|---|---|
| **Hacker News**, search by Algolia | switch | `GET https://hn.algolia.com/api/v1/search?query=…&tags=story`, newest first `/search_by_date`, time `&numericFilters=created_at_i>…`. `hits[]`: `objectID`, `title`, `url`, `points`, `num_comments`, `created_at`, `author`. The thread is `https://news.ycombinator.com/item?id={objectID}` | 10,000 an hour per address | no other terms are stated; link the thread. English only | [its documentation](https://github.com/algolia/hn-search/blob/master/app/javascript/views/Api.tsx), **read** |
| **Stack Exchange** | key, off until read: api.stackexchange.com/docs and stackoverflow.com/legal/api-terms-of-use | `GET https://api.stackexchange.com/2.3/search/advanced?site=stackoverflow&q=…&order=desc&sort=relevance&key=…`. `items[]`: `title`, `link`, `score`, `answer_count`, `is_answered`, `last_activity_date`, `tags`; `backoff` must be obeyed | 300 a day per address, 10,000 with a free key | texts are CC BY-SA: author, link, licence | third parties, summary. Its sites refuse the tool we read with |
| **Lemmy** | off until read: legal.lemmy.world/fair-use | `GET https://lemmy.world/api/v3/search?q=…&type_=Posts&sort=TopAll` | refused agents with "bot" in the name | each server has its own terms | summary |
| **Discourse** forums | off until read, each by itself | `GET https://{forum}/search.json?q=…` | | each forum's own terms | memory |
| **Reddit** | never; only as a shortcut that opens it | | | every use needs approval, a commercial one a contract | third parties, summary |
| **GitHub** | switch | `GET https://api.github.com/search/repositories?q=…&per_page=10`, also `/search/issues`; header `Accept: application/vnd.github+json` and any valid agent. `items[]`: `full_name`, `html_url`, `description`, `stargazers_count`, `language`, `license.spdx_id`, `pushed_at` | 10 searches a minute per address; code search needs sign-in | "Scraping does not refer to the collection of information through our API". No selling of personal data, no spam: leave out the people | [limits](https://docs.github.com/en/rest/search/search), [terms, H](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service), [acceptable use, 7](https://docs.github.com/en/site-policy/acceptable-use-policies/github-acceptable-use-policies), **read** |
| **npm** | switch | `GET https://registry.npmjs.org/-/v1/search?text=…&size=10`. `objects[]`: `downloads.weekly`, `package` with `name`, `version`, `description`, `license`, `date`, `links.npm` (tried: it answers). It also holds the authors' email addresses: drop them while reading | fewer than five million a month from one organisation, and no strain: ask only for questions about packages, never while typing | "You may search for … Packages using software other than CLI via application programming interfaces that npm publicly documents". Never the website by program | [terms](https://docs.npmjs.com/policies/open-source-terms), [interface](https://github.com/npm/registry/blob/main/docs/REGISTRY-API.md), **read** |
| **crates.io** | off: wants a contact, which is agreed for Wikimedia only | `GET https://crates.io/api/v1/crates?q=…&per_page=10` | "a maximum of 1 request per second", and an agent "that identifies your application" | the daily dump `https://static.crates.io/db-dump.tar.gz` has no limit: names and descriptions could go into the index | [policy](https://crates.io/data-access), **read** |
| **PyPI** | no | has no search to ask; `https://pypi.org/pypi/{name}/json` only for an exact name | | terms not read | memory |

### Maps and places

| Source | Verdict | Ask | Limits, people's own computers | Credit | How sure |
|---|---|---|---|---|---|
| **VANTA's own map** | use | one PMTiles file: Kuwait from OpenStreetMap, the world from Natural Earth | nobody is asked | "© OpenStreetMap contributors", always visible; Natural Earth is public domain (memory) | see part 2 |
| **OpenFreeMap**, a map of the whole world | off, not needed (decision 2) | MapLibre style `https://tiles.openfreemap.org/styles/liberty`, tiles `https://tiles.openfreemap.org/planet/latest` | "no limits on the number of map views or requests", no key. No collecting by program; for offline use at most 3,000 tiles and 50 MB, 4 at once. "As is": may stop without notice, so the page needs to work without a map | "OpenFreeMap © OpenMapTiles Data from OpenStreetMap", always visible | [README](https://github.com/hyperknot/openfreemap), [terms](https://openfreemap.org/tos/) of 19 December 2026, **read** |
| **Buildings in 3D** | use, from our own map | `building=*` with `height` or `building:levels` | Kuwait: only where mappers wrote a height; say so | OpenStreetMap | memory |
| **Mapterhorn**, terrain | use, when the person turns terrain on | `raster-dem`, `https://tiles.mapterhorn.com/{z}/{x}/{y}.webp`, `encoding: terrarium`, `tileSize: 512` | "commercial and non-commercial purposes", currently no limit, may be kept. Kuwait is flat: there is little to see | link to mapterhorn.com/attribution | [README](https://github.com/mapterhorn/mapterhorn), [FAQ](https://mapterhorn.com/faq/), **read** |
| **Protomaps** | no need | one's own map file | its downloads shouldn't be linked to directly | OpenStreetMap | [summary](https://docs.protomaps.com/basemaps/downloads) |
| **tile.openstreetmap.org** | never | | needs a name of its own per application; no bulk | | [policy](https://github.com/openstreetmap/owg-website/blob/master/policies/tiles.md), **read** |
| **Nominatim**, finds addresses | never from people's computers | | at most **one a second** for all users of an application together; no completing while typing; must be replaceable without an update | | [policy](https://github.com/openstreetmap/owg-website/blob/master/policies/nominatim.md), **read** |
| **Photon** | never from people's computers | | "projects where you have very occasional searches to make. For anything else, please set up your own". No Arabic in the ready-made data | | [README](https://github.com/komoot/photon), **read** |
| **Overpass** | never from people's computers | | in apps "strongly discouraged" | | [wiki](https://wiki.openstreetmap.org/wiki/Overpass_API), summary |
| **Open-Meteo's towns** | switch, with the weather | `GET https://geocoding-api.open-meteo.com/v1/search?name=…&count=5&language=en&format=json`, and `&countryCode=KW`. **Arabic isn't among its nine languages.** So look a town up in our own index first, in both languages, and ask only for the weather there: that also tells less. `results[]`: `name`, `latitude`, `longitude`, `country`, `country_code`, `admin1`, `timezone`, `population`. Towns and postal codes, no streets; from three letters on the beginning of a name is enough | as weather | "Location data based on GeoNames", CC BY | [documentation](https://open-meteo.com/en/docs/geocoding-api), terms: **read** |
| **Transitous**, buses and trains | off: wants a contact, which is agreed for Wikimedia only | `https://api.transitous.org/api/` | open source and not commercial; ask them first with many users or over 720 a day. **No Kuwaiti timetable in it** (its list was looked through) | link to transitous.org/sources | [policy](https://github.com/public-transport/transitous/blob/main/website/content/api.html), **read** |
| **Panoramax**, street photos | off until read: the terms of each server; its documentation has none | `GET https://api.panoramax.xyz/api/search?bbox=…&limit=10`, photos in `features[].assets.sd` | nothing published. Whether it has photos of Kuwait is unknown | "freely accessible and reusable"; each photo has its licence and author | [documentation](https://docs.panoramax.fr/), **read** |
| **Mapillary**, street photos and road signs | key, off: every application must be registered for a `client_id` | `GET https://graph.mapillary.com/images?bbox=…&fields=id,thumb_256_url,captured_at&access_token=…`; signs: `/map_features?object_values=regulatory--…` (memory) | must "materially supplement" Mapillary, not pass on its contents or copy what it does | photos CC BY-SA; its logo and a link for signs and other data | [terms](https://www.mapillary.com/terms), 3, 11, 12, **read** |
| **Road signs** of OpenStreetMap | use, from the index | `traffic_sign=*`, `highway=stop`, `maxspeed=*` in the extract | sparse | OpenStreetMap | licence beyond doubt |
| **Kuwait's buses** | gap | | no timetable data of KPTC, CityBus or KGL could be found; stops and lines only as OpenStreetMap has them | | summary |

An address, district or business in Kuwait is found in VANTA's own index (part 2), not by asking somebody. Two places with the same name are told apart by their
area, which the index keeps. Hours, phone and website come from OpenStreetMap, with the date of the last change. What a shop sells, nobody offers as open data.

### Live cards, one by one

| Card | From | Verdict | Ask, and what comes back | What to know |
|---|---|---|---|---|
| **Weather** | Open-Meteo | switch | `GET https://api.open-meteo.com/v1/forecast?latitude=29.38&longitude=47.99&current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,wind_speed_10m&hourly=temperature_2m,precipitation_probability&daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset&timezone=auto`. `weather_code`: 0, 1 clear; 2 cloudy; 3 overcast; 45, 48 fog; 51 to 57 drizzle; 61 to 67 and 80 to 82 rain; 71 to 77, 85, 86 snow; 95 to 99 thunderstorm | fewer than 10,000 a day, 5,000 an hour, 600 a minute, counted "by IP addresses and application". "Only for non-commercial purposes": apps without subscriptions or advertising. VANTA has neither; the day it does, this needs a paid plan ($29 a month for a million, $99 for five; an older page, summary). CC BY 4.0: a link beside the card. [Terms](https://open-meteo.com/en/terms), **read** |
| **Sunrise, sunset** | worked out here | use | the usual formula from date and place | no source needed; say "worked out on this computer" |
| **Definitions** | Wiktionary, in the index | use | part 2 | English good, Arabic fair; credit and link |
| **Translation** | Firefox's small models, on this computer | use, as a download the person asks for | files `model.aren…`, `lex.50.50.aren…`, `vocab.aren.spm` and the same with `enar`, in `models/base-memory/` of [the repository](https://github.com/mozilla/firefox-translations-models), which is no longer looked after; newer ones in [Mozilla's list](https://mozilla.github.io/translations/model-registry/) | nothing leaves the computer. MPL 2.0, **read**. 26 MB from Arabic, 25 MB to Arabic, packed (read from the files). Mozilla's own measure (COMET, higher is better): 0.859 from Arabic, Google 0.885; 0.858 to Arabic, Google 0.885. Needs its engine, Bergamot (memory: MPL 2.0) |
| | LibreTranslate | key, on one's own server | `POST /translate` with `q`, `source`, `target` | its public server needs a paid key; the program is free to run oneself |
| | MyMemory | off until read: mymemory.translated.net/terms-and-conditions | `GET https://api.mymemory.translated.net/get?q=…&langpair=en\|ar` | 5,000 letters a day per address; it keeps what it is sent |
| **Exchange rates** | Frankfurter | use, first choice | `GET https://api.frankfurter.dev/v2/rates?base=kwd&quotes=usd,eur`: `[{"date":"2024-01-15","base":"EUR","quote":"USD","rate":1.089}]` (its own example). History: `&from=2026-01-01&to=2026-01-31`, longer with `&group=month` | once a day, [the dinar](https://frankfurter.dev/currencies/kwd/) from over 50 official sources, the Central Bank of Kuwait among them. Free "including in paid products", no quotas, may be kept "as long as you like", credit "appreciated", no log of who asked. Ask for the mixed rates: one bank's own stay under that bank's terms. Show the date, never "live". [Questions](https://frankfurter.dev), **read** |
| | exchange-api on jsDelivr | use, when Frankfurter fails | `GET https://cdn.jsdelivr.net/npm/@fawazahmed0/currency-api@latest/v1/currencies/kwd.min.json`, second address `https://latest.currency-api.pages.dev/v1/currencies/kwd.min.json`: `{"date":"2027-01-02","kwd":{"usd":3.23539148,"eur":3.06906994,"sar":12.13271806}}` (today's real file, 6 KB, 341 codes) | CC0, "No Rate limits", once a day, currencies, crypto and metals. The codes are in small letters. It doesn't say where its numbers come from: write "unofficial". Its dinar was 3.235 dollars, on Frankfurter's page 3.208: take both numbers of a sum from one source. [README](https://github.com/fawazahmed0/exchange-api), **read** |
| **Crypto** | the same | switch | `…/currencies/btc.min.json`, the same shape: `btc.kwd` | **up to a day old**: useless for trading, so show the date large |
| | CoinGecko | key, off until read | `GET https://api.coingecko.com/api/v3/simple/price?ids=bitcoin&vs_currencies=kwd` | without a key about 5 a minute and "not recommended for production"; commercial use needs a paid plan. [Summary](https://docs.coingecko.com/docs/keyless-public-api) |
| | Kraken, Coinbase | never | | no applications of third parties "without prior written consent"; not to be shown to others. Summary |
| **Stocks** | nobody | gap | | nobody was found who lets a free user show prices to others: Twelve Data wants a business plan, Alpha Vantage allows personal use, Finnhub an enterprise plan (all summary). **Boursa Kuwait** sells even delayed prices by contract. Show the company's and the exchange's page as results |
| **Sports** | openfootball | use, from the index | `worldcup.json`: `name`, `matches[]` with `round`, `date`, `time`, `team1`, `team2`, `score.ft`, `goals1`, `group`, `ground` | public domain, kept by hand: results, not live. [Licence](https://github.com/openfootball/worldcup.json), **read** |
| | OpenLigaDB, German football | off until read: openligadb.de/lizenz. Third parties contradict each other on commercial use | `GET https://api.openligadb.de/getmatchdata/bl1` | no key; ODbL (summary); everybody signed in may edit results |
| | API-Football, football-data.org, TheSportsDB | key, off until read | | 100 a day, 10 a minute, and not for an app in a store. Live needs money. Whether the Kuwaiti league is in them: unknown |
| **Elections** | Wikidata, in the index | use | date, office, candidates, winner | for what is settled. Counting live: no free source found; say so and link the official page |
| **Events, holidays** | our own small table, Wikidata | use | | the best free holiday data ([Nager.Date](https://github.com/nager/Nager.Date), looked through) **lacks Kuwait**. Fixed: 1 January, 25 and 26 February. The Islamic ones are set by decision each year: write "expected" |
| **Recipes** | Wikibooks Cookbook, in the index | use | part 2 | English; few Arabic ones |
| | TheMealDB | key, off until read | `GET https://www.themealdb.com/api/json/v1/{key}/search.php?s=…` | the key `1` is for trying out; a published app pays once, $10 (summary) |
| **Products** | Open Food Facts | off: wants a contact, which is agreed for Wikimedia only, and a form filled in | by code: `GET https://world.openfoodfacts.org/api/v3/product/{barcode}.json?fields=product_name,brands,nutriscore_grade`; by words 10 a minute, not while typing | packed food only. Limits count per person for an app. ODbL, pictures CC BY-SA: "Data from Open Food Facts" with a link. [Rules](https://openfoodfacts.github.io/openfoodfacts-server/api/), **read**; its terms page world.openfoodfacts.org/terms-of-use is not |
| | Open Prices | off until read: prices.openfoodfacts.org/api/docs | | prices people photographed, mostly in France (memory); ODbL |
| | eBay | key, off until read: [licence](https://developer.ebay.com/join/api-license-agreement) | `GET https://api.ebay.com/buy/browse/v1/item_summary/search?q=…` with a token | an account and eBay's check; no market in Kuwait |
| | shops in Kuwait | gap | | none was found that offers its prices to others. The Shopping view says that, and shows the shops' own pages from the index |

Sums, units and time are worked out here. Every card shows its source and the time of the number; a card without an answer says what is missing.

## 2. Documents VANTA may put into its own index

Everything here is **use** unless it says otherwise. An index that holds texts under CC BY-SA or ODbL stays a collection of separate works: every document keeps its
own licence, author line and link in the file, and OpenStreetMap's places are their own table. What VANTA makes of the ODbL data is offered under the ODbL as well.

| Collection | Licence, what it asks | Where, size, format | Renewed | Take |
|---|---|---|---|---|
| **Wikidata's official websites** | CC0, nothing | the query below; the full dump is over 100 GB (memory) and needless | live | the navigational index: name, other names, description in English and Arabic, address |
| **Most visited sites in Kuwait and the world** | the Chrome UX Report is CC BY 4.0: name it and Google, **read** in the [source of its page](https://github.com/GoogleChrome/developer.chrome.com/blob/main/site/en/docs/crux/methodology/index.md). The copy we take has no licence file of its own | `https://raw.githubusercontent.com/zakird/crux-top-lists/main/data/country/kw/202611.csv.gz`, 271 KB: **34,833 addresses, 973 end in `.kw`** (counted); the world: `data/global/current.csv.gz`, 8.8 MB, a million. CSV `origin,rank`; rank only says 1,000, 5,000, 10,000 … | monthly | which sites count, and for whom; then title and description of each front page, if its robots.txt allows |
| **English Wikipedia** | CC BY-SA 4.0: credit, link, same licence (read) | `enwiki-latest-pages-articles.xml.bz2`, about 24 GB (memory) | monthly | the first paragraphs of the 50,000 "vital articles" and the most linked |
| **Arabic Wikipedia** | the same | `arwiki-…-pages-articles.xml.bz2`, **1.9 GB** ([listing](https://dumps.wikimedia.org/arwiki/20261101/), summary) | monthly | the first paragraphs of the 35,000 most linked, and all about Kuwait and the Gulf |
| **Wikivoyage** | the same | English, 126 MB (summary). There is no Arabic one | monthly | countries, cities, districts |
| **Wiktionary** | the same | English 1.6 GB, Arabic 21 MB (summary); ready-made JSON at kaikki.org | monthly | definitions of common English and Arabic words |
| **Wikibooks Cookbook** | the same | `enwikibooks` dump | monthly | recipes |
| **MDN** | prose CC BY-SA 2.5, **read** | git `mdn/content`: 14,823 pages, 62 MB | daily | all |
| **Handbooks and error lists**, every licence **read** in its repository | CC BY 4.0: Kubernetes, React, Vue, TypeScript, PowerShell, WSL, Win32, Windows drivers (stop codes), ASP.NET, .NET. CC BY 3.0: Godot. Apache 2.0: Docker. MIT or Apache 2.0: Rust book and error codes. MIT: Node. PSF: Python. GPL 2: Git. All: keep notice, name, link | git; 7,810 pages without .NET; .NET alone 13,519 | daily | all but .NET; of .NET the 168 pages on compiler errors |
| **tldr pages** | CC BY 4.0, **read** | git `tldr-pages/tldr`: 7,793 commands in English, 446 in Arabic | daily | all |
| **OpenStreetMap, Kuwait** | ODbL: "© OpenStreetMap contributors", places table shared alike | `https://download.geofabrik.de/asia/gcc-states-latest.osm.pbf`, about 250 MB for all Gulf states, without personal data ([page](https://download.geofabrik.de/asia/gcc-states.html), summary); none for Kuwait alone | daily | everything with a name and a kind: shops, clinics, mosques, schools, offices, streets, areas; phone, hours, website, both languages |
| **Overture Maps, places** | each record by its source: CDLA Permissive 2.0, Apache 2.0 (Foursquare, with its notice) or CC0, **read**: [licences](https://docs.overturemaps.org/attribution/). Its buildings and streets are ODbL | Parquet in a cloud store, release 2026-12-16, 99 million places (summary) | monthly | compare with OpenStreetMap for shops and phones in Kuwait, then fill the gaps |
| **GeoNames**, towns of the world | CC BY 4.0: name it, with a link, **read** ([about](https://www.geonames.org/about.html)) | `https://download.geonames.org/export/dump/cities15000.zip`, about 3 MB; Arabic names from `alternateNamesV2.zip` (both memory) | daily | towns for weather and "near" |
| **MedlinePlus** health topics | the summaries, medical tests and recipes are public domain: "Source: MedlinePlus, National Library of Medicine". Encyclopedia, drug pages and most pictures are **not** free. **Read**: [use](https://medlineplus.gov/about/using/usingcontent/) | offered for download as XML on `https://medlineplus.gov/xml.html`, but its robots.txt forbids `/xml/` to programs: **a person saves the file**, the builder doesn't fetch it. English and Spanish, no Arabic | by hand | all topics, and the recipes |
| **openfootball** | public domain, **read** | git | by hand | world cups |
| **crates.io** | its data is offered for use, **read**; each description belongs to its author | `https://static.crates.io/db-dump.tar.gz` | daily | later: the 20,000 most used |
| **Kuwait's government sites** | the portal: no copying, and even links only with written approval ([terms, in Arabic](https://e.gov.kw/sites/kgoarabic/Pages/InfoPages/TermsOfUse.aspx), summary) | | | **no texts**. Name, address and description come from Wikidata, OpenStreetMap and the list of visited sites. For more the owner would have to ask the agency |
| **Stack Exchange's dump** | the texts are CC BY-SA, but the company gives the file only to signed-in people who agree to extra terms, and objects to copies (summary) | archive.org has one of 31 December 2025 | uncertain | **decision 3**, off until then |
| **Common Crawl** | its terms give a right to *use* its service; the pages stay their owners' ([terms](https://commoncrawl.org/terms-of-use), summary) | December 2026 is out | monthly | **off until read**. Only as a way to titles and descriptions of sites that forbid nothing, never texts |
| **Open Web Index** | research and private use only | | | no |
| **Tranco** | mixes lists; one of them (Cloudflare Radar) is CC BY-NC 4.0 ([site](https://tranco-list.eu/), summary) | | daily | no: the list above is better and freer |
| **man pages** | each page its own licence (memory) | | | no: tldr and the handbooks do it |

### The query for official websites

From the [public endpoint in Freiburg](https://github.com/ad-freiburg/qlever/wiki/Usage-and-privacy-information-for-the-QLever-SPARQL-endpoints) (**read**: 600 seconds at least;
"heavy users" should run their own; two queries a month are not that): `GET https://qlever.cs.uni-freiburg.de/api/wikidata?query=…`, `Accept: text/tab-separated-values`.

    PREFIX wd: <http://www.wikidata.org/entity/>
    PREFIX wdt: <http://www.wikidata.org/prop/direct/>
    PREFIX wikibase: <http://wikiba.se/ontology#>
    PREFIX rdfs: <http://www.w3.org/2000/01/rdf-schema#>
    PREFIX schema: <http://schema.org/>
    SELECT ?item ?site ?links ?en ?ar ?enText ?arText WHERE {
      ?item wdt:P856 ?site ; wikibase:sitelinks ?links .
      FILTER(?links >= 8)
      OPTIONAL { ?item rdfs:label ?en FILTER(LANG(?en) = "en") }
      OPTIONAL { ?item rdfs:label ?ar FILTER(LANG(?ar) = "ar") }
      OPTIONAL { ?item schema:description ?enText FILTER(LANG(?enText) = "en") }
      OPTIONAL { ?item schema:description ?arText FILTER(LANG(?arText) = "ar") }
    }

A second one without the filter and with `?item wdt:P17 wd:Q817` for everything Kuwaiti. **Not run yet**: this network doesn't reach it. The number 8 is a guess to
get about 70,000 rows; change it after the first run.

### What goes in: 324,000 documents, about 226 MB

Sizes marked "measured" come from an SQLite file with full-text index and compressed text, made from the real pages on this computer. A page cut at 600 letters needs
750 bytes, at 1,500 letters 1,360 bytes, whole 3,310 bytes (MDN). Loose prose needs about a fifth more, Arabic 1.3 times as much as English (measured on 997 sentences
in both languages). Everything else is worked out from these numbers, and the counts of documents are targets.

| Collection | Documents | Kept of each | MB | Answers |
|---|---:|---|---:|---|
| Official websites (Wikidata) | 70,000 | names and description, both languages | 39 | a site by name |
| Front pages of visited sites | 12,000 of 17,670 | title, description | 7 | a site by name, Kuwait |
| English Wikipedia | 50,000 | 600 letters | 46 | a fact |
| Arabic Wikipedia | 35,000 | 600 letters | 42 | a fact, in Arabic |
| MDN | 14,821 | 1,500 letters | 20, measured | a how-to, a web error |
| Handbooks, error lists | 7,810 | 1,500 letters | 11, measured | a how-to, an error message |
| the same, cut at headings | 12,000 | 600 letters | 7 | exactly the place in a long page (Node alone has 5,789 headings) |
| tldr | 8,148 | whole | 5, measured | a command |
| Places in Kuwait | 25,000, a guess | name, kind, area, phone, hours, site | 9 | a place or service |
| Wikivoyage | 10,000 | 600 letters | 9 | travel |
| Words | 45,000 | definitions | 20 | a meaning, in both languages |
| Towns | 30,000 | name in both languages, place | 6 | weather, "near" |
| Cookbook, MedlinePlus | 4,000 | 600 to 1,500 letters | 5 | a recipe, an illness |
| **Together** | **324,000** | | **226** | |
| Spelling, links between pages, reserve | | | 24 | |

If it gets too large, cut in this order: words, then English Wikipedia, then the official websites with the fewest links. Never the Kuwaiti ones.

17,670 is the union of the first 10,000 of Kuwait's list, the first 10,000 of the world's and every `.kw` address; they belong to 14,605 sites (counted). The list also
holds gambling and adult sites: mark them from their own rating and description, and leave out what can't be judged when SafeSearch is strict.

### Renewing it in steps, in a GitHub Actions job

A job there may run six hours (memory). From cheap to dear; each step writes its own part, and a step that fails keeps its last part:

1. **Weekly**: git collections by commit id. Ask for the newest id, and only if it changed fetch the files named in the difference.
2. **Weekly**: OpenStreetMap: one file with `If-Modified-Since`, filtered to Kuwait's border, compared by object id and version.
3. **Monthly**: the two Wikidata queries, compared line by line. The list of visited sites; only new addresses are fetched.
4. **Front pages**: one request per site after its robots.txt, one at a time per site, a fifth of them each week, `If-None-Match` from the second time on.
5. **Quarterly**: the big dumps. Read as a stream, never stored: only the wanted titles are kept. One connection, with the contact. In between nothing: an
   article's first paragraph rarely changes.

`dumps.wikimedia.org` may now be asked directly, with the builder's contact (decision 1): at most three connections, better one, and `Retry-After` obeyed. Single articles and
Wikidata's query service likewise, one request at a time. No mirror is needed; if Wikimedia is down, a run keeps its last part.
Another way, with an account that costs nothing: [Wikimedia Enterprise](https://enterprise.wikimedia.com/docs/snapshot/) gives 30 whole projects a month, new on the 1st, already taken
apart into fields, and 50,000 single articles (summary; whether Arabic is among the prepared ones wasn't found).

What its source removed is gone after the next run. Addresses whose owner asked to be left out stand in a list that every run applies.

## 3. What it costs, before anything outside is switched on

Nothing has been bought, no account was made. Example: 30 searches a day by each person, one request for each search, prices from above, without tax.

| Provider | 1 person (900 a month) | 100 people (90,000) | 10,000 people (9 million) |
|---|---:|---:|---:|
| Mojeek, £2 | £1.80 | £180 | over its 100,000 a day; at £3: £27,000 |
| Brave, $5, first $5 free | $0 | $445 | $44,995 |
| Mwmbl, $5, 2,000 free | $0 | $440 | $44,990 |
| You.com, $5 | $4.50 | $450 | $45,000 |
| Microsoft Web IQ, $7, only for comparison: its terms rule it out | $6.30 | $630 | $63,000 |
| Kagi, $12 | $10.80 | $1,080 | $108,000 |
| Openverse, free key | $0 | $0 up to 10,000 a day | needs their approval |
| Everything under "use" and "switch" | $0 | $0 | $0; the weather's limit also counts per application: then a paid plan, $29 to $99 a month and more |

Pictures, news and videos from the same provider are further requests: a person who opens all tabs costs three to four times as much. Suggestions while typing would
multiply it again, so they come from the index. A server for the keys costs extra; its price was not looked up. With the **person's own key** the person pays the first
column and the owner nothing.

## 4. What live coverage of the whole web would need

VANTA's index can answer common, navigational and technical questions and knows some of Kuwait. It is not the web: 324,000 documents against the 40 billion Brave
gives for its own index. For everything else one provider has to be asked for every search:

1. **Which one.** Brave: the widest index of its own among those found, Arabic pages, terms read. But strict: nothing may be kept, and its results stand in their own part of
   the page until Brave agrees to more. Mojeek seems to allow keeping, reordering and mixing, which fits VANTA better; its terms still need a person to read them, and its
   Arabic is probably weak. Google sells no list of results any more, and Microsoft's Web IQ is ruled out by its terms.
2. **What to clear first**, in writing, with Brave: may VANTA order its results anew and mix them with its own? May a browser with a search page of its own use it at
   all, given that it must not "replace" the service? And with both: how good are Arabic and Kuwait? That shows in a small test by hand with the free credit, nothing kept of it.
3. **What the owner would do**: open the account, agree to the terms, put a payment card there, set a limit on spending, and make a key.
   Then either put the key into the service and host it somewhere (`vanta-index serve`, small; it needs a limit per address, or strangers will spend the money), or let
   each person enter their own key.
4. **What it costs**: part 3. About $5 for 1,000 searches, for as long as people search.
5. **What it still won't give**: Kuwait's shops and prices, live prices of Boursa Kuwait, bus times, live sports. Those need contracts of their own.

Until then the page says what the index covers, and offers the same words in an engine of the person's choice, clearly labelled.

## 5. Never, and why

| What | Why |
|---|---|
| Result pages of Google, Bing, Brave or any other engine, by program, in any way | the owner's rule, and their terms |
| SerpApi, DataForSEO, Serper, Oxylabs and the like | they sell just those scraped pages. That Google's suit against SerpApi ended in 2026 changes nothing here ([summary](https://searchengineland.com/google-loses-key-dmca-claims-against-serpapi-in-scraping-lawsuit-483185)) |
| Public SearXNG servers | the same one step further away, on private people's machines |
| Nominatim, Photon, Overpass, tile.openstreetmap.org from people's computers | made for few; their policies say so. One's own server of the same programs is fine |
| A key in the program or the repository, also Marginalia's `public` and TheMealDB's `1` | the owner's rule; keys can be read out of any program, and those two are for trying out |
| Reddit without a contract | its terms |
| KUNA, Kuwait Times, and papers that reserve their rights, as a copy | only title, link and date, from a source that may give them |
| Texts of Kuwait's government portal | its terms |
| The Central Bank of Kuwait's table directly ("personal usage only"), Kraken, Coinbase, Boursa Kuwait | their terms forbid showing it to others |
| Microsoft Web IQ as a source of results | only beside a language model's answer, and not in a service like its own |
| Open Web Index | research and private use only |
| Foursquare's own file, and everything behind an account nobody has made | no accounts |
| Texts that forbid commercial use or changes, such as wikiHow and Pro Git (memory) | VANTA can't promise either for everybody who gets the index |
| Collections of pirated, leaked or personal data | no |

## 6. Still to be read by a person, or opened for us

By how much depends on it:

| Host | Page | What it decides |
|---|---|---|
| gdeltproject.org, blog.gdeltproject.org | `/about.html`; `/data-tools/`, where the site leads now | the only wide news source, English and Arabic |
| www.mojeek.com | `/about/legal/api-terms.html`, `/services/search/web-search-api/` | the cleaner provider for the whole web. It cuts off programs: a person |
| framasoft.org | `/en/legals/`, `/en/cgu/` | whether Sepia Search may be a video source; probably yes |
| archive.org | `/about/terms` in a browser | the Internet Archive as a video source. The page needs JavaScript: a person |
| ar.globalvoices.org, api.frankfurter.dev | one request each | nothing to decide, only to see the Arabic feed and the rates arrive. GitHub Actions can do it |
| stackoverflow.com, api.stackexchange.com | `/legal/api-terms-of-use`; `/docs` | answers to error messages. Their sites refuse programs: a person |
| download.geofabrik.de, download.geonames.org, qlever.cs.uni-freiburg.de, dumps.wikimedia.org | the files themselves | only if the index is to be built here instead of in GitHub Actions |
| api.panoramax.xyz | its terms | street photos, if there are any of Kuwait |
| about.marginalia-search.com | `/article/api/` | small web. It refuses programs: a person |
| www.openligadb.de, staan.ai, kagi.com, legal.lemmy.world | terms | smaller things |

"""VANTA Search is a real page at vanta://search/, and no website gets to it or to its commands."""
import json, time, urllib.parse

from site_pages import STYLE, site
from test_pages import go, pick
from vanta import Failed, check, press, until, write

HERE = "vanta://search/?q=otters"
ASK = """(area, args) => new Promise(done => {
    const hear = e => { if (e.data.re === 77) { chrome.webview.removeEventListener('message', hear); done(e.data) } }
    chrome.webview.addEventListener('message', hear)
    chrome.webview.postMessage({ id: 77, area, args })
    setTimeout(() => done('no answer'), 2000)
})"""


def found(v, tab=None):
    return v.page("location.href + ' ' + (document.getElementById('app')?.childElementCount > 0)", tab) == HERE + " true"


DAY = 86_400_000
PLACES = ["the river bank", "a quiet bay", "the zoo", "an old harbour", "the northern lakes", "the museum", "the high marsh"]
LINKS = "[...document.querySelectorAll('[data-result]')]"
BOOT = "JSON.parse(document.getElementById('boot').textContent)"
MARKUP = "<img src=x onerror=\"document.title='taken'\">"


def documents():
    """What is in the small index. Only the pages of the test's own site can be opened."""
    now = time.time() * 1000

    def page(url, title, text, days, **more):
        return {"url": url, "title": title, "text": text, "language": "en", "standing": 0.5, "adult": False, "date": now - days * DAY, "seen": now, **more}

    return [
        page(site.url + "/otters", "Where otters sleep", "Sea otters hold hands while they sleep, so that they don't drift apart. Their dens lie close to the water.", 50, standing=0.01),
        *(page(f"https://otters-{n}.example/", f"Otters near {place}", f"What we saw of the otters near {place} on walk number {n}: tracks, {n + 2} pups and a lot of patience from everybody.", 20 + n)
          for n, place in enumerate(PLACES)),
        page("https://old.example/otters", "Otters a long time ago", f"An old report about otters {MARKUP}, from before anybody counted them every year in this country.", 3000),
        page(site.url + "/arabic", "القضاعة وأين تعيش", "تعيش القضاعة قرب الماء وتأكل السمك، ولها فرو سميك يحميها من البرد في الشتاء.", 40, language="ar"),
        page("https://arabic.example/", "صغار القضاعة", "تبقى صغار القضاعة مع أمها سنة كاملة حتى تتعلم السباحة والصيد في النهر.", 60, language="ar"),
    ]


def wikipedia(handler, wait=0):
    """Answers as Wikipedia does."""
    time.sleep(wait)
    url = urllib.parse.parse_qs(urllib.parse.urlsplit(handler.path).query)["url"][0]
    if "/search/" in url:
        answer = {"pages": [{"id": 1, "key": "Otters", "title": "Otters", "excerpt": "They swim", "matched_title": None, "description": "Animals that swim", "thumbnail": None}]}
    else:
        answer = {"type": "standard", "title": "Otters", "description": "Animals that swim", "extract": "Otters are mammals that swim."}
    body = json.dumps(answer).encode()
    handler.send_response(200)
    handler.send_header("Content-Length", str(len(body)))
    handler.end_headers()
    handler.wfile.write(body)


site.pages["/otters"] = f"<title>Where otters sleep</title>{STYLE}<p>They hold hands.</p><div class=tall></div>"
site.pages["/source/wikipedia"] = wikipedia


def prepare(v, index=True, fresh=True):
    """A small index where VANTA looks for it, and this computer's own site in place of every source outside."""
    until("it is ready", lambda: v.window()["ready"])
    file = v.folder / "Search" / "vanta-index.db"
    file.parent.mkdir(exist_ok=True)
    v.ask("search", index=str(file), documents=documents() if index and fresh else [], site=site.url.removeprefix("http://"))


def outside():
    """Who was asked outside, one for each question."""
    return [path.split("/")[-1] for path in site.asked if path.startswith("/source/")]


def titles(v, tab=None):
    return v.page(f"{LINKS}.map(e => e.innerText)", tab)


def finished(v, tab=None):
    return v.page("!!document.querySelector('.s-end')", tab)


def how_long(v):
    """What a page knows about its own beginning, in ms from the navigation on."""
    when = until("it was drawn", lambda: v.page("""(() => { const of = (kind) => performance.getEntriesByType(kind), paint = of('paint').find(p => p.name === 'first-contentful-paint')
        return paint && { answer: of('navigation')[0].responseEnd, files: Math.max(0, ...of('resource').map(r => r.responseEnd)), ready: of('navigation')[0].domContentLoadedEventEnd, drawn: paint.startTime } })()"""))
    return ", ".join(f"{name} {ms:.0f} ms" for name, ms in when.items())


def click_result(v, number, part, tab=None, at=0):
    """A part of one of the made-up results, scrolled to where the mouse can get to it."""
    selector = f'[data-block="https://otters-{number}.example/"] {part}'
    v.page(f"document.querySelector({json.dumps(selector)}).scrollIntoView({{ block: 'center' }})", tab)
    time.sleep(0.3)
    v.click_page(selector, tab, at)


def type_words(v, words, at=0):
    """Words in the address bar, and Enter."""
    v.click_ui('[aria-label="Address"]', at)
    press("ctrl+a")
    write(words)
    press("enter")
    address = "vanta://search/?q=" + urllib.parse.quote_plus(words)
    until(f"results for {words}", lambda: v.tab(at=at)["url"].replace("%20", "+") == address and titles(v, v.active(at)))
    until("everything was heard", lambda: finished(v, v.active(at)))
    return v.active(at)


def search(v):
    prepare(v)
    v.call("tabs", cmd="navigate", tab=v.active(), url=HERE)
    until("the search page", lambda: v.tab()["url"] == HERE and not v.tab()["loading"] and found(v))
    return v.active()


def test_search_is_a_page_like_any_other(v):
    tab = search(v)
    v.shot("search")
    check([v.tab()["security"], v.page("isSecureContext")], ["local", True])
    v.page("window.mark = 1")
    press("ctrl+r")
    until("it loads again", lambda: v.page("window.mark") is None and found(v))
    go(v, "/two")
    press("alt+left")
    until("back", lambda: v.tab()["url"] == HERE and found(v))
    press("alt+right")
    until("forward", lambda: v.tab()["title"] == "Second page")
    press("alt+left")
    until("back again", lambda: v.tab()["url"] == HERE and found(v))

    v.call("tabs", cmd="open", url=site.url + "/", background=False, place=None)
    other = v.active()
    v.call("tabs", cmd="split", split={"id": "", "tabs": [tab, other], "shape": "columns", "at": [0.5]})
    until("side by side", lambda: v.pane(tab) and v.pane(other) and v.pane(tab)["w"] < v.window()["size"][0] * 0.6)
    check(found(v, tab), True)
    v.shot("search-split")
    v.stop()
    v.start()
    until("a restart brings it back", lambda: v.window()["ready"] and v.pane(tab) and found(v, tab))


def test_search_in_a_ghost_window(v):
    until("it is ready", lambda: v.window()["ready"])
    press("ctrl+shift+n")
    until("a Ghost window", lambda: len(v.state()["windows"]) == 2 and v.window(1)["ready"])
    v.call("tabs", window=v.window(1)["id"], cmd="navigate", tab=v.active(1), url=HERE)
    until("the search page", lambda: v.tab(at=1)["url"] == HERE and found(v, v.active(1)))


def test_the_search_page_has_only_its_own_commands(v):
    search(v)
    v.page(f"window.ask = {ASK}, 1")
    answer = v.page("ask('search', { cmd: 'suggest', text: '2+3', kind: 'web' })")
    check([i["url"] for i in answer["ok"]["items"] if i["kind"] == "answer"], ["5"])
    check("https://otters-2.example/" in [found["url"] for found in v.page("ask('search', { cmd: 'run', search: { text: 'otters' } })")["ok"]["items"]], True)
    for key in ("search.keys", "search.service", "search.engine", "appearance.theme"):
        check(v.page(f"ask('search', {{ cmd: 'set', key: '{key}', value: 'x' }})"), {"re": 77, "err": "The search page can't change that."})
    for lens in ("http://lens.example/a", "file:///C:/Windows/win.ini"):
        check("https" in v.page(f"ask('search', {{ cmd: 'fetchLens', url: '{lens}' }})")["err"], True)
    check("err" in v.page("ask('search', { cmd: 'compare', urls: ['javascript:1', 'file:///C:/'], keepResults: false })"), True)
    for area, args in [("tabs", {"cmd": "open", "url": None, "background": False, "place": None}), ("settings", {"cmd": "list"}), ("history", {"cmd": "list", "after": None, "limit": 9})]:
        check(v.page(f"ask({area!r}, {args!r})".replace("None", "null").replace("False", "false")), {"re": 77, "err": "The search page can't do that."})
    check(len(v.tabs()), 1)
    # What it opens has no hold on it.
    v.page(f"document.body.insertAdjacentHTML('afterbegin', '<a id=out href=\"{site.url}/opened\" target=_blank rel=opener>out</a>')")
    v.click_page("#out")
    until("a result opens in a tab", lambda: len(v.tabs()) == 2 and any(t["title"] == "Opened" for t in v.tabs()))
    opened = next(t["id"] for t in v.tabs() if t["title"] == "Opened")
    check(v.page("window.opener === null", opened), True)
    check(v.page(f"({ASK})('search', {{ cmd: 'suggest', text: '2+3', kind: 'web' }})", opened), "no answer")


def test_searching_in_a_tab_that_a_page_opened(v):
    """The engine forgets filters of requests that are older than such a tab, and then nobody would answer for the search page."""
    prepare(v)
    go(v, "/opens")
    v.click_page("#tab")
    until("a tab opens", lambda: len(v.tabs()) == 2 and v.tab()["title"] == "Opened")
    type_words(v, "otters")


def test_a_website_cant_get_to_search(v):
    evil = "vanta://search/?q=evil"
    site.pages["/attack"] = f"""<title>Attack</title>{STYLE}<p><a id=plain href="{evil}">1</a><a id=blank target=_blank href="{evil}">2</a>
        <button id=open onclick="window.open('{evil}')">3</button><button id=later onclick="w=window.open('about:blank');setTimeout(()=>{{try{{w.location='{evil}'}}catch{{}}}},500)">4</button>
        <button id=go onclick="location='{evil}'">5</button></p><form action="{evil}"><button id=form>6</button></form>
        <iframe id=frame srcdoc="<a id=top target=_top href='{evil}'>7</a>"></iframe>"""
    site.pages["/refresh"] = f"<title>Refresh</title><meta http-equiv=refresh content='0;url={evil}'>"

    def redirect(handler):
        handler.send_response(302)
        handler.send_header("Location", evil)
        handler.send_header("Content-Length", "0")
        handler.end_headers()

    site.pages["/redirect"] = redirect

    def nowhere(what):
        time.sleep(0.7)
        for tab in v.tabs():
            if tab["url"].startswith("vanta://search") or v.page("location.protocol", tab["id"]) == "vanta:":
                raise Failed(f"{what} opened the search page")

    go(v, "/attack")
    check(v.page(f"({ASK})('search', {{ cmd: 'suggest', text: '2+3', kind: 'web' }})"), "no answer")
    for button in ("#plain", "#blank", "#open", "#go", "#form", "#later"):
        v.click_page(button)
        nowhere(button)
        for tab in v.tabs()[1:]:
            v.call("tabs", cmd="close", tabs=[tab["id"]])
        until("only the website is left", lambda: len(v.tabs()) == 1 and v.pane())
    v.page("frame.contentDocument.getElementById('top').click()")
    nowhere("a link in a frame")
    v.call("tabs", cmd="navigate", tab=v.active(), url=site.url + "/refresh")
    nowhere("a refresh")
    v.call("tabs", cmd="navigate", tab=v.active(), url=site.url + "/redirect")
    nowhere("a redirect")

    go(v, "/attack")
    check(v.page(f"fetch('{evil}').then(() => 'read', () => 'refused')"), "refused")
    check(v.page(f"fetch('{evil}', {{ mode: 'no-cors' }}).then(() => 'read', () => 'refused')"), "refused")
    script = until("the name of a real file", lambda: v.ui("document.querySelector('script[src]').src")).replace("https://vanta.ui/", "vanta://search/")
    for kind, attribute in (("script", "src"), ("img", "src"), ("link", "href")):
        check(v.page(f"new Promise(done => {{ const e = document.createElement('{kind}'); e.rel = 'stylesheet'; e.onload = () => done('loaded');"
                     f"e.onerror = () => done('refused'); e.{attribute} = '{script}'; document.body.append(e) }})"), "refused")
    worker = f"fetch('{evil}', {{ mode: 'no-cors' }}).then(() => postMessage('read'), () => postMessage('refused'))"
    check(v.page(f"new Promise(done => {{ const w = new Worker(URL.createObjectURL(new Blob([{worker!r}]))); w.onmessage = e => done(e.data);"
                 "w.onerror = () => done('refused') })"), "refused")
    v.page(f"frame.removeAttribute('srcdoc'), frame.src = '{evil}', 1")
    time.sleep(1)
    frames = v.ask("devtools", tab=v.active(), method="Page.getFrameTree", args={})["frameTree"].get("childFrames", [])
    check([f["frame"]["url"] for f in frames if f["frame"]["url"].startswith("vanta:")], [])

    # From a website back to where one was is fine: the site can't choose the address.
    search(v)
    go(v, "/two")
    v.page("history.back()")
    until("back on the search page", lambda: v.tab()["url"] == HERE and found(v))


def test_words_in_the_address_bar_find_something(v):
    """Typed, filtered, scrolled, opened, and back to the same place."""
    prepare(v)
    tab = type_words(v, "otters")
    print(f"      the first search: {how_long(v)}, {v.page(BOOT + '.results?.items.length ?? 0')} results in its first frame", flush=True)
    check([len(v.tabs()), v.tab()["url"], v.tab()["title"]], [1, "vanta://search/?q=otters", "otters - VANTA Search"])
    found = titles(v)
    print("      found:", found, flush=True)
    check({"Where otters sleep", "Otters", "Otters a long time ago", "Otters near the zoo"} - set(found), set())
    # Words with markup in them stay words.
    check([MARKUP in v.page("document.body.innerText"), v.page("document.querySelectorAll('[onerror]').length"), v.tab()["title"]], [True, 0, "otters - VANTA Search"])
    v.shot("search-results")

    v.click_page('.s-filter[aria-label^="Date"]')
    v.click_page('[data-line="Past year"]')
    until("only newer pages", lambda: v.tab()["url"].endswith("&from=365d") and finished(v) and len(titles(v)) >= 8 and "Otters a long time ago" not in titles(v))
    print("      the second:", how_long(v), flush=True)
    link = f"[data-result][href='{site.url}/otters']"
    for _ in range(20):
        pane = v.pane()
        if v.in_page(link)[1] < pane["y"] + pane["h"] - 60:
            break
        v.wheel(*v.middle(), -1)
        time.sleep(0.2)
    time.sleep(0.5)
    place = f"[location.search, Math.round(scrollY), {LINKS}.map(e => e.href)]"
    was, asked = v.page(place), len(outside())
    check(was[1] > 0, True)
    v.click_page(link)
    until("the page of a result", lambda: v.tab()["url"] == site.url + "/otters" and not v.tab()["loading"])
    print("      a plain page of a website:", how_long(v), flush=True)
    press("alt+left")
    until("back where one was", lambda: v.tab()["url"].endswith("&from=365d") and v.page(place) == was)
    time.sleep(1)
    check([v.page(place), len(outside()), v.active(), len(v.tabs())], [was, asked, tab, 1])
    v.shot("search-back")
    press("alt+left")
    until("back without the filter", lambda: v.tab()["url"] == HERE and titles(v) == found)
    check(len(outside()), asked)

    # What was opened is remembered here, on this computer.
    type_words(v, "otters sleep")
    check(v.page(f"document.querySelector('[data-block=\"{site.url}/otters\"] .s-flags')?.innerText"), "Visited")
    until("the page from before among one's own", lambda: "Where otters sleep" in (v.page("document.querySelector('.s-personal')?.innerText") or ""))


def test_a_search_in_arabic(v):
    prepare(v)
    type_words(v, "القضاعة")
    check(v.page("[document.documentElement.dir, document.documentElement.lang]"), ["rtl", "ar"])
    check({"القضاعة وأين تعيش", "صغار القضاعة"} - set(titles(v)), set())
    check("فهرس VANTA" in v.page("document.querySelector('.s-status').innerText"), True)
    v.shot("search-arabic")


def test_what_was_decided_about_searching_lasts(v):
    """A hidden site and its undo, a setting and a key, over a restart."""
    prepare(v)
    type_words(v, "otters")
    all_of_them, gone = titles(v), f"Otters near {PLACES[1]}"
    for again in (False, True):
        click_result(v, 1, "[data-menu]")
        v.click_page('[data-line="Hide otters-1.example"]')
        until("the site is gone", lambda: gone not in titles(v))
        if not again:
            v.click_page(".v-toast .v-key")
            until("it is back where it was", lambda: titles(v) == all_of_them)
    v.page(f"window.ask = {ASK}, 1")
    until("it is kept", lambda: v.page("ask('search', { cmd: 'hidden' })") == {"re": 77, "ok": ["otters-1.example"]})
    check("ok" in v.page("ask('search', { cmd: 'set', key: 'search.safe', value: 'strict' })"), True)
    v.page("ask('search', { cmd: 'weigh', domain: 'otters-6.example', weight: 2 })")
    v.call("settings", cmd="setKey", service="brave", key="BSA-never-in-plain")
    v.stop()
    for file in v.folder.glob("vanta.db*"):
        check(b"BSA-never" in file.read_bytes(), False)
    v.start()
    prepare(v, fresh=False)
    type_words(v, "otters a")
    check([gone in titles(v), titles(v)[0]], [False, f"Otters near {PLACES[6]}"])
    brave = f"{BOOT}.sources.filter(s => s.id === 'brave').map(s => [s.on, !!s.needs])"
    check([v.page(f"{BOOT}.settings['search.safe']"), v.page(brave)], ["strict", [[True, False]]])
    check([name for name in ("BSA-", "search.keys") if name in v.page("document.getElementById('boot').textContent")], [])
    check("BSA-" in json.dumps(v.call("settings", cmd="list")), False)
    v.call("settings", cmd="setKey", service="brave", key="")
    type_words(v, "otters")
    check([v.page(brave), v.errors()], [[[False, True]], ""])


def test_the_page_says_what_it_did_with_the_words(v):
    """A slip, a rule of one's own, and why a result is there: each is said, with the way to have it otherwise."""
    prepare(v)
    notes = "[...document.querySelectorAll('.s-note')].map(e => e.innerText.replace(/\\p{Cf}/gu, '')).join(' ')"
    type_words(v, "oters")
    check("Showing results for otters. Search for oters instead" in v.page(notes), True)
    v.page(f"({ASK})('search', {{ cmd: 'hide', domain: 'otters-1.example', hide: true }})")
    quiet = f"Otters near {PLACES[1]}"
    type_words(v, "otters quiet")
    check([quiet in titles(v), "1 result from a site you hid was left out." in v.page(notes)], [False, True])
    v.page("[...document.querySelectorAll('.s-note a')].find(a => a.innerText === 'Show without them').id = 'without'")
    v.click_page("#without")
    until("without one's own rules", lambda: "rules=0" in v.tab()["url"] and quiet in titles(v))
    click_result(v, 1, "[data-menu]")
    v.click_page('[data-line="Why it is here"]')
    reasons = until("the reasons", lambda: v.page("[...document.querySelectorAll('.s-reasons li')].map(e => e.innerText.replace(/\\s+/g, ' '))"))
    print("      why:", reasons, flush=True)
    check(any("It has the words you asked for" in r for r in reasons), True)
    v.shot("search-why")


def test_a_lens_from_an_address(v):
    """Somebody's list of rules, fetched from where a person says. It is data: it moves results and does nothing else."""
    prepare(v)
    type_words(v, "otters")
    v.page(f"window.ask = {ASK}, 1")
    site.pages["/source/lens"] = ("text/plain", f"! name: Quiet {MARKUP}\nnever otters-1.example\n".encode())
    lens = v.page("ask('search', { cmd: 'fetchLens', url: 'https://lens.example/quiet.goggle' })")["ok"]
    print("      a lens:", lens, flush=True)
    check([lens["rules"], lens["followed"], "Quiet" in lens["name"]], [1, True, True])
    v.call("tabs", cmd="navigate", tab=v.active(), url=f"{HERE}&lens={lens['id']}")
    until("the lens was used", lambda: lens["id"] in v.tab()["url"] and finished(v) and len(titles(v)) > 3)
    check([f"Otters near {PLACES[1]}" in titles(v), v.page("document.querySelectorAll('[onerror]').length"), v.tab()["title"]], [False, 0, "otters - VANTA Search"])
    v.page(f"window.ask = {ASK}, 1")
    for wrong in (b"x" * 2_000_001, b"\xff\xfe\x00 not text", b"$boost=lots,site=a.example"):
        site.pages["/source/lens"] = ("text/plain", wrong)
        check("err" in v.page("ask('search', { cmd: 'fetchLens', url: 'https://lens.example/other.goggle' })"), True)
    check([kept["url"] for kept in v.page("ask('search', { cmd: 'lenses' })")["ok"] if kept["url"]], ["https://lens.example/quiet.goggle"])


def test_letters_typed_go_outside_only_when_allowed(v):
    prepare(v)
    go(v, "/otters")

    def rows(letters):
        v.click_ui('[aria-label="Address"]')
        press("ctrl+a")
        write(letters)
        time.sleep(1)
        return v.ui("[...document.querySelectorAll('.a-line')].map(e => e.ariaLabel)")

    before = len(outside())
    offered = rows("otte")
    print("      offered:", offered, flush=True)
    # Each says what it is.
    check([0 < len(offered) <= 8, any(row.startswith("Where otters sleep") and row.endswith("History") for row in offered), len(outside())], [True, True, before])
    press("esc")
    v.call("settings", cmd="set", key="search.suggest", value=True)
    offered = rows("otter")
    print("      offered with the web:", offered, flush=True)
    check([len(outside()) > before, any(row.startswith("Otters,") for row in offered)], [True, True])


def test_shortcuts_lead_to_other_sites_from_everywhere(v):
    """The address bar, the new tab page, the results page and words chosen on a page all go the same way."""
    search(v)
    v.page(f"({ASK})('search', {{ cmd: 'saveShortcut', shortcut: {{ name: 'own', title: 'Own site', site: '', url: 'https://own.example/find?q=%s' }}, was: null }})")

    def arrives(where):
        press("enter")
        until(f"the shortcut from {where}", lambda: v.tab()["url"].replace("%20", "+") == "https://own.example/find?q=two+otters" and not v.tab()["loading"])

    def new_tab():
        count = len(v.tabs())
        press("ctrl+t")
        until("a new tab", lambda: len(v.tabs()) == count + 1 and v.tab()["url"].startswith("vanta://newtab"))
        until("its field has the keyboard", lambda: v.ui("!!document.activeElement?.closest('.n-glass')"))

    v.click_page("#s-words")
    press("ctrl+a")
    write("!own two otters")
    arrives("the results page")
    go(v, "/two")
    v.click_ui('[aria-label="Address"]')
    press("ctrl+a")
    write("!own two otters")
    arrives("the address bar")
    new_tab()
    write("!own two otters")
    arrives("the new tab page")
    new_tab()
    write("otters")
    press("enter")
    until("results from the new tab page", lambda: v.tab()["url"] == HERE and titles(v))
    # One of the ten thousand that come with VANTA, without going there.
    offered = v.call("address", cmd="suggest", text="!gh otters", complete=False)["items"][0]
    print("      !gh otters:", offered, flush=True)
    check(offered["url"].startswith("https://github.com/"), True)
    # Words chosen on a page are words, whatever they begin with.
    site.pages["/bang"] = f"<title>Bang</title>{STYLE}<p id=chosen>!own otters</p>"
    go(v, "/bang")
    v.page("getSelection().selectAllChildren(chosen)")
    pick(v, "#chosen", "Search for “!own otters”")
    until("results for chosen words", lambda: v.tab()["url"].startswith("vanta://search/?q=") and "own" in v.tab()["url"] and v.tab()["title"].endswith("VANTA Search"))


def test_results_side_by_side_and_kept(v):
    prepare(v)
    tab = type_words(v, "otters")
    for number in (2, 3):
        click_result(v, number, ".v-tick")
    v.click_page(".s-tray .v-key")
    until("two results side by side", lambda: len(v.window()["panes"]) == 2 and len(v.tabs()) == 3)
    check(sorted(t["url"] for t in v.tabs() if t["id"] != tab), ["https://otters-2.example/", "https://otters-3.example/"])
    v.shot("search-compare")
    v.call("tabs", cmd="activate", tab=tab)
    until("the results again", lambda: v.active() == tab and v.pane(tab) and titles(v, tab))
    click_result(v, 4, "[data-menu]")
    v.click_page('[data-line="Open beside the results"]')
    until("one beside the results", lambda: v.pane(tab) and len(v.window()["panes"]) == 2 and any(t["url"] == "https://otters-4.example/" for t in v.tabs()))
    v.shot("search-beside")

    v.page(f"window.ask = {ASK}, 1", tab)
    space = v.page(f"{BOOT}.space", tab)
    kept = v.page(f"ask('search', {{ cmd: 'save', search: {{ text: 'otters' }}, space: '{space}' }})", tab)["ok"]
    check([(s["id"], s["space"], s["search"]["text"]) for s in v.page("ask('search', { cmd: 'saved' })", tab)["ok"]], [(kept, space, "otters")])
    check("ok" in v.page("ask('search', { cmd: 'bookmark', url: 'https://otters-5.example/', title: 'Five', mark: true })", tab), True)

    def marks():
        return [(b["url"], b["title"]) for b in v.call("bookmarks", cmd="all") if "otters" in (b["url"] or "")]

    check(sorted(marks()), [("https://otters-5.example/", "Five"), (HERE, "otters")])
    v.page("ask('search', { cmd: 'bookmark', url: 'https://otters-5.example/', title: '', mark: false })", tab)
    v.page(f"ask('search', {{ cmd: 'unsave', id: '{kept}' }})", tab)
    check(marks(), [])


def test_without_an_index_search_says_so(v):
    prepare(v, index=False)
    type_words(v, "otters")
    check(titles(v), ["Otters"])
    status = v.page("document.querySelector('.s-status').innerText")
    print("      it says:", status, flush=True)
    check(["Wikipedia" in status, "VANTA's index" in status], [True, False])
    check(v.page(f"{BOOT}.sources.find(s => s.id === 'vanta').needs"), "The index isn't on this computer yet.")
    v.shot("search-without-an-index")


def test_a_search_ends_with_its_page(v):
    prepare(v)
    site.pages["/source/wikipedia"] = lambda handler: wikipedia(handler, 1.5)

    def asked():
        return outside().count("wikipedia")

    def opens():
        before = asked()
        v.call("tabs", cmd="open", url=HERE, background=False, place=None)
        until("Wikipedia is asked", lambda: asked() > before)
        return before

    try:
        # What is known here doesn't wait for somebody slow.
        before = opens()
        until("the index has answered", lambda: "Otters near the zoo" in titles(v))
        check(finished(v), False)
        until("and the slow one after it", lambda: finished(v) and "Otters" in titles(v))
        check(asked() > before + 1, True)
        for leave in (lambda: go(v, "/two"), lambda: v.call("tabs", cmd="close", tabs=[v.active()])):
            before = opens()
            leave()
            time.sleep(4)
            # Nobody wants to know more about what it found.
            check(asked(), before + 1)
    finally:
        site.pages["/source/wikipedia"] = wikipedia


def test_a_ghost_window_leaves_nothing_of_a_search(v):
    prepare(v)
    v.call("settings", cmd="set", key="search.suggest", value=True)
    press("ctrl+shift+n")
    until("a Ghost window", lambda: len(v.state()["windows"]) == 2 and v.window(1)["ready"])
    ghost, before = v.window(1)["id"], len(outside())
    v.click_ui('[aria-label="Address"]', 1)
    press("ctrl+a")
    write("otters zanzibarquux")
    time.sleep(1)
    check(len(outside()), before)
    press("ctrl+a")
    write("otters -zanzibarquux")
    press("enter")
    until("results in the Ghost window", lambda: titles(v, v.active(1)) and finished(v, v.active(1)))
    tab = v.active(1)
    click_result(v, 1, "[data-menu]", tab, 1)
    v.click_page('[data-line="Hide otters-1.example"]', tab, 1)
    until("hidden there", lambda: f"Otters near {PLACES[1]}" not in titles(v, tab))
    v.page(f"window.ask = {ASK}, 1", tab)
    check("ok" in v.page("ask('search', { cmd: 'set', key: 'search.safe', value: 'off' })", tab), True)
    for keeps in ("{ cmd: 'save', search: { text: 'otters' }, space: 'x' }", "{ cmd: 'bookmark', url: 'https://otters-5.example/', title: 'Five', mark: true }"):
        check("keeps nothing" in v.page(f"ask('search', {keeps})", tab)["err"], True)
    v.page("ask('search', { cmd: 'judge', search: { text: 'zanzibarquux' }, url: 'https://otters-5.example/', good: true, note: '' })", tab)
    v.call("window", window=ghost, cmd="close")
    until("the Ghost window is gone", lambda: len(v.state()["windows"]) == 1)
    type_words(v, "otters")
    check(f"Otters near {PLACES[1]}" in titles(v), True)
    check(v.page(f"{BOOT}.settings['search.safe']") in (None, "moderate"), True)
    v.stop()
    time.sleep(1)
    words = ["zanzibarquux".encode(), "zanzibarquux".encode("utf-16-le")]
    check([str(f) for f in v.folder.rglob("*") if f.is_file() and any(word in f.read_bytes() for word in words)], [])

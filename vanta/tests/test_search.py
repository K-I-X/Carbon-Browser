"""VANTA Search is a real page at vanta://search/, and no website gets to it or to its commands."""
import time

from site_pages import STYLE, site
from test_pages import go
from vanta import Failed, check, press, until

HERE = "vanta://search/?q=otters"
ASK = """(area, args) => new Promise(done => {
    const hear = e => { if (e.data.re === 77) { chrome.webview.removeEventListener('message', hear); done(e.data) } }
    chrome.webview.addEventListener('message', hear)
    chrome.webview.postMessage({ id: 77, area, args })
    setTimeout(() => done('no answer'), 2000)
})"""


def found(v, tab=None):
    return v.page("location.href + ' ' + (document.getElementById('app')?.childElementCount > 0)", tab) == HERE + " true"


def search(v):
    until("it is ready", lambda: v.window()["ready"])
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
    check("ok" in v.page("ask('search', { cmd: 'run', search: { text: 'otters' } })"), False)
    for area, args in [("tabs", {"cmd": "open", "url": None, "background": False, "place": None}), ("settings", {"cmd": "list"}), ("history", {"cmd": "list", "after": None, "limit": 9})]:
        check(v.page(f"ask({area!r}, {args!r})".replace("None", "null").replace("False", "false")), {"re": 77, "err": "The search page can't do that."})
    check(len(v.tabs()), 1)
    # What it opens has no hold on it.
    v.page(f"document.body.insertAdjacentHTML('beforeend', '<a id=out href=\"{site.url}/opened\" target=_blank rel=opener style=\"position:fixed;z-index:9999;left:40%;top:40%;padding:30px;background:#fff\">out</a>')")
    v.click_page("#out")
    until("a result opens in a tab", lambda: len(v.tabs()) == 2 and any(t["title"] == "Opened" for t in v.tabs()))
    opened = next(t["id"] for t in v.tabs() if t["title"] == "Opened")
    check(v.page("window.opener === null", opened), True)
    check(v.page(f"({ASK})('search', {{ cmd: 'suggest', text: '2+3', kind: 'web' }})", opened), "no answer")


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

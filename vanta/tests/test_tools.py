"""What the Browser Tools ask of the program: pictures, PDF, permissions, clearing, the article, media, processes, extensions."""
import ctypes, json, pathlib, socket, tempfile, time

from PIL import Image, ImageChops, ImageGrab

from site_pages import STYLE, site
from test_files import answer, begin, listed
from test_library import refused
from test_pages import go
from vanta import Vanta, check, press, until, user, write

TEXT = "The heron stood at the edge of the canal for a whole morning, without moving, and nobody passing by took any notice of it. "
site.pages.update({
    "/tall": f"<title>Tall: a/b</title><meta charset=utf-8><style>*{{margin:0}}div{{height:1500px}}</style><div style='background:#f00'></div><div style='background:#00f'></div>",
    "/article": f"""<title>Heron | Site</title><html lang=en-GB>{STYLE}<nav><a href=/>Home</a></nav><main><article><h1>A heron in town</h1><p>{TEXT * 2}</p>
        <aside>{TEXT}ADVERT</aside><h2>Later</h2><p>{TEXT}</p><p>{TEXT}</p><ul><li>One fish</li></ul></article></main><footer>{TEXT}</footer>
        <script>Element.prototype.querySelector = () => null; window.hacked = 1</script>""",
    "/film": f"""<title>Film</title>{STYLE}<canvas id=c width=320 height=180></canvas><video id=film width=640 height=360></video><script>
        // Long enough to count as a film: shorter ones are decoration.
        const g = c.getContext('2d'), all = [], r = new MediaRecorder(c.captureStream(30), {{ mimeType: 'video/webm' }})
        setInterval(() => {{ g.fillStyle = `hsl(${{performance.now() / 10 % 360}} 90% 50%)`; g.fillRect(0, 0, 320, 180) }}, 33)
        r.ondataavailable = e => all.push(e.data); r.onstop = () => {{ film.src = URL.createObjectURL(new Blob(all)); film.loop = true; film.muted = true }}
        r.start(); setTimeout(() => r.stop(), 5000)
        navigator.mediaSession.metadata = new MediaMetadata({{ title: 'Colours', artist: 'The canvas' }})</script>""",
    "/keeps": f"<title>Keeps</title>{STYLE}<p>Keeps</p>",
})


def tools(v, cmd, at=0, **args):
    return v.call("tools", v.window(at)["id"], cmd=cmd, **args)


def near(color, wanted):
    return all(abs(a - b) < 12 for a, b in zip(color, wanted))


def test_pictures_of_a_page(v):
    folder = begin(v)
    tab = go(v, "/tall")
    scale = v.page("devicePixelRatio")
    size = [round(v.page("innerWidth") * scale), round(v.page("innerHeight") * scale)]

    view = tools(v, "picture", tab=tab, of="view", copy=False)
    check([view["state"], view["page"], pathlib.Path(view["path"]).parent, view["name"].startswith("Tall a b 20")], ["done", site.url + "/tall", folder, True])
    picture = Image.open(view["path"]).convert("RGB")
    check(list(picture.size), size)
    check(near(picture.getpixel((20, 20)), (255, 0, 0)), True)

    whole = Image.open(tools(v, "picture", tab=tab, of="whole", copy=False)["path"]).convert("RGB")
    check(abs(whole.size[1] - 3000 * scale) <= 1, True)
    check([near(whole.getpixel((20, y * whole.size[1] // 3000)), c) for y, c in ((20, (255, 0, 0)), (2980, (0, 0, 255)))], [True, True])
    until("the page is as it was", lambda: [round(v.page("innerWidth") * scale), round(v.page("innerHeight") * scale)] == size and v.page("scrollY") == 0)
    v.shot("after-a-long-picture")

    v.page("scrollTo(0, 1500 - innerHeight / 2)")
    time.sleep(0.5)
    pane = v.pane()
    part = {"x": pane["x"] + 10, "y": pane["y"] + pane["h"] / 2 - 30, "w": 100, "h": 60}
    check(tools(v, "picture", tab=tab, of={"part": part}, copy=True), None)
    copied = until("it is on the clipboard", ImageGrab.grabclipboard).convert("RGB")
    check([abs(a - b) <= 1 for a, b in zip(copied.size, (100 * v.window()["scale"], 60 * v.window()["scale"]))], [True, True])
    check([near(copied.getpixel((5, y)), c) for y, c in ((2, (255, 0, 0)), (copied.size[1] - 3, (0, 0, 255)))], [True, True])
    refused(v, "tools", cmd="picture", tab=tab, of={"part": {"x": -900, "y": 0, "w": 9, "h": 9}}, copy=True)

    pdf = tools(v, "pdf", tab=tab)
    check([pdf["name"], pathlib.Path(pdf["path"]).read_bytes()[:5]], ["Tall a b.pdf", b"%PDF-"])
    check(tools(v, "pdf", tab=tab)["name"], "Tall a b (1).pdf")
    check(len(listed(v)), 4)
    press("ctrl+shift+n")
    until("a Ghost window", lambda: len(v.state()["windows"]) == 2 and v.window(1)["ready"])
    ghost = go(v, "/tall", 1)
    tools(v, "picture", 1, tab=ghost, of="view", copy=False)
    check([len(listed(v, 1)), len(listed(v))], [1, 4])


def test_what_a_site_may_do(exe):
    with Vanta(exe, name="test_what_a_site_may_do", engine="--use-fake-device-for-media-stream") as v:
        what_a_site_may_do(v)


def what_a_site_may_do(v):
    tab = go(v, "/camera")
    about = {p["kind"]: p["state"] for p in tools(v, "permissions", tab=tab)}
    check([about["camera"], about["microphone"], about["location"]], ["usual"] * 3)
    tools(v, "setPermission", tab=tab, kind="camera", state="block")
    tools(v, "setPermission", tab=tab, kind="microphone", state="block")
    until("it is kept", lambda: {p["kind"]: p["state"] for p in tools(v, "permissions", tab=tab)}["camera"] == "block")
    v.click_page("#on")
    until("the camera is refused", lambda: "NotAllowedError" in v.page("on.textContent"))
    for kind in ("camera", "microphone", "location"):
        tools(v, "setPermission", tab=tab, kind=kind, state="allow")
    until("they are kept", lambda: [p["state"] for p in tools(v, "permissions", tab=tab) if p["kind"] in ("camera", "microphone", "location")] == ["allow"] * 3)
    # Windows itself has the last word about the location, and its switch is off on a server.
    print("      what the page hears:", {name: v.page(f"navigator.permissions.query({{ name: '{name}' }}).then(p => p.state)") for name in ("camera", "microphone", "geolocation")}, flush=True)
    v.click_page("#on")
    until("the camera runs without a question", lambda: v.page("on.textContent") == "On")
    until("the tab says so", lambda: v.tab()["camera"])
    v.click_page("#off")
    tools(v, "clear", what=["permissions"], **{"from": 0})
    until("all are as usual", lambda: {p["state"] for p in tools(v, "permissions", tab=tab)} == {"usual"})
    v.call("tabs", cmd="navigate", tab=tab, url="vanta://settings/")
    until("no website", lambda: v.pane() is None)
    refused(v, "tools", cmd="permissions", tab=tab)


def test_what_is_typed_into_forms(v):
    site.pages["/form"] = f"<title>Form</title>{STYLE}<form action=/two><p><input id=field name=email autocomplete=email></p></form>"

    def offered():
        go(v, "/form")
        v.click_page("#field")
        for key in ("down", "down", "enter"):
            time.sleep(0.5)
            press(key)
        time.sleep(0.5)
        return v.page("document.querySelector('#field')?.value ?? ''")

    go(v, "/form")
    v.click_page("#field")
    write("heron@a.example")
    press("enter")
    until("it is sent", lambda: v.tab()["title"] == "Second page")
    until("it is offered again", lambda: offered() == "heron@a.example", 60)
    v.call("settings", cmd="set", key="privacy.forms", value=False)
    check(offered(), "")


def test_clearing(v):
    go(v, "/cookie")
    go(v, "/keeps")
    v.page("localStorage.kept = 'yes'")
    go(v, "/cookie")
    check(v.page("document.body.textContent"), "seen=yes")
    press("ctrl+shift+n")
    until("a Ghost window", lambda: len(v.state()["windows"]) == 2 and v.window(1)["ready"])
    tools(v, "clear", 1, what=["cookies"], **{"from": 0})
    press("alt+f4")
    until("it is closed", lambda: len(v.state()["windows"]) == 1)
    tools(v, "clear", what=["cache", "forms", "passwords"], **{"from": 0})
    press("f5")
    until("other windows keep theirs", lambda: v.page("document.body.textContent") == "seen=yes" and not v.tab()["loading"])
    tools(v, "clear", what=["cookies"], **{"from": (time.time() - 3600) * 1000})
    go(v, "/keeps")
    check(v.page("[document.cookie, localStorage.kept ?? null]"), ["", None])


def test_an_article_to_read(v):
    tab = go(v, "/article")
    article = tools(v, "article", tab=tab)
    check([article[k] for k in ("url", "title", "language", "rightToLeft")], [site.url + "/article", "A heron in town", "en-GB", False])
    check([b["kind"] for b in article["blocks"]], ["text", "heading", "text", "text", "item"])
    check("ADVERT" in json.dumps(article), False)
    check(v.page("window.hacked"), 1)
    go(v, "/two")
    check(tools(v, "article", tab=tab), None)


def test_film_and_music(v):
    tab = go(v, "/film")
    v.ui("window.media = []; chrome.webview.addEventListener('message', e => e.data.ev === 'tools.media' && media.push(e.data.data))")
    until("there is a film", lambda: v.page("film.readyState > 1"))
    first = tools(v, "media", tab=tab)
    check([first[k] for k in ("tab", "title", "by", "playing", "canPictureInPicture")], [tab, "Colours", "The canvas", False, True])
    tools(v, "mediaDo", tab=tab, what="play")
    until("the window hears that it plays", lambda: v.ui("media.at(-1)?.playing"))
    tools(v, "mediaDo", tab=tab, what={"pictureInPicture": True})
    until("it floats", lambda: v.page("document.pictureInPictureElement === film"))
    time.sleep(1)
    v.shot("floating")
    check((v.ui("media.at(-1)") or {}).get("pictureInPicture"), True)
    tools(v, "mediaDo", tab=tab, what={"pictureInPicture": False})
    until("it is back", lambda: not v.page("!!document.pictureInPictureElement"))
    tools(v, "mediaDo", tab=tab, what="pause")
    until("it stands still", lambda: v.ui("media.at(-1).playing") is False)
    check(tools(v, "media", tab=None), None)
    # What was wished is answered, and after that nobody is told any more.
    heard = 1 + v.ui("media.length")
    tools(v, "mediaDo", tab=tab, what="play")
    time.sleep(2)
    check(v.ui("media.length"), heard)
    go(v, "/two")
    check(tools(v, "media", tab=tab), None)
    refused(v, "tools", cmd="mediaDo", tab=tab, what="play")


def test_what_vanta_is_made_of(v):
    tab = go(v, "/")
    tools(v, "processes")
    time.sleep(1)
    all = tools(v, "processes")
    for p in all:
        print(f"      {p['kind']:<10} {p['memory'] / 1e6:6.0f} MB {p['cpu'] if p['cpu'] is None else round(p['cpu'], 1)} %", flush=True)
    kinds = [p["kind"] for p in all]
    check([kinds.count(k) for k in ("vanta", "engine", "interface")], [1, 1, 1])
    check(all[0]["pid"], v.process.pid)
    check([p["canEnd"] for p in all if p["kind"] in ("vanta", "engine", "interface")], [False] * 3)
    check([p["memory"] > 1e6 and p["cpu"] is not None for p in all], [True] * len(all))
    page = next(p for p in all if tab in p["tabs"])
    check([page["kind"], page["canEnd"]], ["page", True])
    for p in all:
        if not p["canEnd"]:
            refused(v, "tools", cmd="endProcess", pid=p["pid"])
    tools(v, "endProcess", pid=page["pid"])
    until("the page says that it stopped", lambda: v.tab(tab).get("trouble") == "crashed" and v.ui("document.body.innerText.includes('This page stopped working')"))


def test_an_extension(v):
    folder = pathlib.Path(tempfile.mkdtemp(prefix="vanta-extension-"))
    (folder / "manifest.json").write_text(json.dumps({"manifest_version": 3, "name": "Green", "version": "1", "content_scripts": [{"matches": ["<all_urls>"], "js": ["green.js"]}]}))
    (folder / "green.js").write_text("document.documentElement.dataset.green = 'yes'")
    empty = tempfile.mkdtemp(prefix="vanta-nothing-")
    go(v, "/")
    green = lambda: v.page("document.documentElement.dataset.green ?? null")
    check([tools(v, "extensions"), green()], [[], None])

    def add(path):
        v.ui(f"window.added = 0; chrome.webview.addEventListener('message', e => e.data.re === 4242 && (added = e.data), {{ once: false }}); chrome.webview.postMessage({{ id: 4242, area: 'tools', args: {{ cmd: 'addExtension' }} }}); 1")
        answer("Select Folder", path)
        return until("an answer", lambda: v.ui("added"))

    check("manifest.json" in add(empty)["err"], True)
    added = add(folder)["ok"]
    check([added["name"], added["on"]], ["Green", True])
    check(tools(v, "extensions"), [added])
    press("f5")
    until("it works on pages", lambda: green() == "yes")
    tools(v, "setExtension", id=added["id"], on=False)
    until("it is off", lambda: tools(v, "extensions")[0]["on"] is False)
    press("f5")
    until("it does nothing", lambda: not v.tab()["loading"] and green() is None)
    tools(v, "setExtension", id=added["id"], on=True)
    v.stop()
    v.start()
    until("it is ready", lambda: v.window()["ready"])
    go(v, "/two")
    until("it is there after a restart", lambda: green() == "yes")
    refused(v, "tools", cmd="removeExtension", id="..\\..\\x")
    tools(v, "removeExtension", id=added["id"])
    check(tools(v, "extensions"), [])
    check([f.name for f in (v.folder / "Extensions" / "Default").iterdir()], [])


def test_what_the_engine_offers_in_a_menu(v):
    tab = go(v, "/")
    v.ui("window.menus = []; chrome.webview.addEventListener('message', e => e.data.ev === 'tools.menu' && menus.push(e.data.data))")
    x, y = v.in_page("#next")
    v.click(x, y, button="right")
    shown = until("the interface gets the menu", lambda: v.ui("menus[0] ?? null"))
    check([shown["tab"], shown["link"], shown["editable"], abs(shown["x"] - x) < 2 and abs(shown["y"] - y) < 2], [tab, site.url + "/two", False, True])
    print("      the entries:", [(e["name"], e["label"]) for e in shown["entries"]], flush=True)
    label = next(e["label"] for e in shown["entries"] if e["name"] == "copyLinkLocation")
    v.click_ui(f'[role=menu] [data-line="{label}"]')
    v.click_page("#field")
    press("ctrl+v")
    until("the engine did its own", lambda: v.page("field.value") == site.url + "/two")

    # Another menu before the first has an answer, and one that closes without one.
    for selector in ("#next", "#press"):
        v.click_page(selector, button="right")
        until("the menu", lambda: v.ui("!!document.querySelector('[role=menu]')"))
        time.sleep(0.3)
        press("esc")
        until("it closes", lambda: not v.ui("!!document.querySelector('[role=menu]')"))
    until("the keyboard is the page's again", lambda: v.page("document.hasFocus()"))
    check(len(v.tabs()), 1)


def test_pages_that_cannot_load(v):
    # A port where nobody answers any more.
    with socket.create_server(("127.0.0.1", 0)) as server:
        closed = server.getsockname()[1]
    until("it is ready", lambda: v.window()["ready"])
    for address, trouble, words in [("http://nothing-here.invalid/", "noSuchSite", "There is no such website"), (f"http://127.0.0.1:{closed}/", "refused", "This website doesn’t answer")]:
        v.call("tabs", cmd="navigate", tab=v.active(), url=address)
        until(f"{address} is {trouble}", lambda: v.tab().get("trouble") == trouble, 40)
        until("VANTA says so itself", lambda: words in v.ui("document.body.innerText") and v.pane() is None)
        check(v.tab()["url"], address)
    v.shot("no-answer")
    go(v, "/two")
    check([v.tab().get("trouble"), v.page("document.title")], [None, "Second page"])
    site.pages["/gone"] = lambda handler: handler.send_error(404)
    go(v, "/gone")
    check(v.tab().get("trouble"), None)


def use(v, id, words):
    """A tool from the three dots, found by a word of its name."""
    v.click_ui('[aria-label="Browser Tools"]')
    until("the field has the keyboard", lambda: v.ui("document.activeElement?.ariaLabel") == "Find a tool")
    write(words)
    v.click_ui(f'#g-list [data-id="{id}"]')


def on_the_desk():
    """What windows are open, as (class, title)."""
    found = []

    @ctypes.WINFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, ctypes.c_void_p)
    def one(window, _):
        if user.IsWindowVisible(ctypes.c_void_p(window)):
            name, title = ctypes.create_unicode_buffer(200), ctypes.create_unicode_buffer(200)
            user.GetClassNameW(ctypes.c_void_p(window), name, 200)
            user.GetWindowTextW(ctypes.c_void_p(window), title, 200)
            found.append((window, name.value, title.value))
        return True

    user.EnumWindows(one, 0)
    return found


def test_a_film_from_the_three_dots(v):
    go(v, "/film")
    until("there is a film", lambda: v.page("film.readyState > 1"))
    use(v, "page.pictureInPicture", "picture")
    until("it floats", lambda: v.page("document.pictureInPictureElement === film"))
    use(v, "page.pictureInPicture", "picture")
    until("it is back", lambda: not v.page("!!document.pictureInPictureElement"))
    v.page("film.pause()")
    use(v, "page.media", "playing")
    v.click_ui('.g-player [aria-label="Play"]')
    until("it plays", lambda: v.page("!film.paused"))
    v.shot("playing")
    v.click_ui('.g-player [aria-label="Pause"]')
    until("it stands still", lambda: v.page("film.paused"))


def test_what_windows_and_the_engine_open_themselves(v):
    folder = begin(v)
    go(v, "/article")
    time.sleep(1)
    v.move(*v.middle())
    (left, top), (right, bottom) = v.screen(v.pane()["x"] + 10, v.pane()["y"] + 10), v.screen(v.pane()["x"] + v.pane()["w"] - 10, v.pane()["y"] + v.pane()["h"] - 10)

    def differs(before):
        """The part of the page that looks different now."""
        now = ImageGrab.grab((left, top, right, bottom), all_screens=True).convert("L")
        return sum(ImageChops.difference(before, now).point(lambda d: 255 if d > 24 else 0).histogram()[255:]) / (now.width * now.height)

    page = ImageGrab.grab((left, top, right, bottom), all_screens=True).convert("L")
    use(v, "page.print", "print")
    until("something to print with", lambda: differs(page) > 0.1)
    time.sleep(2)
    v.shot("print")
    press("esc")
    until("the page is back", lambda: differs(page) < 0.02)

    use(v, "page.save", "save page")
    answer("Save As", folder / "heron.html")
    until("the page is a file", lambda: (folder / "heron.html").exists() and "A heron in town" in (folder / "heron.html").read_text(encoding="utf-8"))

    press("f12")
    tools = until("the developer tools", lambda: next((w for w in on_the_desk() if w[2].startswith("DevTools")), None))
    time.sleep(1)
    v.shot("devtools")
    user.PostMessageW(ctypes.c_void_p(tools[0]), 0x10, 0, 0)
    until("they are closed", lambda: tools[0] not in [w[0] for w in on_the_desk()])

    use(v, "page.source", "source")
    until("the page's source", lambda: len(v.tabs()) == 2 and v.tab()["url"] == f"view-source:{site.url}/article")
    press("ctrl+w")
    until("the page again", lambda: len(v.tabs()) == 1 and v.pane())

    print("      share:", v.ui("'share' in navigator && navigator.canShare({ title: 'a', url: 'https://a.example/' })"), flush=True)
    if v.ui("'share' in navigator"):
        before = on_the_desk()
        use(v, "page.share", "share")
        time.sleep(3)
        v.shot("share")
        print("      new windows:", [w[1:] for w in on_the_desk() if w not in before], "said:", v.ui("document.body.innerText.includes('share this page')"), flush=True)
        press("esc")


def test_reading_aloud(v):
    go(v, "/article")
    voices = until("voices of this computer", lambda: v.ui("speechSynthesis.getVoices().filter(w => w.localService).map(w => w.name + ' ' + w.lang)"))
    print("      voices:", voices, flush=True)
    use(v, "page.readAloud", "read aloud")
    until("it speaks", lambda: v.ui("speechSynthesis.speaking && !speechSynthesis.pending"))
    v.shot("reading")
    press("ctrl+shift+u")
    until("it is silent", lambda: not v.ui("speechSynthesis.speaking"))

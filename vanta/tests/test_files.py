"""Downloads, and Windows' own questions for files and folders."""
import pathlib, tempfile, threading, time

from PIL import Image

from site_pages import STYLE, site
from test_library import refused
from test_pages import go
from vanta import Failed, check, press, until, user, write

PART = 1 << 18
gate = threading.Event()


def text(handler):
    handler.send_response(200)
    handler.send_header("Content-Type", "application/octet-stream")
    handler.send_header("Content-Disposition", 'attachment; filename="report.txt"')
    handler.send_header("Content-Length", "11")
    handler.end_headers()
    handler.wfile.write(b"All is well")


def long(handler, broken=False):
    """Four parts, and the last comes only when the gate opens, or never."""
    handler.send_response(200)
    handler.send_header("Content-Type", "application/octet-stream")
    handler.send_header("Content-Disposition", 'attachment; filename="long.bin"')
    handler.send_header("Content-Length", str(PART * 4))
    handler.end_headers()
    for _ in range(3):
        handler.wfile.write(b"x" * PART)
        time.sleep(0.4)
    if not broken:
        gate.wait(60)
        handler.wfile.write(b"x" * PART)


site.pages.update({
    "/files": f"<title>Files</title>{STYLE}<p><a id=text href=/report>Report</a><a id=long href=/long>Long</a><a id=broken href=/broken>Broken</a></p>",
    "/report": text,
    "/long": long,
    "/broken": lambda handler: long(handler, True),
})


def begin(v):
    """A folder for the files, and the page with them."""
    gate.clear()
    folder = pathlib.Path(tempfile.mkdtemp(prefix="vanta-files-"))
    until("it is ready", lambda: v.window()["ready"])
    v.call("settings", cmd="set", key="downloads.folder", value=str(folder))
    check(listed(v), [])
    v.ui("window.heard = []; chrome.webview.addEventListener('message', e => String(e.data.ev).startsWith('downloads.') && heard.push(e.data))")
    go(v, "/files")
    return folder


def listed(v, at=0):
    return v.call("downloads", v.window(at)["id"], cmd="list")


def newest(v, state, at=0):
    return until(f"a download is {state}", lambda: next((d for d in listed(v, at)[:1] if d["state"] == state), None))


def box(title, seconds=15):
    """One of Windows' own windows."""
    return until(f"the window “{title}”", lambda: user.FindWindowW("#32770", title), seconds)


def test_downloads(v):
    folder = begin(v)
    v.click_page("#text")
    done = newest(v, "done")
    path = folder / "report.txt"
    check(path.read_text(), "All is well")
    check([done[k] for k in ("name", "path", "received", "url", "page", "problem", "missing")],
          ["report.txt", str(path), 11, site.url + "/report", site.url + "/files", None, False])
    check([done["started"] > 1.7e12, done["ended"] >= done["started"]], [True, True])
    v.click_page("#text")
    until("a second one of the same name", lambda: listed(v)[0]["name"] == "report (1).txt" and listed(v)[0]["state"] == "done")
    check(v.ui("heard.every(h => h.ev === 'downloads.changed') && heard.at(-1).data.state"), "done")

    v.click_page("#long")
    until("it says how far it is", lambda: 0 < listed(v)[0]["received"] < listed(v)[0]["total"] == PART * 4 and listed(v)[0]["speed"] > 0)
    check(listed(v)[0]["state"], "going")
    long = listed(v)[0]["id"]
    until("nothing comes any more, and it says so", lambda: listed(v)[0]["received"] == PART * 3 and listed(v)[0]["speed"] == 0)
    v.call("downloads", cmd="pause", id=long)
    check([newest(v, "paused")[k] for k in ("canResume", "problem")], [True, None])
    v.call("downloads", cmd="resume", id=long)
    newest(v, "going")
    # Its tab can go, and its page stays hidden until the file is there.
    press("ctrl+t")
    until("another tab", lambda: len(v.tabs()) == 2)
    v.call("tabs", cmd="close", tabs=[t["id"] for t in v.tabs() if t["title"] == "Files"])
    until("the tab is closed", lambda: len(v.tabs()) == 1)
    time.sleep(1)
    check(listed(v)[0]["state"], "going")
    gate.set()
    newest(v, "done")
    check((folder / "long.bin").stat().st_size, PART * 4)

    gate.clear()
    go(v, "/files")
    v.click_page("#long")
    newest(v, "going")
    v.call("downloads", cmd="cancel", id=listed(v)[0]["id"])
    check(newest(v, "cancelled")["problem"], None)
    until("what had arrived of it is deleted", lambda: sorted(f.name for f in folder.iterdir()) == ["long.bin", "report (1).txt", "report.txt"])
    v.click_page("#broken")
    check(newest(v, "failed")["problem"], "The connection broke off.")

    path.unlink()
    check([d["name"] for d in listed(v) if d["missing"]], ["report.txt"])
    gone = next(d["id"] for d in listed(v) if d["missing"])
    check("report.txt was moved or deleted." in refused(v, "downloads", cmd="open", id=gone), True)
    v.call("downloads", cmd="remove", ids=[gone])
    check([d["name"] for d in listed(v) if d["missing"]], [])
    check(v.ui("heard.at(-1)"), {"ev": "downloads.removed", "data": [gone]})
    v.call("downloads", cmd="show", id=next(d["id"] for d in listed(v) if d["name"] == "report (1).txt"))
    explorer = until("the folder opens", lambda: user.FindWindowW("CabinetWClass", None), 30)
    time.sleep(1)
    v.shot("show-in-folder")
    user.PostMessageW(explorer, 0x10, 0, 0)


def test_downloads_end_with_vanta(v):
    folder = begin(v)
    v.click_page("#long")
    newest(v, "going")
    press("alt+f4")
    question = box("VANTA")
    v.shot("closing-with-a-download")
    user.PostMessageW(question, 0x10, 0, 0)
    time.sleep(1)
    check([len(v.state()["windows"]), listed(v)[0]["state"]], [1, "going"])
    press("alt+f4")
    box("VANTA")
    press("enter")
    v.process.wait(20)
    check(list(folder.iterdir()), [])
    v.start()
    until("it is ready", lambda: v.window()["ready"])
    cut = newest(v, "failed")
    check([cut["name"], cut["problem"], cut["canResume"]], ["long.bin", "VANTA was closed before it was done.", False])


def test_a_ghost_windows_downloads(v):
    folder = begin(v)
    press("ctrl+shift+n")
    until("a Ghost window", lambda: len(v.state()["windows"]) == 2 and v.window(1)["ready"])
    go(v, "/files", 1)
    v.click_page("#text", at=1)
    check(newest(v, "done", 1)["name"], "report.txt")
    check((folder / "report.txt").read_text(), "All is well")
    check([listed(v), v.ui("heard.length")], [[], 0])
    press("ctrl+shift+w")
    until("the Ghost window is closed", lambda: len(v.state()["windows"]) == 1)
    press("ctrl+shift+n")
    until("another Ghost window", lambda: len(v.state()["windows"]) == 2 and v.window(1)["ready"])
    check(listed(v, 1), [])


def test_asking_where_to_save(v):
    folder = begin(v)
    v.call("settings", cmd="set", key="downloads.ask", value=True)
    v.click_page("#text")
    box("Save As")
    time.sleep(1)
    v.shot("save-as")
    check(listed(v), [])
    press("ctrl+a")
    write("another.txt")
    press("enter")
    check(newest(v, "done")["path"], str(folder / "another.txt"))
    check((folder / "another.txt").read_text(), "All is well")
    v.click_page("#text")
    box("Save As")
    time.sleep(1)
    press("esc")
    until("nothing is left of it", lambda: len(listed(v)) == 1)
    # The engine takes its half of the file away a moment later.
    until("not in the folder either", lambda: [f.name for f in folder.iterdir()] == ["another.txt"])


def test_before_the_interface_shows_downloads(v):
    """The engine shows its own little window then."""
    until("it is ready", lambda: v.window()["ready"])
    folder = pathlib.Path(tempfile.mkdtemp(prefix="vanta-files-"))
    v.call("settings", cmd="set", key="downloads.folder", value=str(folder))
    go(v, "/files")
    v.click_page("#text")
    until("the file is there", lambda: (folder / "report.txt").exists())
    time.sleep(1)
    v.shot("engine-downloads")


def test_a_tab_for_a_file_closes(v):
    folder = begin(v)
    files = v.active()

    def fetch(at=0):
        v.click_ui('[aria-label="Address"]', at)
        write(site.url + "/report")
        press("enter")

    press("ctrl+t")
    until("another tab", lambda: len(v.tabs()) == 2)
    fetch()
    newest(v, "done")
    until("it closes", lambda: len(v.tabs()) == 1)
    check([v.active(), (folder / "report.txt").read_text()], [files, "All is well"])
    press("ctrl+shift+n")
    until("a Ghost window", lambda: len(v.state()["windows"]) == 2 and v.window(1)["ready"])
    fetch(1)
    newest(v, "done", 1)
    until("the only tab of a window shows a new one", lambda: (t := v.tab(at=1))["url"] == "vanta://newtab" and not t["loading"])


def test_bookmarks_to_a_file_and_back(v):
    folder = begin(v)
    v.call("bookmarks", cmd="save", bookmark={"id": "", "title": "Otters & herons", "url": "https://example.com/otters", "parent": "bar"})
    v.call("tabs", cmd="navigate", tab=v.active(), url="vanta://bookmarks")

    def more(line):
        v.click_ui('[aria-label="More about bookmarks"]')
        v.click_ui(f'[role=menu] [data-line="{line}"]')

    more("Write all to a file")
    done = newest(v, "done")
    check([done["url"], done["page"], pathlib.Path(done["path"]).parent], ["", "", folder])
    check("Otters &amp; herons" in pathlib.Path(done["path"]).read_text("utf-8"), True)
    more("Bring in from a file…")
    answer("Open", done["path"])
    v.click_ui(".v-answers [data-look=main]")
    until("it is there twice", lambda: [b["title"] for b in v.call("bookmarks", cmd="all")].count("Otters & herons") == 2)
    # Nothing else can be fetched from there.
    v.ui("Object.assign(document.createElement('a'), { href: 'data:text/plain,x', download: 'x.txt' }).click()")
    time.sleep(1)
    check(len(listed(v)), 1)


def answer(title, path):
    """Types a path into one of Windows' own questions."""
    box(title)
    time.sleep(1.5)
    write(str(path))
    time.sleep(0.5)
    press("enter")
    time.sleep(1)
    # Windows' question for a folder sometimes goes into it first.
    if user.FindWindowW("#32770", title):
        press("enter")


def test_choosing_a_folder(v):
    until("it is ready", lambda: v.window()["ready"])
    folder = tempfile.mkdtemp(prefix="vanta-files-")
    v.call("tabs", cmd="navigate", tab=v.active(), url="vanta://settings/downloads/folder")
    v.click_ui(".s-folder button")
    box("Select Folder")
    time.sleep(1)
    v.shot("choose-a-folder")
    press("esc")
    time.sleep(0.5)
    check(v.ui("document.querySelector('.s-folder input').value"), "")
    v.click_ui(".s-folder button")
    answer("Select Folder", folder)
    until("the folder is chosen", lambda: v.ui("document.querySelector('.s-folder input').value").lower() == folder.lower())
    listed(v)
    go(v, "/files")
    v.click_page("#text")
    until("files go there", lambda: (pathlib.Path(folder) / "report.txt").exists())


def test_a_picture_and_a_video_of_ones_own(v):
    site.pages["/record"] = f"""<title>Record</title>{STYLE}<canvas id=c width=1280 height=720></canvas><script>
        const g = c.getContext('2d'), noise = g.createImageData(1280, 720), all = []
        const draw = setInterval(() => {{ const d = new Uint32Array(noise.data.buffer); for (let i = 0; i < d.length; i++) d[i] = 0xff000000 | Math.random() * 0xffffff; g.putImageData(noise, 0, 0) }}, 33)
        const r = new MediaRecorder(c.captureStream(30), {{ mimeType: 'video/webm', videoBitsPerSecond: 3e7 }})
        r.ondataavailable = e => all.push(e.data)
        r.onstop = () => {{ clearInterval(draw); const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob(all, {{ type: 'video/webm' }})); a.download = 'noise.webm'; a.click() }}
        r.start(); setTimeout(() => r.stop(), 4000)</script>"""
    folder = begin(v)
    go(v, "/record")
    until("a video is made", lambda: listed(v) and listed(v)[0]["state"] == "done", 40)
    video = folder / "noise.webm"
    check(video.stat().st_size > 1 << 20, True)
    picture = folder / "green.png"
    Image.new("RGB", (900, 600), "#20a060").save(picture)

    def choose(tile, file):
        v.call("tabs", cmd="navigate", tab=v.active(), url="vanta://settings/appearance/wallpaper")
        # Another tab's settings may be kept there, hidden.
        here = f'.w-pane:not([hidden]) .s-row .p-look[aria-label^="{tile}"]'
        v.click_ui(here)
        answer("Open", file)
        until(f"{tile} is in use", lambda: v.ui(f"document.querySelector('{here}').ariaChecked") == "true")
        press("ctrl+t")

    choose("Your picture", picture)
    window = v.window()
    until("the new tab page shows the picture", lambda: v.color(window["size"][0] * 0.9, window["size"][1] * 0.6) == (0x20, 0xA0, 0x60))
    v.shot("own-picture")
    address = v.ui("document.querySelector('.n-page img[src^=\"/wallpaper/\"]').getAttribute('src')")
    copy = v.folder / "Wallpaper" / address.split("/")[-1]
    check(copy.read_bytes(), picture.read_bytes())
    part = v.ui(f"fetch('{address}', {{ headers: {{ Range: 'bytes=1-3' }} }}).then(async r => [r.status, r.headers.get('content-range'), await r.text()])")
    check(part, [206, f"bytes 1-3/{copy.stat().st_size}", "PNG"])
    check(v.ui("fetch('/wallpaper/..%5Cvanta.db').then(r => r.status)"), 404)

    choose("Your video", video)
    try:
        until("the video plays", lambda: v.ui("document.querySelector('.n-page video')?.currentTime > 2"), 20)
    finally:
        state = v.ui("[...document.querySelectorAll('video')].map(v => [v.parentElement.className, v.currentTime, v.paused, v.readyState, v.networkState, String(v.duration), v.error?.message, v.buffered.length && v.buffered.end(0), v.src])")
        print("      the video:", state, v.ui("[document.hasFocus(), matchMedia('(prefers-reduced-motion)').matches]"), flush=True)
    v.shot("own-video")
    until("the picture from before is deleted", lambda: len(list(copy.parent.iterdir())) == 1)
    check(v.ui(f"fetch('{address}').then(r => r.status)"), 404)
    v.stop()
    v.start()
    until("it is ready", lambda: v.window()["ready"])
    press("ctrl+t")
    until("it plays after a restart", lambda: v.ui("document.querySelector('.n-page video')?.currentTime > 0.5"), 20)

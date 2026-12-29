"""Carbon 1.1's tools on a real page: snip, highlighter, dark websites, video speed, read aloud, translate, workspaces,
tidy tabs, duplicates, the task manager and floating video. The pages come from a small server on this computer.

Run: python tests/desktop/tools.py artifacts/Carbon-QA/Carbon.exe [--ai]     (needs Pillow)
--ai also asks Carbon AI for a quiz over the internet and waits for its cards.
Out: artifacts/tools-*/result.json, and pictures in artifacts/screens
"""
import http.server
import io
import base64
import json
from pathlib import Path
import sys
import threading
import time
import uuid

from PIL import Image

sys.path.insert(0, str(Path(__file__).parent))
from qa import ROOT, js, launch, rpc, screens, send, until  # noqa: E402

EXE = Path(sys.argv[1]).resolve()
RUN = ROOT / "artifacts" / ("tools-" + uuid.uuid4().hex[:8])
CHECKS = []
PAGE = """<!doctype html><title>%s</title><style>body{margin:40px;background:#fff;color:#111;font:18px sans-serif}#box{position:absolute;left:60px;top:260px;width:300px;height:90px;background:rgb(20,200,60)}</style>
<h1>Cells</h1><p>The cell is the unit of life. It was first seen in 1665 by Robert Hooke.</p><p>In mitosis one cell splits into two identical cells. In meiosis one cell makes four different cells. Plants, animals and fungi all grow this way.</p>
<div id=box>Green box words</div><video id=v loop playsinline style="position:absolute;left:420px;top:420px"></video>
<script>const c=document.createElement('canvas');c.width=c.height=64;const x=c.getContext('2d'),v=document.getElementById('v');
// A short video with sound, recorded here, so the test needs no file: start it with a click behind it.
window.film=async()=>{const paint=setInterval(()=>{x.fillStyle='#'+Math.random().toString(16).slice(2,8);x.fillRect(0,0,64,64)},50),a=new AudioContext(),o=a.createOscillator(),d=a.createMediaStreamDestination();o.connect(d);o.start();
const r=new MediaRecorder(new MediaStream([...c.captureStream(20).getTracks(),...d.stream.getTracks()])),got=[];r.ondataavailable=e=>got.push(e.data);r.start();await new Promise(f=>setTimeout(f,2500));
await new Promise(f=>{r.onstop=f;r.stop()});clearInterval(paint);v.src=URL.createObjectURL(new Blob(got,{type:r.mimeType}));await v.play();return 'playing'}</script>"""


class Pages(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = (PAGE % ("Page " + self.path.strip("/"))).encode()
        self.send_response(200); self.send_header("Content-Type", "text/html"); self.send_header("Content-Length", str(len(body))); self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass


def check(ok, name, detail=""):
    CHECKS.append({"name": name, "passed": bool(ok), "detail": str(detail)[:600]}); print(("PASS " if ok else "FAIL ") + name + ("" if ok or detail == "" else f" [{str(detail)[:600]}]"), flush=True)


def step(name, run):
    """One tool's checks. One that breaks fails by name and the others still run."""
    try:
        run()
    except Exception as ex:  # noqa: BLE001
        check(False, name, repr(ex))


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Pages)
threading.Thread(target=server.serve_forever, daemon=True).start()
port = server.server_address[1]
A, B = f"http://127.0.0.1:{port}/", f"http://localhost:{port}/"
profile = RUN / "profile"; profile.mkdir(parents=True)
downloads = profile / "Downloads"  # where a test build always saves
(profile / "state.json").write_text(json.dumps({"UiVersion": 6, "Welcome": False, "Preferences": {"Theme": "Light", "FastMode": True, "Width": 1280, "Height": 800},
    "Tabs": [{"Id": "one", "Title": "One", "Url": A + "one"}], "ActiveId": "one"}))
p = launch(EXE, profile)
state = lambda: rpc(p)
tabs = lambda: state()["tabs"]
saved = lambda: json.loads((profile / "state.json").read_text(encoding="utf-8"))
page = lambda script: rpc(p, "eval", script=script)
cdp = lambda method, **parameters: rpc(p, "pageCdp", method=method, parameters=parameters)
toasts = lambda: js(p, "[...document.querySelectorAll('[data-sonner-toast]')].map(t => t.innerText).join(' | ') + ' ' + (document.querySelector('.address-input')?.value ?? '')") or ""
panel = lambda: js(p, "document.querySelector('[role=dialog]')?.innerText ?? ''") or ""


def close_panel():
    js(p, "document.querySelector('[role=dialog] [data-slot=dialog-close]')?.click(), 1"); rpc(p, "key", key="Escape", mods="None"); time.sleep(.8)


def picture():
    return Image.open(io.BytesIO(base64.b64decode(cdp("Page.captureScreenshot", format="png")["data"]))).convert("RGB")


def drag(x1, y1, x2, y2):
    for kind, x, y, buttons in (("mouseMoved", x1, y1, 0), ("mousePressed", x1, y1, 1), ("mouseMoved", (x1 + x2) / 2, (y1 + y2) / 2, 1), ("mouseMoved", x2, y2, 1), ("mouseReleased", x2, y2, 0)):
        cdp("Input.dispatchMouseEvent", type=kind, x=x, y=y, button="none" if kind == "mouseMoved" and not buttons else "left", buttons=buttons, clickCount=1 if kind != "mouseMoved" else 0)


def press(key, code):
    for kind in ("keyDown", "keyUp"):
        cdp("Input.dispatchKeyEvent", type=kind, key=key, code=key, windowsVirtualKeyCode=code, **({"text": "\r"} if key == "Enter" and kind == "keyDown" else {}))


def clicked(script):
    """Runs a script on the page as a person's click would: sound and picture in picture are allowed."""
    return cdp("Runtime.evaluate", expression=script, userGesture=True, awaitPromise=True, returnByValue=True).get("result", {}).get("value")


def press_tool(label):
    """Clicks a button of a page tool. They're in a closed shadow root, which only the browser itself sees into."""
    def find(node):
        a = node.get("attributes", [])
        if node["nodeName"] == "BUTTON" and label in a[1::2]:
            return node["nodeId"]
        return next((hit for part in ("children", "shadowRoots") for child in node.get(part, []) if (hit := find(child))), None)
    button = until(lambda: find(cdp("DOM.getDocument", depth=-1, pierce=True)["root"]), 5)
    q = cdp("DOM.getBoxModel", nodeId=button)["model"]["content"]; x, y = (q[0] + q[4]) / 2, (q[1] + q[5]) / 2
    for kind in ("mouseMoved", "mousePressed", "mouseReleased"):
        cdp("Input.dispatchMouseEvent", type=kind, x=x, y=y, button="none" if kind == "mouseMoved" else "left", clickCount=0 if kind == "mouseMoved" else 1)


def snip():
    page("document.activeElement?.blur(), 1")
    send(p, "snip")
    check(until(lambda: page("!!document.querySelector('carbon-tool')"), 8), "Snip opens over the page")
    drag(60, 260, 360, 350)
    press_tool("Save this part as a picture")
    files = until(lambda: sorted(downloads.glob("Snip *.png")) if downloads.exists() else [], 8)
    check(files, "Save puts the picture in the download folder", toasts())
    if files:
        shot = Image.open(files[0]).convert("RGB"); ratio = shot.width / shot.height
        check(abs(ratio - 300 / 90) < .1 and shot.getpixel((shot.width - 4, shot.height - 4)) == (20, 200, 60), "the picture is the part that was picked, without the dimming", (shot.size, shot.getpixel((shot.width - 4, shot.height - 4))))
    check(not page("!!document.querySelector('carbon-tool')"), "nothing is left on the page")
    send(p, "snip"); until(lambda: page("!!document.querySelector('carbon-tool')"), 8)
    drag(60, 260, 360, 350); time.sleep(.4); press("Tab", 9); press("Enter", 13)  # Ask, then Copy
    said = []
    check(until(lambda: said.append(toasts()) or "Copied" in said[-1], 6), "Tab and Enter pick Copy by keyboard", sorted(set(said)))


def highlighter():
    pick = "(() => { const t = document.querySelectorAll('p')[1].firstChild, r = document.createRange(); r.setStart(t, 3); r.setEnd(t, 10); getSelection().removeAllRanges(); getSelection().addRange(r); return getSelection().toString() })()"
    text = page(pick)
    send(p, "highlight")
    kept = until(lambda: [m["Text"] for h in saved().get("Highlights", []) for m in h["Marks"]], 10)
    check(kept == [text], "a highlight is kept", (kept, text))
    painted = lambda: any(all(abs(a - b) < 4 for a, b in zip(pixel, (255, 224, 102))) for _, pixel in (picture().crop((0, 90, 700, 250)).getcolors(200000) or []))
    page("getSelection().removeAllRanges(), 1")
    check(until(painted, 6), "it's painted on the page")
    page("location.reload(), 1"); time.sleep(1.5)
    check(until(painted, 10), "it's there again after a reload")
    send(p, "openPanel", name="highlights", value="")
    check(until(lambda: text in panel(), 8), "the Highlights panel lists it", panel())
    screens(p, profile, "tools-highlights")
    js(p, "[...document.querySelectorAll('[role=dialog] button')].find(b => b.ariaLabel?.startsWith('Remove highlight')).click(), 1")
    check(until(lambda: not saved().get("Highlights"), 10), "removing it there takes it off")
    close_panel()
    check(until(lambda: not painted(), 6), "and off the page")


def dark_sites():
    corner = lambda: sum(picture().getpixel((5, 5)))
    before = corner()
    send(p, "preference", key="darkSites", value="true")
    check(until(lambda: corner() < 200, 8), "Dark websites draws a light page dark", (before, corner()))
    check(page("matchMedia('(prefers-color-scheme: dark)').matches"), "and tells sites that dark is preferred")
    page("location.reload(), 1"); time.sleep(1.5)
    check(until(lambda: corner() < 200, 8), "it stays dark after a reload", corner())
    send(p, "preference", key="darkSites", value="false")
    check(until(lambda: corner() > 700, 8), "turning it off gives the page its own colours back", corner())


def media():
    print("  video:", clicked("film()"), flush=True)
    send(p, "videoSpeed", rate=1.5)
    check(until(lambda: page("document.getElementById('v').playbackRate") == 1.5, 8), "Video speed plays the video at 1.5x", page("document.getElementById('v').playbackRate"))
    send(p, "videoSpeed", rate=1)
    check(until(lambda: page("document.getElementById('v').playbackRate") == 1, 8), "and back at 1x")
    send(p, "listen")
    said = until(lambda: "voice" in toasts() and "no voice" or page("!!document.querySelector('carbon-tool')") and "reading", 10)
    check(said, "Read aloud reads, or says this computer has no voice", toasts()); print("  read aloud:", said)
    if said == "reading":
        send(p, "listen"); check(until(lambda: not page("!!document.querySelector('carbon-tool')"), 6), "again stops it")


def tab_tools():
    for path in ("two", "three", "two"):
        send(p, "new", url=A + path); time.sleep(.8)
    send(p, "new", url=B + "four"); until(lambda: len(tabs()) == 5, 8)
    send(p, "closeDuplicates")
    check(until(lambda: len(tabs()) == 4, 8), "Close duplicate tabs closes the second copy", [t["Url"] for t in tabs()])
    send(p, "tidyTabs")
    groups = lambda: [(g["Name"], sum(t["Group"] == g["Id"] for w in rpc(p, "tabs")["windows"] for t in w["tabs"])) for g in rpc(p, "tabs")["groups"]]
    check(until(lambda: groups() == [("127.0.0.1", 3)], 8), "Group tabs by site groups the three from one site and leaves the other", groups())
    send(p, "workspaceSave", name="Biology", close=True)
    check(until(lambda: [(w["Name"], len(w["Tabs"])) for w in saved().get("Workspaces", [])] == [("Biology", 4)], 10), "Save and close keeps the four tabs", saved().get("Workspaces"))
    check(until(lambda: not any(t["Url"].startswith("http") for t in tabs()), 10), "and closes them", [t["Url"] for t in tabs()])
    send(p, "openPanel", name="workspaces", value="")
    check(until(lambda: "Biology" in panel() and "4 tabs" in panel(), 8), "the Workspaces panel lists it", panel())
    screens(p, profile, "tools-workspaces")
    js(p, "[...document.querySelectorAll('[role=dialog] button')].find(b => b.innerText.trim() === 'Open').click(), 1")
    check(until(lambda: sum(t["Url"].startswith("http") for t in tabs()) == 4 and ("Biology", 4) in groups(), 10), "Open brings them back as a group", (groups(), [t["Url"] for t in tabs()]))
    check(until(lambda: page("document.title") == "Page one", 10), "and shows the first one, loaded", page("document.title"))


def task_manager():
    rpc(p, "key", key="Escape", mods="Shift")
    check(until(lambda: "Task manager" in panel() and "MB" in panel(), 10), "Shift Esc opens the task manager with what each part uses", panel())
    check("Page one" in panel(), "it names the open tab", panel())
    screens(p, profile, "tools-performance")
    close_panel()


def menus():
    rpc(p, "key", key="K", mods="Control")
    check(until(lambda: "Do something" in panel(), 8), "Ctrl K offers commands", panel())
    screens(p, profile, "tools-palette")
    close_panel()
    count = len(tabs()); send(p, "translatePage")
    check(until(lambda: any(t["Url"].startswith("https://translate.google.com/translate?") or "translate.goog" in t["Url"] for t in tabs()) and len(tabs()) == count + 1, 10), "Translate opens Google Translate's copy in a new tab", [t["Url"] for t in tabs()])


def floating():
    """Told, not checked: whether a test machine without a screen or speakers gets picture in picture isn't Carbon's doing."""
    home = tabs()[0]["Id"]; send(p, "select", id=home); time.sleep(1)
    send(p, "preference", key="floatVideo", value="true")
    print("  video:", clicked("film()")); time.sleep(2)
    send(p, "new"); time.sleep(2)
    where = "String(document.pictureInPictureElement?.id) + ', paused ' + document.getElementById('v').paused"
    print("  floating video, away:", rpc(p, "evalTab", id=home, script=where), flush=True)
    send(p, "select", id=home); time.sleep(2)
    print("  floating video, back:", rpc(p, "evalTab", id=home, script=where), flush=True)
    send(p, "pictureInPicture"); time.sleep(1.5)
    print("  the menu's Picture in picture:", rpc(p, "evalTab", id=home, script=where), toasts(), flush=True)
    clicked("document.exitPictureInPicture().catch(() => 0).then(() => v.pause())")


def study():
    send(p, "select", id=tabs()[0]["Id"]); time.sleep(1.5)
    began = time.monotonic(); send(p, "askPage", what="quiz")
    sent = lambda: (profile / "qa-prompts.jsonl").read_text(encoding="utf-8") if (profile / "qa-prompts.jsonl").exists() else ""
    check(until(lambda: "In mitosis one cell splits" in sent() and "quiz block, like" in sent(), 60), "the quiz request carries the page's text and how to write the cards", sent()[-300:])
    done = until(lambda: js(p, "!!document.querySelector('.study .ask-option')") or (js(p, "document.querySelector('.ai-error')?.innerText") or None), 150, .5)
    print("  quiz after", round(time.monotonic() - began), "s:", done, flush=True)
    if "free use is used up" in str(done):
        print("NOT CHECKED Carbon AI's quiz shows as a card: OpenCode's free models had no use left for this computer's address", flush=True); return
    check(done is True, "Carbon AI's quiz shows as a card", (js(p, "document.querySelector('.ai-panel, .ai-sidebar, aside')?.innerText") or "")[-600:])
    screens(p, profile, "tools-quiz")


try:
    check(until(lambda: page("document.title") == "Page one", 20), "the test page loads")
    for name, run in (("snip", snip), ("highlighter", highlighter), ("dark websites", dark_sites), ("media", media), ("tabs", tab_tools), ("task manager", task_manager), ("menus", menus), ("floating video", floating), *([("study", study)] if "--ai" in sys.argv else [])):
        step(name, run)
    check(not state().get("shellErrors"), "the interface had no errors", state().get("shellErrors"))
finally:
    try:
        rpc(p, "quit"); p.wait(timeout=15)
    except Exception:  # noqa: BLE001
        p.kill()
    errors = profile / "errors.log"
    if errors.exists():
        print("errors.log:\n" + errors.read_text(encoding="utf-8", errors="replace")[-4000:])
    RUN.joinpath("result.json").write_text(json.dumps(CHECKS, indent=1))
    server.shutdown()
bad = [c for c in CHECKS if not c["passed"]]
print(f"{len(CHECKS) - len(bad)} of {len(CHECKS)} passed")
sys.exit(1 if bad else 0)

"""Starting, ending, breaking and coming back."""
import os, pathlib, sqlite3, subprocess, tempfile, time
from site_pages import site
from test_pages import go
from vanta import Failed, Vanta, check, press, until, user


def titles(v, at=0):
    return [t["title"] for t in v.tabs(at)]


def three_tabs(v):
    go(v, "/")
    press("ctrl+t")
    until("a tab", lambda: len(v.tabs()) == 2)
    go(v, "/two")
    press("ctrl+t")
    until("a tab", lambda: len(v.tabs()) == 3)
    go(v, "/asks")
    return titles(v)


def test_a_restart_brings_everything_back(v):
    had = three_tabs(v)
    v.call("tabs", cmd="pin", tab=v.tabs()[0]["id"], on=True)
    user.SetWindowPos(v.window()["handle"], None, 60, 40, 820, 560, 4)
    until("it moved", lambda: v.outside()[:2] == (60, 40))
    time.sleep(1)
    place = v.outside()
    v.stop()
    v.start()
    until("the page is back", lambda: v.pane() and v.page("document.title") == "Asks")
    check(titles(v), had)
    check(v.tabs()[0]["pinned"], True)
    check([t["life"] for t in v.tabs()], ["unloaded", "unloaded", "awake"])
    check(v.outside(), place)
    press("ctrl+1")
    until("a tab loads when it is opened", lambda: v.pane() and v.page("document.title") == "Home page")
    check("crashed" in v.errors(), False)


def test_a_crash_loses_nothing(v):
    had = three_tabs(v)
    time.sleep(1.5)
    v.process.kill()
    v.process.wait()
    v.pipe.close()
    v.start()
    until("the tabs are back", lambda: titles(v) == had)


def test_the_engine_dies(v):
    had = three_tabs(v)
    v.kill_engine()
    until("everything is back", lambda: v.window()["ready"] and v.pane() and v.page("document.title") == "Asks", 40)
    check(titles(v), had)
    v.shot("recovered")
    press("ctrl+1")
    until("and the other tabs work", lambda: v.pane() and v.page("document.title") == "Home page")


def test_a_second_start_hands_over(v):
    go(v, "/")
    again = [v.exe, "--profile", str(v.folder)]
    check(subprocess.run([*again, site.url + "/two"], timeout=30).returncode, 0)
    until("the link opens in the first one", lambda: titles(v) == ["Home page", "Second page"])
    page = pathlib.Path(tempfile.mkdtemp()) / "á page.html"
    page.write_text("<title>From a file</title>", "utf-8")
    subprocess.run([*again, str(page)], timeout=30)
    until("and a file", lambda: titles(v)[-1] == "From a file" and v.tab()["security"] == "local")
    subprocess.run(again, timeout=30)
    until("nothing to open is one more window", lambda: len(v.state()["windows"]) == 2)


def test_an_address_on_the_command_line(exe):
    with Vanta(exe, site.url + "/two") as v:
        until("it opens", lambda: v.tab()["title"] == "Second page")
        check(len(v.tabs()), 1)


def test_ghost(v):
    go(v, "/cookie")
    press("ctrl+r")
    until("a cookie is kept", lambda: "seen=yes" in v.page("document.body.textContent"))
    press("ctrl+shift+n")
    until("a Ghost window", lambda: len(v.state()["windows"]) == 2 and v.window(1)["ready"])
    check(v.window(1)["state"]["ghost"], True)
    go(v, "/cookie", 1)
    check(v.page("document.body.textContent", v.active(1)), "none")
    go(v, "/", 1)
    until("an icon", lambda: v.tab(at=1)["icon"])
    time.sleep(1)
    v.stop()
    db = sqlite3.connect(v.folder / "vanta.db")
    for (table,) in db.execute("select name from sqlite_master where type='table'").fetchall():
        for row in db.execute(f'select * from "{table}"'):
            if "Home page" in str(row) or b"IHDR" in b"".join(c for c in row if isinstance(c, bytes)):
                raise Failed(f"a Ghost page is in {table}")
    db.close()
    v.start()
    check(len(v.state()["windows"]), 1)


def test_settings(v):
    until("it is ready", lambda: v.window()["ready"])
    keys = [d["key"] for d in v.call("settings", cmd="list")]
    check("tabs.sleepAfter" in keys, True)
    v.ui("window.heard = []; chrome.webview.addEventListener('message', e => heard.push(e.data))")
    v.call("settings", cmd="set", key="tabs.sleepAfter", value=7)
    until("the interface hears of it", lambda: {"ev": "settings.changed", "data": {"tabs.sleepAfter": 7}} in v.ui("heard"))
    try:
        v.call("settings", cmd="set", key="tabs.sleepAfter", value="soon")
        raise AssertionError("nonsense was accepted")
    except Failed:
        pass
    time.sleep(0.5)
    v.stop()
    v.start()
    until("it is ready", lambda: v.window()["ready"])
    check(v.ui("fetch('/').then(() => 1)"), 1)
    v.call("settings", cmd="set", key="tabs.lastTab", value="newTab")
    press("ctrl+w")
    time.sleep(1)
    check(len(v.tabs()), 1)


def test_the_camera_is_told(exe):
    with Vanta(exe, engine="--use-fake-device-for-media-stream --use-fake-ui-for-media-stream") as v:
        go(v, "/camera")
        v.click_page("#on")
        until("camera and microphone are on", lambda: v.tab()["camera"] and v.tab()["microphone"])
        v.click_page("#off")
        until("and off", lambda: not v.tab()["camera"] and not v.tab()["microphone"])


def test_without_webview2(exe):
    empty = tempfile.mkdtemp()
    env = {**os.environ, "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER": empty}
    process = subprocess.Popen([exe, "--profile", tempfile.mkdtemp()], env=env)
    try:
        box = until("a message", lambda: user.FindWindowW("#32770", "VANTA"), 20)
        until("that names WebView2", lambda: any("WebView2" in text for text in read_texts(box)))
        user.PostMessageW(box, 0x10, 0, 0)
        process.wait(15)
    finally:
        process.kill()


def read_texts(box):
    import ctypes
    found, child = [], None
    while child := user.FindWindowExW(box, child, None, None):
        text = ctypes.create_unicode_buffer(2000)
        # GetWindowText can't read another program's controls.
        user.SendMessageW(child, 0x0D, 2000, ctypes.addressof(text))
        found.append(text.value)
    return found

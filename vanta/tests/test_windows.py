"""The window itself, tabs, and several windows."""
import ctypes, json, os, pathlib, socket, subprocess, threading, time

from PIL import Image, ImageGrab

from test_pages import go
from site_pages import site
from vanta import SHOTS, Failed, Vanta, check, press, until, user


def test_twenty_tabs(v):
    go(v, "/")
    for n in range(20):
        press("ctrl+t")
        until("a new tab", lambda: len(v.tabs()) == n + 2 and v.tab()["url"] == "vanta://newtab")
        v.call("tabs", cmd="navigate", tab=v.active(), url=f"{site.url}/two?{n}")
    until("all of them load", lambda: sum(t["title"] == "Second page" for t in v.tabs()) == 20, 60)
    v.shot("twenty")
    press("ctrl+1")
    until("the first", lambda: v.tab()["title"] == "Home page")
    press("ctrl+tab")
    until("the next", lambda: v.active() == v.tabs()[1]["id"])
    press("ctrl+shift+tab")
    until("the one before", lambda: v.active() == v.tabs()[0]["id"])
    press("ctrl+9")
    until("the last", lambda: v.active() == v.tabs()[-1]["id"])
    for n in range(5):
        press("ctrl+w")
        until("it closes", lambda: len(v.tabs()) == 20 - n)
    press("ctrl+shift+t")
    until("the last one comes back", lambda: len(v.tabs()) == 17)


def fits(v):
    """The page reaches the same distance from the window's edges as the interface left it."""
    size, pane = v.window()["size"], v.pane()
    return pane and size[0] - pane["x"] - pane["w"] < 30 and 0 <= size[1] - pane["y"] - pane["h"] < 30 and pane


def test_resize_maximize_restore(v):
    go(v, "/")
    before = until("it fits", lambda: fits(v))
    left, top, right, bottom = v.outside()
    v.pull((right - 3, (top + bottom) // 2), (right - 203, (top + bottom) // 2))
    until("the edge follows the mouse", lambda: fits(v) and before["w"] - 220 < v.pane()["w"] < before["w"] - 150)
    until("and the page knows", lambda: abs(v.page("innerWidth * devicePixelRatio") / v.window()["scale"] - v.pane()["w"]) < 2)
    small = v.window()["size"]
    v.click_ui('[aria-label="Maximize"]')
    until("maximized", lambda: v.window()["state"]["maximized"] and fits(v))
    time.sleep(0.5)
    v.shot("maximized")
    left, top, right, bottom = v.outside()
    work = v.work_area()
    client = v.screen(0, 0)
    if client[1] < work[1] or v.screen(*v.window()["size"])[1] > work[3]:
        raise Failed("the window hangs over the edge of the screen or the taskbar")
    v.click_ui('[aria-label="Maximize"], [aria-label="Restore"]')
    until("restored", lambda: v.window()["size"] == small)
    v.click_ui('[aria-label="Minimize"]')
    until("minimized", lambda: user.IsIconic(v.window()["handle"]))
    user.ShowWindow(v.window()["handle"], 9)
    until("and back", lambda: v.window()["size"] == small and v.pane())


def test_the_title_bar_is_windows_own(v):
    go(v, "/")
    HIT = {2: "title", 9: "maximize", 12: "top", 13: "corner", 1: "inside"}
    def part(x, y):
        x, y = v.screen(x, y)
        return HIT.get(user.SendMessageW(v.window()["handle"], 0x84, 0, (y << 16) | (x & 0xFFFF)))
    width = v.window()["size"][0]
    check(part(width / 2, 1), "top")
    check(part(1, 1), "corner")
    # The list of addresses may still be on its way out, and while it is there the whole window is the interface's.
    until("the maximize button is Windows' own", lambda: part(*v.box('[aria-label="Maximize"]')) == "maximize")
    check(part(*v.box('[aria-label="New tab"]')), "inside")
    # Well inside: the tabs grow and shrink with their names.
    free = next((x for x in range(200, int(width) - 150, 10) if all(part(x + away, 14) == "title" for away in (-40, 0, 40))), None)
    if not free:
        raise Failed("there is no place to take the window by")
    left, top, *_ = v.outside()
    v.drag((free, 14), (free + 60, 54))
    until("dragging it moves the window", lambda: v.outside()[0] > left + 30 and v.outside()[1] > top + 20)
    v.click(free, 14, times=2)
    until("a double click maximizes", lambda: v.window()["state"]["maximized"])


def test_windows(v):
    first = go(v, "/")
    press("ctrl+n")
    until("a second window", lambda: len(v.state()["windows"]) == 2 and v.window(1)["ready"])
    go(v, "/two", 1)
    v.shot("windows")
    v.call("tabs", window=v.window(0)["id"], cmd="open", url=site.url + "/asks", background=False, place=None)
    until("a tab to move", lambda: v.tab()["title"] == "Asks" and v.pane())
    moved = v.active()
    v.page("field.value = 'still here'", moved)
    v.call("tabs", window=v.window(0)["id"], cmd="move", tabs=[moved], place=dict(window=v.window(1)["id"], space=None, folder=None, before=None, pinned=False))
    until("it is in the other window", lambda: moved in [t["id"] for t in v.tabs(1)] and v.active(0) == first)
    v.call("tabs", window=v.window(1)["id"], cmd="activate", tab=moved)
    until("with its page as it was", lambda: v.pane(moved, 1) and v.page("field.value", moved) == "still here")
    v.call("tabs", window=v.window(1)["id"], cmd="detach", tabs=[moved], x=300, y=200)
    until("a window of its own", lambda: len(v.state()["windows"]) == 3 and v.pane(moved, 2))
    check(v.page("field.value", moved), "still here")
    # Its far side can be off the screen: a window taken out of another one opens under the mouse.
    user.SetWindowPos(v.window(2)["handle"], None, 0, 0, 0, 0, 1 | 4)
    until("the page is drawn there", lambda: v.color(*v.middle(moved, 2), 2) == (255, 255, 255))
    v.page("field.value = ''", moved)
    v.click_ui('[aria-label="Close"]', 2)
    until("it closes", lambda: len(v.state()["windows"]) == 2)
    press("ctrl+shift+t")
    until("and comes back whole", lambda: len(v.state()["windows"]) == 3)


def test_only_one_set_of_window_buttons(v):
    go(v, "/")
    width = int(v.window()["size"][0])
    v.ui("document.documentElement.style.visibility = 'hidden'")
    time.sleep(0.5)
    picture, (x, y) = v.shot("see-through"), v.screen(width - 160, 0)
    corner = picture.crop((x, y + 2, x + 140, y + 30)).convert("L")
    low, high = corner.getextrema()
    if high - low > 40:
        raise Failed("Windows draws its own buttons under the interface's")
    v.ui("document.documentElement.style.visibility = ''")
    v.click_page("#press")
    press("alt+space")
    menu = until("Alt+Space opens the window's menu", lambda: user.FindWindowW("#32768", None))
    check(bool(user.IsWindowVisible(menu)), True)
    press("esc")
    until("and Esc closes it", lambda: not user.FindWindowW("#32768", None))


def test_closing_the_last_tab_ends_it(v):
    go(v, "/")
    press("ctrl+w")
    v.process.wait(15)
    check(v.process.returncode, 0)


def test_a_screen_reader_finds_everything(v):
    import uiautomation as ui
    go(v, "/")
    window = ui.ControlFromHandle(v.window()["handle"])
    for name in ("New tab", "Address", "Press", "Next page"):
        if not window.Control(searchDepth=30, Name=name).Exists(10):
            raise Failed(f"a screen reader finds no {name!r}")


def test_recording_a_shortcut(v):
    go(v, "/")
    v.click_ui('[aria-label="Address"]')
    v.ui("window.keys = []; addEventListener('keydown', e => { keys.push(e.key); e.preventDefault(); e.stopPropagation() }, true)")
    v.call("keys", cmd="record", on=True)
    press("ctrl+t")
    until("the interface gets the key", lambda: "t" in v.ui("keys"))
    time.sleep(0.5)
    check(len(v.tabs()), 1)
    v.call("keys", cmd="record", on=False)
    press("ctrl+t")
    until("and then it is a shortcut again", lambda: len(v.tabs()) == 2)
    v.call("keys", cmd="run", command="tabs.new")
    until("a command without its shortcut", lambda: len(v.tabs()) == 3)
    try:
        v.call("keys", cmd="run", command="command.open")
        raise AssertionError("a command of the interface went in circles")
    except Failed:
        pass


def test_the_interface_has_its_own_size(v):
    go(v, "/")
    usual, x = v.window()["scale"], v.page("devicePixelRatio")
    v.call("settings", cmd="set", key="accessibility.textSize", value=150)
    until("the interface is larger", lambda: v.ui("devicePixelRatio") == 1.5 * usual and v.window()["scale"] == 1.5 * usual)
    until("the page fits", lambda: fits(v))
    check(v.page("devicePixelRatio"), x)
    v.click_page("#press")
    until("clicks in the page still meet", lambda: v.page("press.textContent") == "Pressed")
    v.shot("larger")
    v.click_ui('[aria-label="New tab"]')
    until("and in the interface", lambda: len(v.tabs()) == 2)
    v.stop()
    v.start()
    until("it stays", lambda: v.window()["ready"] and v.ui("devicePixelRatio") == 1.5 * usual)


def test_the_window_has_the_themes_colour_from_the_start(v):
    until("the interface has said what colour it has", v.drawn)
    time.sleep(1)
    v.call("window", cmd="dress", dark=False, page="#2060a0")
    time.sleep(1)
    left, top, right, bottom = v.outside()
    at = (left + right) // 2, (top + bottom) // 2
    v.stop()
    seen = []
    v.process = subprocess.Popen([v.exe, "--profile", str(v.folder)], env=v.env)
    end = time.time() + 15
    while time.time() < end and (32, 96, 160) not in seen:
        seen.append(ImageGrab.grab((at[0], at[1], at[0] + 1, at[1] + 1), all_screens=True).convert("RGB").getpixel((0, 0)))
    v.connect()
    v.shot("colour")
    if (32, 96, 160) not in seen:
        raise Failed(f"seen before the interface came: {list(dict.fromkeys(seen))}")


def test_what_is_behind_the_interface(v):
    until("there is something behind it", lambda: v.drawn() and v.window()["state"]["backdrop"])
    v.call("settings", cmd="set", key="appearance.material", value="none")
    until("nothing", lambda: not v.window()["state"]["backdrop"])
    v.call("settings", cmd="set", key="appearance.material", value="acrylic")
    until("acrylic", lambda: v.window()["state"]["backdrop"])
    dark, kind = ctypes.c_int(), ctypes.c_int()
    for on in (False, True):
        v.call("window", cmd="dress", dark=on, page="#ffffff")
        ctypes.windll.dwmapi.DwmGetWindowAttribute(v.window()["handle"], 20, ctypes.byref(dark), 4)
        check(bool(dark.value), on)
    ctypes.windll.dwmapi.DwmGetWindowAttribute(v.window()["handle"], 38, ctypes.byref(kind), 4)
    check(kind.value, 3)


def test_a_page_grows_out_of_its_card_without_a_rim(v):
    """What lies behind the window is made light here, and everything in front is dark: a rim would be a light line."""
    site.pages["/dark"] = "<title>Dark</title><style>html{background:#301040}</style>"
    go(v, "/dark")
    v.call("settings", cmd="set", key="appearance.material", value="none")
    v.call("window", cmd="dress", dark=False, page="#ffffff")
    v.move(*v.middle())
    time.sleep(1)
    (left, top), (right, bottom) = v.screen(0, 80), v.screen(*v.window()["size"])
    line = bytes([255]) * 60

    def lines(picture):
        light = picture.convert("L").point(lambda l: 255 if l > 190 else 0)
        return sum(line in part.tobytes()[at * part.width:(at + 1) * part.width] for part in (light, light.transpose(Image.Transpose.TRANSPOSE)) for at in range(part.height))

    def film(does):
        does()
        seen, end = [], time.time() + 0.9
        while time.time() < end:
            seen.append(ImageGrab.grab((left, top, right, bottom), all_screens=True).convert("RGB"))
        return seen

    worst, count, most = None, 0, 0
    for _ in range(4):
        for does in (lambda: v.click_ui('button[aria-label="All tabs"]'), lambda: press("esc")):
            seen = film(does)
            count += len(seen)
            still = lines(seen[-1])
            for picture in seen:
                if (now := lines(picture) - still) > most:
                    most, worst = now, picture
            time.sleep(0.3)
    print(f"      {count} pictures of pages growing and shrinking, at most {most} light lines more than at rest", flush=True)
    if worst:
        SHOTS.mkdir(parents=True, exist_ok=True)
        worst.save(SHOTS / "rim.png")
    check(most, 0)


def test_the_icons_are_in_the_program(exe):
    check(ctypes.windll.shell32.ExtractIconExW(str(exe), -1, None, None, 0), 3)


def test_the_interface_may_paste(v):
    go(v, "/")
    subprocess.run("clip", input="otters", text=True, check=True)
    v.click_ui('[aria-label="Address"]')
    check(v.ui("navigator.clipboard.readText()"), "otters")
    check(v.page("navigator.clipboard.readText().catch(e => e.name)"), "NotAllowedError")


def test_the_interface_never_asks_the_network(exe):
    """Needs an administrator: for a moment it says in Windows' own list of names who `vanta.ui` is."""
    asked = []
    # Somebody could own that name on the internet. Here it is this trap, for every program on this computer.
    hosts = pathlib.Path(os.environ["SystemRoot"], "System32/drivers/etc/hosts")
    before = hosts.read_text()
    trap = socket.create_server(("127.0.0.1", 443))

    def wait():
        while True:
            try:
                asked.append(trap.accept()[0].close())
            except OSError:
                return

    threading.Thread(target=wait, daemon=True).start()
    hosts.write_text(before + "\n127.0.0.1 vanta.ui\n")
    try:
        socket.create_connection(("vanta.ui", 443)).close()
        until("the trap works", lambda: asked)
        asked.clear()
        never_asks(exe, asked)
    finally:
        hosts.write_text(before)
        trap.close()


def never_asks(exe, asked):
    with Vanta(exe, name="test_the_interface_never_asks_the_network") as v:
        until("it is ready", lambda: v.window()["ready"])
        paths = ["/nothing", "/favicon/none", "/thumb/none", "/wallpaper/none", "/index.html/x", "/..%2f..%2fvanta.db", "/?x=/../nothing/../../y"]
        answers = v.ui(f"Promise.all({json.dumps(paths)}.map(p => fetch(p).then(r => [r.status, (r.headers.get('content-security-policy') ?? '').slice(0, 18)], e => String(e))))")
        check(answers[:-1], [[404, "default-src 'none'"]] * (len(paths) - 1))
        check(answers[-1], [200, "default-src 'none'"])
        check(v.ui("fetch('/nothing', { method: 'POST', body: 'x' }).then(r => r.status, String)"), 404)
        check(v.ui("new Promise(done => { const i = new Image(); i.onload = () => done('there'); i.onerror = () => done('refused'); i.src = '/nothing.png' })"), "refused")
        # And nothing else on the internet either.
        refused = v.ui(f"fetch('{site.url}/two', {{ mode: 'no-cors' }}).then(() => 'read', () => 'refused')")
        check([refused, asked], ["refused", []])
        # A website can't see whether somebody answers to that name either.
        go(v, "/two")
        check(v.page("fetch('https://vanta.ui/', { mode: 'no-cors' }).then(() => 'read', () => 'refused')"), "refused")
        time.sleep(1)
        check(asked, [])

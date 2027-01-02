"""The window itself, tabs, and several windows."""
import ctypes, time
from test_pages import go
from site_pages import site
from vanta import Failed, check, press, until, user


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
    check(part(*v.box('[aria-label="Maximize"]')), "maximize")
    check(part(*v.box('[aria-label="New tab"]')), "inside")
    free = next((x for x in range(200, int(width) - 150, 10) if part(x, 14) == "title"), None)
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

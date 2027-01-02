"""What a person does with a page."""
import time
from site_pages import STYLE, site
from vanta import Failed, check, press, until, write


def go(v, path, at=0):
    """Types an address and waits for the page."""
    url = path if "://" in path else site.url + path
    v.click_ui('[aria-label="Address"]', at)
    press("ctrl+a")
    write(url)
    # Without what the address bar adds from the history.
    press("delete")
    press("enter")
    until(f"{path} loads", lambda: v.tab(at=at)["url"].startswith(url) and not v.tab(at=at)["loading"] and v.pane(at=at))
    return v.active(at)


def test_a_page_loads_and_says_what_it_is(v):
    go(v, "/")
    until("its colour arrives", lambda: v.tab()["color"])
    tab = until("its icon arrives", lambda: v.tab()["icon"] and v.tab())
    check(tab["title"], "Home page")
    check(tab["security"], "notSecure")
    check(tab["color"], "#123456")
    check(v.ui(f"fetch({tab['icon']!r}).then(r => r.headers.get('content-type'))"), "image/png")
    v.shot("page")


def test_a_real_website(v):
    go(v, "https://example.com/")
    check(v.tab()["title"], "Example Domain")
    until("it is secure", lambda: v.tab()["security"] == "secure")
    v.shot("website")


def test_a_bad_certificate_is_told(v):
    v.click_ui('[aria-label="Address"]')
    write("https://expired.badssl.com/")
    press("enter")
    until("it is marked", lambda: v.tab()["security"] == "broken", 30)


def test_mouse_and_keyboard_in_the_page(v):
    go(v, "/")
    v.click_page("#field")
    write("Hello wörld")
    until("it is typed", lambda: v.page("field.value") == "Hello wörld")
    v.click_page("#press")
    until("the button is pressed", lambda: v.page("press.textContent") == "Pressed")
    v.wheel(*v.in_page("#words"), -3)
    until("it scrolls", lambda: v.page("scrollY") > 100)
    v.wheel(*v.middle(), 20)
    until("it scrolls back", lambda: v.page("scrollY") == 0)
    v.click(v.pane()["x"] + 30, v.in_page("#words")[1], times=2)
    until("a word is selected", lambda: v.page("getSelection().toString().trim()") == "Some")
    x, y = v.in_page("#words")
    v.click(x + 300, y)
    v.drag((v.pane()["x"] + 13, y), (v.pane()["x"] + 100, y))
    until("words are selected by dragging", lambda: v.page("getSelection().toString()").startswith("Some wo"))


def test_every_mouse_button(v):
    go(v, "/")
    x, y = v.middle()
    v.page("seen.length = 0")
    v.click(x, y, button="middle")
    until("the middle button", lambda: {"mousedown:1:", "mouseup:1:"} <= set(v.page("seen")))
    v.move(x, y + 90)
    until("the page scrolls by itself", lambda: v.page("scrollY") > 50)
    v.click(x, y + 90)
    time.sleep(0.3)
    stopped = v.page("scrollY")
    time.sleep(0.3)
    check(v.page("scrollY"), stopped)
    v.page("scrollTo(0, 0)")
    v.click(x, y, button="right")
    until("the right button", lambda: "contextmenu:2:" in v.page("seen"))
    until("a menu", lambda: v.ui("!!document.querySelector('[role=menu]')"))
    time.sleep(0.5)
    v.shot("menu")
    press("esc")
    until("it closes", lambda: not v.ui("!!document.querySelector('[role=menu]')"))
    v.click_page("#next")
    until("the link opens", lambda: v.tab()["title"] == "Second page")
    v.click(*v.middle(), button="back")
    until("the back button goes back", lambda: v.tab()["title"] == "Home page")
    v.click(*v.middle(), button="forward")
    until("the forward button goes forward", lambda: v.tab()["title"] == "Second page")


def test_touch(v):
    go(v, "/")
    v.tap(*v.in_page("#press"))
    until("a finger presses the button", lambda: v.page("press.textContent") == "Pressed")
    check("touchstart::press" in v.page("seen"), True)


def test_back_forward_reload_stop(v):
    go(v, "/")
    v.click_page("#next")
    until("the link opens", lambda: v.tab()["title"] == "Second page" and v.tab()["canBack"])
    press("alt+left")
    until("back", lambda: v.tab()["title"] == "Home page" and v.tab()["canForward"])
    press("alt+right")
    until("forward", lambda: v.tab()["title"] == "Second page")
    before = site.asked.count("/two")
    press("ctrl+r")
    until("reload", lambda: site.asked.count("/two") > before)
    v.call("tabs", cmd="navigate", tab=v.active(), url=site.url + "/slow")
    until("it starts loading", lambda: v.tab()["loading"])
    v.call("tabs", cmd="stop", tab=v.active())
    until("it stops", lambda: not v.tab()["loading"])


def test_something_over_the_page_takes_the_mouse(v):
    go(v, "/")
    x, y = v.middle()
    window, pane = v.window(), v.pane()
    # What the interface does for a toast: draw it, and say where it is.
    v.ui(f"""(() => {{ const d = document.createElement('button'); d.id = 'over'; d.textContent = 'Over the page';
        Object.assign(d.style, {{position:'fixed', left:'{x - 80}px', top:'{y - 30}px', width:'160px', height:'60px', zIndex:99, pointerEvents:'auto'}});
        d.onclick = () => d.dataset.hit = 1; document.body.append(d) }})()""")
    report = dict(width=window["size"][0], height=window["size"][1], modal=False, drag=[], noDrag=[], maximize=None,
                  panes=[dict(tab=v.active(), rect=pane, radius=10, opacity=1)])
    v.call("window", cmd="layout", report={**report, "over": [dict(x=x - 80, y=y - 30, w=160, h=60)]})
    v.page("seen.length = 0")
    v.shot("over")
    v.click(x, y)
    until("the interface gets the click", lambda: v.ui("document.getElementById('over').dataset.hit") == "1")
    check(v.page("seen"), [])
    v.click(x, y + 80)
    until("beside it the page does", lambda: "click:0:" in v.page("seen"))
    v.page("seen.length = 0")
    v.call("window", cmd="layout", report={**report, "over": [], "modal": True})
    v.click(x, y + 80)
    time.sleep(0.3)
    check(v.page("seen"), [])
    v.ui("document.getElementById('over').remove()")
    v.call("window", cmd="layout", report={**report, "over": []})
    v.click(x, y)
    until("the page gets the mouse back", lambda: "click:0:" in v.page("seen"))


def test_a_live_preview(v):
    moving = go(v, "/moves")
    press("ctrl+t")
    until("another tab", lambda: len(v.tabs()) == 2)
    go(v, "/two")
    until("a last picture is there", lambda: v.ui(f"fetch('/thumb/{moving}').then(r => r.ok && r.headers.get('content-type'))") == "image/jpeg")
    until("the first one rests", lambda: v.page("document.hidden", moving))
    window, pane, own = v.window(), v.pane(), v.page("innerWidth", moving)
    card = dict(x=pane["x"] + 60, y=pane["y"] + 120, w=320, h=180)
    report = dict(width=window["size"][0], height=window["size"][1], modal=False, drag=[], noDrag=[], maximize=None,
                  panes=[dict(tab=v.active(), rect=pane, radius=10, opacity=1)])
    v.call("window", cmd="layout", report={**report, "over": [card], "previews": [dict(tab=moving, rect=card, radius=12, opacity=1)]})
    until("it runs again", lambda: not v.page("document.hidden", moving))
    time.sleep(0.5)
    def look(name):
        picture, (x, y) = v.shot(name), v.screen(card["x"], card["y"])
        scale = window["scale"]
        return picture.crop((x, y, x + int(card["w"] * scale), y + int(card["h"] * scale)))
    first = look("preview-1")
    colors = {c for _, c in first.resize((64, 36), 0).getcolors()}
    if not any(c[0] > 200 and c[1] > 150 and c[2] < 80 for c in colors) or not any(max(c) < 90 for c in colors):
        raise Failed(f"the card doesn't show the whole page: {sorted(colors)[:8]}")
    time.sleep(0.25)
    check(first.tobytes() == look("preview-2").tobytes(), False)
    check(v.page("innerWidth", moving), own)
    v.call("window", cmd="layout", report={**report, "over": [], "previews": []})
    until("and rests when the card is gone", lambda: v.page("document.hidden", moving))


def test_tab_goes_from_the_interface_to_the_page_and_back(v):
    go(v, "/two")
    v.click_ui('[aria-label="Address"]')
    places = []
    for _ in range(40):
        press("tab")
        time.sleep(0.08)
        places.append("page" if "Page" in v.window()["focus"] else "interface")
    runs = [p for p, before in zip(places, [None] + places) if p != before]
    if runs[:3] != ["interface", "page", "interface"] and runs[:3] != ["page", "interface", "page"]:
        raise Failed(f"the keyboard went {places}")


def test_a_page_may_use_a_shortcut_first(v):
    go(v, "/keys")
    v.click_page("#field")
    press("ctrl+s")
    press("ctrl+m")
    until("the page sees both", lambda: v.page("keys") == ["s", "m"])
    until("the one it left does its work", lambda: v.tab()["muted"])
    time.sleep(0.5)
    v.click_page("#field")
    write("x")
    until("no dialog is in the way", lambda: v.page("field.value") == "x")
    press("ctrl+plus")
    until("zoom", lambda: v.tab()["zoom"] == 1.1)
    press("ctrl+0")
    until("normal size", lambda: v.tab()["zoom"] == 1)


def test_dragging(v):
    go(v, "/drag")
    site.asked.clear()

    def arrived():
        until("it is over the other", lambda: "/over" in site.asked)
        until("VANTA answers meanwhile", lambda: v.state()["windows"])

    v.drag(v.in_page("#thing"), v.in_page("#target"), steps=25, arrived=arrived)
    until("it is dropped", lambda: v.page("target.textContent") == "carried")


def test_a_page_in_full_screen(v):
    go(v, "/full")
    before = v.window()["size"]
    v.click_page("#full")
    until("the window covers the screen", lambda: v.window()["state"]["pageFullscreen"] and v.covers_screen())
    time.sleep(0.5)
    v.shot("fullscreen")
    press("esc")
    until("it is as before", lambda: not v.window()["state"]["pageFullscreen"] and v.window()["size"] == before)
    press("f11")
    until("F11 covers it too", lambda: v.window()["state"]["fullscreen"] and v.covers_screen())
    press("f11")
    until("and back", lambda: v.window()["size"] == before)


def test_full_screen_ends_with_its_page(v):
    """Or the next page has the whole screen, without an address, and can pretend to be anything."""
    first = go(v, "/fills")
    before = v.window()["size"]

    def fill():
        v.click_page("#full")
        until("the window covers the screen", lambda: v.window()["state"]["pageFullscreen"] and v.covers_screen())

    def whole(what):
        until(f"{what}: the window is as before", lambda: not v.window()["state"]["pageFullscreen"] and v.window()["size"] == before)
        v.box('[aria-label="Address"]')

    press("ctrl+t")
    go(v, "/full")
    fill()
    press("ctrl+w")
    whole("its tab is closed")
    check(v.active(), first)

    v.click_page("#there")
    until("a tab opens", lambda: len(v.tabs()) == 2 and v.tab()["title"] == "Leaves")
    fill()
    until("it closes itself", lambda: len(v.tabs()) == 1)
    whole("it closed itself")

    press("ctrl+t")
    tab = go(v, "/full")
    fill()
    press("ctrl+tab")
    until("another tab", lambda: v.active() == first)
    whole("another tab is in front")
    until("the page knows it too", lambda: v.page("document.fullscreenElement === null", tab))
    v.call("tabs", cmd="activate", tab=tab)
    until("it is in front again", lambda: v.pane(tab))
    time.sleep(0.5)
    whole("it came back")

    fill()
    press("f11")
    whole("F11")
    fill()
    v.kill_page(tab)
    whole("it broke down")


def test_an_address_that_never_arrives(v):
    """A page opens a tab for an address that answers with nothing, and writes its own page into the empty tab."""
    for button in ("#now", "#late"):
        opener = go(v, "/bait")
        v.click_page(button)
        tab = until("a tab opens", lambda: next((t["id"] for t in v.tabs() if t["id"] != opener), None))
        shown, end = set(), time.time() + 5
        while time.time() < end:
            now = v.tab(tab)
            shown.add((now["url"], now["security"]))
            shown.add((v.ui("document.querySelector('[aria-label=\"Address\"]').value"), now["title"]))
            time.sleep(0.05)
        print("      seen in the tab and the address bar:", shown, flush=True)
        check(v.page("lie.textContent", tab), "Sign in")
        v.shot("never-arrives")
        check([s for pair in shown for s in pair if s and ("127.0.0.1" in s or "nothing" in s)], [])
        check(v.tab(tab)["url"], "about:blank")
        v.call("tabs", cmd="close", tabs=[tab])
    # The same for a person who types it: the page that stays has its own address again.
    v.click_ui('[aria-label="Address"]')
    press("ctrl+a")
    write(site.url + "/nothing")
    press("delete")
    press("enter")
    until("it is asked for", lambda: site.asked[-1] == "/nothing")
    until("the address of what is there", lambda: v.tab()["url"] == site.url + "/bait" and not v.tab()["loading"])


def test_links_that_open_elsewhere(v):
    opener = go(v, "/opens")
    v.click_page("#tab")
    until("a tab opens", lambda: len(v.tabs()) == 2 and v.tab()["title"] == "Opened")
    check(v.tab()["id"] == opener, False)
    until("it reaches the page that opened it", lambda: v.page("heard.textContent", opener) == "hello from the other page")
    v.click_page("#bye")
    until("it closes itself", lambda: len(v.tabs()) == 1)
    v.click_page("#tab", button="middle")
    until("the middle button opens behind", lambda: len(v.tabs()) == 2 and v.active() == opener)
    until("and loads it", lambda: any(t["title"] == "Opened" for t in v.tabs()))


def test_a_popup_with_a_size(v):
    go(v, "/opens")
    v.click_page("#window")
    until("a window opens", lambda: len(v.state()["windows"]) == 2 and v.pane(at=1))
    until("with the page", lambda: v.tab(at=1)["title"] == "Opened")
    until("about as large as asked", lambda: abs(v.pane(at=1)["w"] - 420) < 40)
    v.shot("popup")
    v.click_page("#bye", at=1)
    until("it closes", lambda: len(v.state()["windows"]) == 1)


def test_nobody_asked_for_this_popup(v):
    go(v, "/opens#uninvited")
    time.sleep(1)
    check((len(v.tabs()), len(v.state()["windows"])), (1, 1))


def test_a_page_asks_before_it_closes(v):
    go(v, "/asks")
    v.click_page("#field")
    write("draft")
    press("ctrl+w")
    time.sleep(1.5)
    v.shot("leave")
    press("esc")
    until("the page stays", lambda: v.page("field.value") == "draft")
    v.call("tabs", cmd="open", url=None, background=True, place=None)
    press("ctrl+w")
    time.sleep(1.5)
    press("enter")
    until("the page closes", lambda: len(v.tabs()) == 1 and v.tab()["url"] == "vanta://newtab")


def test_sound_is_told(v):
    go(v, "/sound")
    v.click_page("#play")
    try:
        until("the tab plays", lambda: v.tab()["audible"])
    except Failed as error:
        raise Failed(f"{error}; the page's sound is {v.page('[a.state, a.currentTime, a.baseLatency]')}")
    v.click_page("#stop")
    until("it is quiet again", lambda: not v.tab()["audible"])


def test_a_broken_page_and_a_hung_one(v):
    go(v, "/")
    v.kill_page()
    until("the tab says so", lambda: v.tab().get("trouble") == "crashed")
    press("ctrl+r")
    until("reloading mends it", lambda: "trouble" not in v.tab() and v.page("document.title") == "Home page")


def test_sleep_and_unload(v):
    first = go(v, "/")
    v.click_page("#field")
    write("kept")
    time.sleep(0.3)
    press("ctrl+t")
    # It gets most of its height only when everything has loaded, as pages with pictures do.
    site.pages["/tall"] = f"<title>Tall</title>{STYLE}<div style='height:1500px'>Top</div><div id=late></div><script>onload = () => late.style.height = '3000px'</script>"
    second = go(v, "/tall")
    v.page("scrollTo(0, 2400)")
    press("ctrl+t")
    until("a third tab", lambda: v.tab()["url"] == "vanta://newtab")
    # The page one just left is still on for a moment, for its last picture, and then it can't sleep.
    until("the other pages are off the screen", lambda: {v.page("document.visibilityState", t) for t in (first, second)} == {"hidden"})
    v.ask("rest", minutes=2)
    until("unused tabs sleep", lambda: v.tab(first)["life"] == v.tab(second)["life"] == "asleep")
    v.ask("rest", minutes=300)
    until("the one without text is unloaded", lambda: v.tab(second)["life"] == "unloaded")
    check(v.tab(first)["life"], "asleep")
    v.call("tabs", cmd="activate", tab=first)
    until("it goes on where it was", lambda: v.page("field.value", first) == "kept")
    v.call("tabs", cmd="activate", tab=second)
    until("the other loads again", lambda: v.page("document.title", second) == "Tall")
    until("it is as far down as before", lambda: v.page("scrollY", second) == 2400)


def test_back_and_forward_after_a_rest(v):
    """The engine forgets where an unloaded tab has been. VANTA doesn't."""
    tab = go(v, "/")
    v.click_page("#next")
    until("the link opens", lambda: v.tab()["title"] == "Second page")
    go(v, "/keys")
    press("alt+left")
    until("back in the middle", lambda: v.tab()["title"] == "Second page" and v.tab()["canForward"])

    def rest():
        v.call("tabs", cmd="open", url=None, background=False, place=None)
        until("it is off the screen", lambda: v.page("document.visibilityState", tab) == "hidden")
        v.ask("rest", minutes=2)
        v.ask("rest", minutes=300)
        until("it is unloaded", lambda: v.tab(tab)["life"] == "unloaded")
        v.call("tabs", cmd="activate", tab=tab)

    def stands(title, back, forward):
        until(f"{title}, back {back}, forward {forward}", lambda: [v.tab()[k] for k in ("title", "canBack", "canForward", "loading")] == [title, back, forward, False])

    rest()
    stands("Second page", True, True)
    press("alt+left")
    stands("Home page", False, True)
    press("alt+right")
    stands("Second page", True, True)
    press("alt+right")
    stands("Keys", True, False)
    press("alt+left")
    stands("Second page", True, True)
    # Twice in a row, and from the middle to somewhere else: what came after it is gone then, what came before isn't.
    rest()
    stands("Second page", True, True)
    press("alt+left")
    stands("Home page", False, True)
    v.click_page("#next")
    stands("Second page", True, False)
    press("alt+left")
    stands("Home page", False, True)
    asked = [e["url"] for e in v.call("history", cmd="list", after=None, limit=50) if e["url"].startswith(site.url)]
    print("      in the history:", asked, flush=True)


def test_pages_that_hold_on_to_each_other_stay(v):
    """A page that waits for the one it opened, a sign-in for example, must still be there when it is done."""
    opener = go(v, "/opens")
    v.click_page("#tab")
    until("a tab opens", lambda: len(v.tabs()) == 2 and v.tab()["title"] == "Opened")
    opened = v.active()
    v.call("tabs", cmd="open", url=None, background=False, place=None)
    until("the other pages are off the screen", lambda: {v.page("document.visibilityState", t) for t in (opener, opened)} == {"hidden"})
    v.ask("rest", minutes=300)
    until("they sleep", lambda: v.tab(opener)["life"] == v.tab(opened)["life"] == "asleep")
    v.ask("rest", minutes=300)
    time.sleep(0.5)
    check([v.tab(opener)["life"], v.tab(opened)["life"]], ["asleep", "asleep"])
    v.call("tabs", cmd="close", tabs=[opened])
    v.call("tabs", cmd="activate", tab=opener)
    until("it is awake", lambda: v.tab(opener)["life"] == "awake" and v.pane(opener))
    v.call("tabs", cmd="open", url=None, background=False, place=None)
    until("it is off the screen", lambda: v.page("document.visibilityState", opener) == "hidden")
    v.ask("rest", minutes=300)
    until("alone it is unloaded", lambda: v.tab(opener)["life"] == "unloaded")


def test_words_in_a_frame_in_a_frame_keep_a_page(v):
    """A card number is typed into the frame of a bank inside the frame of a shop's helper."""
    full = "style='position:fixed;inset:0;width:100%;height:100%;border:0'"
    site.pages["/deepest"] = f"<input id=field {full}>"
    site.pages["/deeper"] = f"<iframe src='/deepest' {full}></iframe>"
    site.pages["/shop"] = f"<title>Shop</title>{STYLE}<iframe id=pay src='/deeper' width=400 height=120></iframe>"
    tab = go(v, "/shop")
    v.click_page("#pay")
    write("4111")
    until("it is typed", lambda: v.page("pay.contentDocument.querySelector('iframe').contentDocument.getElementById('field').value") == "4111")
    time.sleep(1)
    v.call("tabs", cmd="open", url=None, background=False, place=None)
    until("it is off the screen", lambda: v.page("document.visibilityState", tab) == "hidden")
    v.ask("rest", minutes=300)
    until("it sleeps", lambda: v.tab(tab)["life"] == "asleep")
    v.ask("rest", minutes=300)
    time.sleep(0.5)
    check(v.tab(tab)["life"], "asleep")


def test_finding_words(v):
    site.pages["/words"] = f"<title>Words</title>{STYLE}<p>An otter and an OTTER.</p><div style='height:3000px'></div><p id=last>The otters are far below.</p>"
    tab = go(v, "/words")
    v.ui("window.found = []; chrome.webview.addEventListener('message', e => e.data.ev === 'find.state' && found.push(e.data.data))")

    def start(text, case=False, whole=False):
        v.call("find", cmd="start", tab=tab, text=text, matchCase=case, wholeWord=whole)

    def seen(count, at):
        until(f"{at} of {count}", lambda: v.ui("found.at(-1)") == {"tab": tab, "count": count, "at": at})

    v.click_ui('[aria-label="Address"]')
    start("ott")
    start("otter")
    seen(3, 1)
    check(v.ui("document.hasFocus()"), True)
    time.sleep(0.3)
    v.shot("find")
    v.call("find", cmd="next", tab=tab)
    v.call("find", cmd="next", tab=tab)
    seen(3, 3)
    until("the last place is in view", lambda: v.page("last.getBoundingClientRect().y < innerHeight"))
    v.call("find", cmd="next", tab=tab)
    seen(3, 1)
    v.call("find", cmd="previous", tab=tab)
    seen(3, 3)
    start("otter", case=True)
    until("only the same letters", lambda: v.ui("found.at(-1).count") == 2)
    start("otter", whole=True)
    until("only whole words", lambda: v.ui("found.at(-1).count") == 2)
    start("heron")
    seen(0, 0)
    start("otter")
    until("found again", lambda: v.ui("found.at(-1).count") == 3)
    v.call("find", cmd="stop", tab=tab)
    seen(0, 0)
    start("otter")
    until("found again", lambda: v.ui("found.at(-1).count") == 3)
    go(v, "/two")
    seen(0, 0)
    try:
        v.call("find", cmd="next", tab=tab)
    except Failed:
        return
    raise Failed("the search went on in another page")


def test_ctrl_f_opens_the_find_bar(v):
    site.pages["/words"] = f"<title>Words</title>{STYLE}<p>An otter and an OTTER.</p><div style='height:3000px'></div><p id=last>The otters are far below.</p>"
    go(v, "/words")
    v.click_page("p")
    press("ctrl+f")
    until("the bar has the keyboard", lambda: v.ui("document.activeElement?.ariaLabel") == "Words to find")
    write("otter")
    until("it says how many", lambda: "3" in (v.ui("document.querySelector('.f-bar output')?.textContent") or ""))
    time.sleep(0.4)
    v.shot("find-bar")
    press("enter")
    press("enter")
    until("the last place is in view", lambda: v.page("last.getBoundingClientRect().y < innerHeight"))
    press("esc")
    until("the bar is gone", lambda: not v.ui("!!document.querySelector('.f-bar')"))
    until("the page has the keyboard again", lambda: v.page("document.hasFocus()"))


def pick(v, selector, label):
    """Opens the page's menu there and clicks a line of it."""
    v.click_page(selector, button="right")
    until("the page's menu", lambda: v.ui("!!document.querySelector('[role=menu]')"))
    time.sleep(0.4)
    print("      the menu:", v.ui("[...document.querySelectorAll('[role=menu] [data-line]')].map(e => e.dataset.line)"), flush=True)
    v.shot("menu-of-a-page")
    v.click_ui(f'[role=menu] [data-line="{label}"]')
    until("the menu closes", lambda: not v.ui("!!document.querySelector('[role=menu]')"))


def test_the_menu_of_a_page(v):
    site.pages["/find"] = f"<title>Results</title>{STYLE}<p>Results"
    v.call("settings", cmd="set", key="search.engines", value=[{"id": "own", "name": "Own & new", "keyword": "", "url": site.url + "/find?q=%s", "suggest": ""}])
    v.call("settings", cmd="set", key="search.engine", value="own")
    first = go(v, "/")
    v.page("getSelection().selectAllChildren(words)")
    pick(v, "#words", "Search for “Some words to select here”")
    until("the results in a tab", lambda: v.tab()["title"] == "Results")
    check(v.tab()["url"], site.url + "/find?q=Some%20words%20to%20select%20here")
    v.call("tabs", cmd="close", tabs=[v.active()])
    until("back", lambda: v.active() == first and v.pane())

    v.page("getSelection().removeAllRanges()")
    pick(v, "#next", "Open link in a new tab")
    until("the link in another tab", lambda: any(t["title"] == "Second page" for t in v.tabs()))
    check([len(v.tabs()), v.active()], [2, first])
    until("the keyboard is the page's again", lambda: v.page("document.hasFocus()"))
    pick(v, "#next", "Open link in a Ghost window")
    until("the link in a Ghost window", lambda: len(v.state()["windows"]) == 2 and v.window(1)["state"]["ghost"] and v.tab(at=1)["title"] == "Second page")

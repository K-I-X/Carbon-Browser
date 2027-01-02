"""History, bookmarks and what the address bar makes of them."""
import time

from site_pages import site
from test_pages import go
from vanta import Failed, check, press, until


def visits(v, **more):
    return v.call("history", **{"cmd": "list", "after": None, "limit": 50, **more})


def refused(v, *args, **more):
    try:
        v.call(*args, **more)
    except Failed as error:
        return str(error)
    raise AssertionError(f"{args} {more} was accepted")


def test_history(v):
    go(v, "/")
    v.click_page("#next")
    until("the link opens", lambda: v.tab()["title"] == "Second page")
    press("ctrl+r")
    press("alt+left")
    until("back", lambda: v.tab()["title"] == "Home page")
    v.page("history.pushState(0, '', '/?inside')")
    until("a step inside the page", lambda: v.tab()["url"].endswith("?inside"))
    here = site.url
    # Neither loading again nor going back is another visit.
    wanted = [here + "/?inside", here + "/two", here + "/"]
    until("the visits are kept", lambda: [x["url"] for x in visits(v)] == wanted)
    until("with their titles", lambda: [x["title"] for x in visits(v)][1:] == ["Second page", "Home page"])
    until("and the icon", lambda: visits(v)[2]["icon"])
    check([x["url"] for x in visits(v, limit=1, after=visits(v, limit=1)[0])], wanted[1:2])
    check([x["url"] for x in visits(v, cmd="search", text="second")], wanted[1:2])

    found = v.call("address", cmd="suggest", text="second pa", complete=True)["items"]
    check([i["url"] for i in found if i["kind"] == "history"], wanted[1:2])

    press("ctrl+shift+n")
    until("a Ghost window", lambda: len(v.state()["windows"]) == 2 and v.window(1)["ready"])
    go(v, "/two?ghost", 1)
    time.sleep(1)
    check(len(visits(v)), 3)

    v.stop()
    v.start()
    until("it is ready", lambda: v.window()["ready"])
    until("the page is back", lambda: v.state()["firstPage"])
    time.sleep(1)
    check([x["url"] for x in visits(v)], wanted)
    v.call("history", cmd="delete", visits=[visits(v)[1]["id"]])
    check([x["url"] for x in visits(v)], wanted[::2])
    v.call("history", cmd="clear", **{"from": 0, "to": None})
    check(visits(v), [])


def test_bookmarks(v):
    until("it is ready", lambda: v.window()["ready"])
    v.ui("window.heard = 0; chrome.webview.addEventListener('message', e => heard += e.data.ev === 'bookmarks.changed')")

    def save(title, url=None, parent="bar", id=""):
        return v.call("bookmarks", cmd="save", bookmark={"id": id, "title": title, "url": url, "parent": parent})

    def names(parent="bar"):
        return [b["title"] for b in v.call("bookmarks", cmd="all") if b["parent"] == parent]

    otters = save("Otters", "https://example.com/otters")
    save("Herons", "https://example.com/herons")
    folder = save("Rivers")
    check(names(), ["Otters", "Herons", "Rivers"])
    check(otters["added"] > 1.7e12, True)
    save("Sea otters", "https://example.com/otters", id=otters["id"])
    v.call("bookmarks", cmd="move", ids=[otters["id"]], parent=folder["id"], before=None)
    check([names(), names(folder["id"])], [["Herons", "Rivers"], ["Sea otters"]])

    found = v.call("address", cmd="suggest", text="sea ott", complete=True)["items"]
    check([i["url"] for i in found if i["kind"] == "bookmark"], ["https://example.com/otters"])

    undo = v.call("bookmarks", cmd="remove", ids=[folder["id"]])
    check([names(), names(folder["id"])], [["Herons"], []])
    v.call("bookmarks", cmd="putBack", removed=undo)
    check([names(), names(folder["id"])], [["Herons", "Rivers"], ["Sea otters"]])
    refused(v, "bookmarks", cmd="putBack", removed=undo)
    refused(v, "bookmarks", cmd="remove", ids=["bar"])
    until("the interface hears of every change", lambda: v.ui("heard") == 7)

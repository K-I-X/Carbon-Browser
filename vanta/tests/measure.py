"""measure.py <VANTA.exe with qa> <the released VANTA.exe>: size, start and memory, measured on this computer, not promised."""
import ctypes, os, pathlib, statistics, sys, tempfile, time
from ctypes import wintypes as w

from site_pages import site
from test_pages import go
from vanta import Vanta, first_start, press, until

kernel = ctypes.WinDLL("kernel32", use_last_error=True)
kernel.OpenProcess.restype = w.HANDLE
psapi = ctypes.WinDLL("psapi")


class Counters(ctypes.Structure):
    _fields_ = [("cb", w.DWORD), ("faults", w.DWORD)] + [(n, ctypes.c_size_t) for n in (
        "peak", "working", "qpp", "qp", "qpnp", "qnp", "pagefile", "peakpage", "private", "here")] + [("shared", ctypes.c_uint64)]


def memory(v):
    """Of the program and every engine process: what they hold in the computer's memory for themselves, as the task manager
    shows it, and what Windows has promised them, part of which lies compressed or on the disk."""
    ids = [v.process.pid] + [id for id, _ in v.state()["engine"]]
    here, promised = [], []
    for id in ids:
        handle = kernel.OpenProcess(0x1000, False, id)
        counters = Counters(cb=ctypes.sizeof(Counters))
        if handle and psapi.GetProcessMemoryInfo(w.HANDLE(handle), ctypes.byref(counters), counters.cb):
            here.append(counters.here / 1e6)
            promised.append(counters.private / 1e6)
        kernel.CloseHandle(w.HANDLE(handle))
    return f"{sum(here):.0f} MB in use, {sum(promised):.0f} MB promised, in {len(here)} processes (VANTA.exe itself {here[0]:.0f} MB)"


exe, released = sys.argv[1:3]
first_start(exe)
print(f"VANTA.exe: {pathlib.Path(released).stat().st_size / 1e6:.1f} MB")

def starts(name, opens):
    """Five starts, each with what was open the last time. The first one of a folder is left out: its engine's files are new."""
    interface, page, folder = [], [], tempfile.mkdtemp(prefix="vanta-measure-")
    for n in range(6):
        with Vanta(exe, folder=folder) as v:
            until("it starts", lambda: v.state()["firstInterface"])
            if n:
                if opens:
                    page.append(until("the page shows", lambda: v.state()["firstPage"]))
                interface.append(v.state()["firstInterface"])
                if interface[-1] > 1000:
                    print("      a slow one:", [(what, round(at)) for what, at in v.state()["phases"]])
            elif opens:
                go(v, opens)
            paints = "performance.getEntriesByType('paint').map(p => p.name + ' ' + Math.round(p.startTime))"
            time.sleep(1)
            last = v.ui(f"[...{paints}, 'loaded ' + Math.round(performance.getEntriesByType('navigation')[0].loadEventEnd)]")
    print(f"Start with {name}, to the first interface frame: {statistics.median(interface):.0f} ms (middle of {[round(t) for t in interface]}; inside the interface: {last})")
    if opens:
        print(f"Start with {name}, to its first content: {statistics.median(page):.0f} ms ({[round(t) for t in page]})")


starts("a website", "/two")
starts("a new tab", "")

# Real pages, each of another article, so that none can share what another has loaded.
ARTICLES = ["Kuwait", "Lighthouse", "Falcon", "Pearl", "Astrolabe", "Dhow", "Coffee", "Volcano", "Typography", "Glacier"]


def open_all(v):
    for n, name in enumerate(ARTICLES):
        if n:
            press("ctrl+t")
            until("a tab", lambda: len(v.tabs()) == n + 1)
        v.call("tabs", cmd="navigate", tab=v.active(), url="https://en.wikipedia.org/wiki/" + name)
        until("the article", lambda: v.tab().get("stage") == "complete", 60)
        if not n:
            time.sleep(5)
            print("Memory with 1 tab:", memory(v))
    time.sleep(15)


os.environ["VANTA_QA_GREEDY"] = "1"
with Vanta(exe) as v:
    open_all(v)
    print("Memory with 10 tabs, those out of sight not told to save any:", memory(v))
del os.environ["VANTA_QA_GREEDY"]
with Vanta(exe) as v:
    open_all(v)
    print("Memory with 10 tabs, those out of sight told to save, as VANTA does:", memory(v))
    first = v.tabs()[0]["id"]
    for minutes, life in ((2, "asleep"), (300, "unloaded")):
        v.ask("rest", minutes=minutes)
        rested = lambda: [t["life"] for t in v.tabs()].count(life)
        until(f"9 tabs are {life}", lambda: rested() == 9)
        time.sleep(15)
        print(f"Memory with 10 tabs, 9 of them {life}:", memory(v))
        began = time.time()
        v.call("tabs", cmd="activate", tab=first if life == "asleep" else v.tabs()[1]["id"])
        until("it is readable", lambda: v.tab()["life"] == "awake" and v.tab().get("stage") in ("readable", "complete"), 60)
        print(f"Opening one that was {life}: {(time.time() - began) * 1000:.0f} ms until it can be read")

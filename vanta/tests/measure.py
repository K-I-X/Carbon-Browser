"""measure.py <VANTA.exe with qa> <the released VANTA.exe>: size, start and memory, measured on this computer, not promised."""
import ctypes, pathlib, statistics, sys, tempfile, time
from ctypes import wintypes as w

from site_pages import site
from test_pages import go
from vanta import Vanta, first_start, press, until

kernel = ctypes.WinDLL("kernel32", use_last_error=True)
kernel.OpenProcess.restype = w.HANDLE
psapi = ctypes.WinDLL("psapi")


class Counters(ctypes.Structure):
    _fields_ = [("cb", w.DWORD), ("faults", w.DWORD)] + [(n, ctypes.c_size_t) for n in (
        "peak", "working", "qpp", "qp", "qpnp", "qnp", "pagefile", "peakpage", "private")]


def memory(v):
    """Private bytes of the program and of every engine process, in MB, and how many processes that is."""
    ids = [v.process.pid] + [id for id, _ in v.state()["engine"]]
    total = []
    for id in ids:
        handle = kernel.OpenProcess(0x1000, False, id)
        counters = Counters(cb=ctypes.sizeof(Counters))
        if handle and psapi.GetProcessMemoryInfo(w.HANDLE(handle), ctypes.byref(counters), counters.cb):
            total.append(counters.private / 1e6)
        kernel.CloseHandle(w.HANDLE(handle))
    return f"{sum(total):.0f} MB in {len(total)} processes (VANTA.exe itself {total[0]:.0f} MB)"


exe, released = sys.argv[1:3]
first_start(exe)
print(f"VANTA.exe: {pathlib.Path(released).stat().st_size / 1e6:.1f} MB")

interface, page, folder = [], [], tempfile.mkdtemp(prefix="vanta-measure-")
for _ in range(6):
    with Vanta(exe, folder=folder) as v:
        state = until("it starts", lambda: (s := v.state())["firstInterface"] and s)
        if len(v.tabs()) == 1 and v.tab()["url"] != site.url + "/two":
            go(v, "/two")
        else:
            page.append(until("the page shows", lambda: v.state()["firstPage"]))
            interface.append(state["firstInterface"])
        time.sleep(1)
print(f"Start to the first interface frame: {statistics.median(interface):.0f} ms (middle of {len(interface)}: {[round(t) for t in interface]})")
print(f"Start to the restored page's first content: {statistics.median(page):.0f} ms ({[round(t) for t in page]})")

with Vanta(exe) as v:
    go(v, "https://example.com/")
    time.sleep(5)
    print("Memory with 1 tab:", memory(v))
    for n in range(9):
        press("ctrl+t")
        until("a tab", lambda: len(v.tabs()) == n + 2)
        go(v, f"https://example.com/?{n}")
    time.sleep(5)
    print("Memory with 10 tabs, all awake:", memory(v))
    v.ask("rest", minutes=2)
    time.sleep(5)
    print("Memory with 10 tabs, 9 asleep:", memory(v))

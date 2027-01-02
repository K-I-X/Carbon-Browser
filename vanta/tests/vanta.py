"""Starts the program and does what a person does: moves the real mouse, presses real keys, looks at the real screen.

    with Vanta(exe) as v:
        v.click_ui('[aria-label="New tab"]')

Windows only. Needs Pillow and a program built with the feature `qa`. Coordinates are the interface's own pixels.
"""
import ctypes, http.server, json, os, pathlib, shutil, subprocess, sys, tempfile, threading, time
from ctypes import wintypes as w

from PIL import ImageGrab

user = ctypes.WinDLL("user32", use_last_error=True)
user.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))  # count in the same pixels as the program
user.FindWindowExW.argtypes = [w.HWND, w.HWND, w.LPCWSTR, w.LPCWSTR]
user.FindWindowExW.restype = user.FindWindowW.restype = w.HWND
user.PostMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
user.GetWindowTextW.argtypes = [w.HWND, w.LPWSTR, ctypes.c_int]
user.SendMessageW.restype = ctypes.c_ssize_t
user.SendMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
SHOTS = pathlib.Path(os.environ.get("VANTA_SHOTS", "shots"))
# The short names Windows also has for folders are nobody's answer to where a file is.
tempfile.tempdir = os.path.realpath(tempfile.gettempdir())
# What VANTA has kept after its very first start (see `first_start`).
USED = pathlib.Path(tempfile.mkdtemp(prefix="vanta-used-"))


class Failed(Exception):
    pass


def check(value, wanted):
    if value != wanted:
        raise Failed(f"{value!r} should be {wanted!r}")


class Mouse(ctypes.Structure):
    _fields_ = [("dx", w.LONG), ("dy", w.LONG), ("data", w.DWORD), ("flags", w.DWORD), ("time", w.DWORD), ("extra", ctypes.c_size_t)]


class Key(ctypes.Structure):
    _fields_ = [("vk", w.WORD), ("scan", w.WORD), ("flags", w.DWORD), ("time", w.DWORD), ("extra", ctypes.c_size_t)]


class Input(ctypes.Structure):
    class Of(ctypes.Union):
        _fields_ = [("mouse", Mouse), ("key", Key)]

    _fields_ = [("type", w.DWORD), ("of", Of)]


class Pointer(ctypes.Structure):
    _fields_ = [("type", w.DWORD), ("id", w.DWORD), ("frame", w.DWORD), ("flags", w.DWORD), ("device", w.HANDLE), ("target", w.HWND),
                ("x", w.LONG), ("y", w.LONG), ("hx", w.LONG), ("hy", w.LONG), ("rawx", w.LONG), ("rawy", w.LONG), ("rawhx", w.LONG),
                ("rawhy", w.LONG), ("time", w.DWORD), ("history", w.DWORD), ("data", ctypes.c_int32), ("keys", w.DWORD),
                ("counter", ctypes.c_uint64), ("button", ctypes.c_int)]


class Touch(ctypes.Structure):
    _fields_ = [("pointer", Pointer), ("flags", ctypes.c_uint32), ("mask", ctypes.c_uint32), ("contact", w.RECT), ("raw", w.RECT),
                ("orientation", ctypes.c_uint32), ("pressure", ctypes.c_uint32)]


def send(*inputs):
    array = (Input * len(inputs))(*inputs)
    if user.SendInput(len(inputs), array, ctypes.sizeof(Input)) != len(inputs):
        raise Failed("Windows refused the input (is the desktop locked?)")


def mouse(flags, data=0):
    send(Input(0, Input.Of(mouse=Mouse(0, 0, data & 0xFFFFFFFF, flags, 0, 0))))


KEYS = {"ctrl": 0x11, "shift": 0x10, "alt": 0x12, "win": 0x5B, "tab": 9, "enter": 13, "esc": 27, "space": 32, "backspace": 8,
        "delete": 46, "plus": 0xBB, "minus": 0xBD, "left": 37, "up": 38, "right": 39, "down": 40, "home": 36, "end": 35, "pagedown": 34, "pageup": 33,
        **{f"f{n}": 0x6F + n for n in range(1, 13)}}
EXTENDED = {"left", "up", "right", "down", "home", "end", "pagedown", "pageup", "delete"}


def press(combination):
    """press("ctrl+shift+t")"""
    names = combination.lower().split("+")
    codes = [(KEYS.get(n) or user.VkKeyScanW(ord(n)) & 0xFF, 1 if n in EXTENDED else 0) for n in names]
    made = [Input(1, Input.Of(key=Key(c, user.MapVirtualKeyW(c, 0), e, 0, 0))) for c, e in codes]
    made += [Input(1, Input.Of(key=Key(c, user.MapVirtualKeyW(c, 0), e | 2, 0, 0))) for c, e in reversed(codes)]
    for one in made:
        send(one)
        time.sleep(0.01)


def write(text):
    for letter in text:
        for up in (0, 2):
            send(Input(1, Input.Of(key=Key(0, ord(letter), 4 | up, 0, 0))))
        time.sleep(0.005)


def until(what, check, seconds=15):
    """Waits for `check` to be true and returns what it returned."""
    end, last = time.time() + seconds, None
    while time.time() < end:
        try:
            value = check()
            if value:
                return value
        except Failed as error:
            last = error
        time.sleep(0.05)
    raise Failed(f"waited {seconds} s in vain: {what}" + (f" ({last})" if last else ""))


class Vanta:
    def __init__(self, exe, *args, folder=None, keep=False, name="failed", engine=""):
        self.exe, self.args, self.name = exe, args, name
        self.env = {**os.environ, "VANTA_QA_ENGINE": engine}
        self.log = self.last = ""
        self.keep = keep or folder is not None
        self.folder = pathlib.Path(folder or tempfile.mkdtemp(prefix="vanta-test-"))
        self.pipe = self.process = None
        if not any(self.folder.iterdir()):
            shutil.copytree(USED, self.folder, dirs_exist_ok=True)

    def __enter__(self):
        # A test before this one may have ended in the middle of a movement.
        mouse(4)
        return self.start()

    def __exit__(self, kind, *_):
        if kind:
            self.shot("BAD-" + self.name)
            try:
                state = self.state()
                self.last = f"phases: {state['phases']}\n" + "\n".join(
                    f"{w['focus']} {w['state']} {[(t['url'], t['title'], t['loading'], t.get('stage'), t['life']) for t in w['tabs']['tabs']]}\n{w['layout']}" for w in state["windows"])
            except (Failed, OSError):
                self.last = f"VANTA doesn't answer; it ended with {self.process.poll()}"
        self.stop()
        if kind:
            # Whatever is open on the desktop, the Start menu for example, must not take the next test's keys.
            press("esc")
        self.log = self.errors()
        if not self.keep:
            shutil.rmtree(self.folder, ignore_errors=True)

    def start(self, *more):
        self.process = subprocess.Popen([self.exe, "--profile", str(self.folder), *self.args, *more], env=self.env)
        self.connect()
        return self

    def connect(self):
        name = rf"\\.\pipe\vanta-qa-{self.process.pid}"

        def attempt():
            if self.process.poll() is not None:
                raise SystemExit(f"The program ended by itself with {self.process.returncode}\n{self.errors()}")
            try:
                return open(name, "r+b", buffering=0)
            except OSError:
                return None

        self.pipe = until("the test channel opens", attempt, 30)

    def stop(self):
        if self.process and self.process.poll() is None:
            try:
                self.ask("quit")
                self.process.wait(15)
            except (Failed, OSError, subprocess.TimeoutExpired):
                self.process.kill()
                self.process.wait()
        if self.pipe:
            self.pipe.close()
        self.pipe = None

    def errors(self):
        file = self.folder / "errors.log"
        return file.read_text("utf-8", "replace") if file.exists() else ""

    def ask(self, op, **more):
        if not self.pipe:
            raise Failed("VANTA has stopped answering")
        pipe, lines = self.pipe, []

        def talk():
            line = b""
            try:
                pipe.write((json.dumps({"op": op, **more}) + "\n").encode())
                while not line.endswith(b"\n"):
                    part = pipe.read(1 << 16)
                    if not part:
                        return
                    line += part
                lines.append(line)
            except OSError:
                pass

        talker = threading.Thread(target=talk, daemon=True)
        talker.start()
        talker.join(20)
        if talker.is_alive():
            self.pipe = None
            raise Failed(f"VANTA didn't answer {op!r} for 20 seconds")
        if not lines:
            raise Failed("the test channel closed")
        reply = json.loads(lines[0])
        if "err" in reply:
            raise Failed(f"{op}: {reply['err']}")
        return reply["ok"]

    def state(self):
        return self.ask("state")

    def window(self, at=0):
        windows = self.state()["windows"]
        if at >= len(windows):
            raise Failed(f"there is no window {at}")
        return windows[at]

    def kill_engine(self):
        """Ends Chromium's main process, as a crash does."""
        self.end_process(next(id for id, kind in self.state()["engine"] if kind == 0))

    def kill_page(self, tab=None):
        """Ends the process that runs the page."""
        self.ask("devtools", tab=tab or self.active(), method="Page.crash", args={})

    def end_process(self, id):
        subprocess.run(["taskkill", "/F", "/PID", str(id)], check=True, capture_output=True)

    def ui(self, script, window=""):
        return self.ask("ui", script=script, window=window)

    def tabs(self, at=0):
        return self.window(at)["tabs"]["tabs"]

    def tab(self, id=None, at=0):
        """A tab as the program knows it: the one in use, or the one with this id in any window."""
        if id:
            return next(t for w in self.state()["windows"] for t in w["tabs"]["tabs"] if t["id"] == id)
        window = self.window(at)
        return next((t for t in window["tabs"]["tabs"] if t["id"] == window["tabs"]["active"]), {"url": "", "loading": True})

    def page(self, script, tab=None):
        return self.ask("page", script=script, tab=tab or self.active())

    def active(self, at=0):
        return self.window(at)["tabs"]["active"]

    def call(self, area, window="", **args):
        return self.ask("call", area=area, args=args, window=window)

    # Places, in the interface's own pixels unless said otherwise.
    def screen(self, x, y, at=0):
        window = self.window(at)
        corner = w.POINT(0, 0)
        user.ClientToScreen(window["handle"], ctypes.byref(corner))
        return round(corner.x + x * window["scale"]), round(corner.y + y * window["scale"])

    def outside(self, at=0):
        """The whole window on the screen, its invisible edges included: left, top, right, bottom."""
        r = w.RECT()
        user.GetWindowRect(self.window(at)["handle"], ctypes.byref(r))
        return r.left, r.top, r.right, r.bottom

    def work_area(self):
        r = w.RECT()
        user.SystemParametersInfoW(0x30, 0, ctypes.byref(r), 0)
        return r.left, r.top, r.right, r.bottom

    def covers_screen(self, at=0):
        size, scale = self.window(at)["size"], self.window(at)["scale"]
        return (round(size[0] * scale), round(size[1] * scale)) == (user.GetSystemMetrics(0), user.GetSystemMetrics(1))

    def middle(self, tab=None, at=0):
        pane = until("the page is on screen", lambda: self.pane(tab, at))
        return pane["x"] + pane["w"] / 2, pane["y"] + pane["h"] * 0.7

    def pull(self, start, end, steps=15, arrived=None):
        """The mouse, pressed, from one point of the screen to another. `arrived` is called before letting go."""
        user.SetCursorPos(*start)
        mouse(1)
        time.sleep(0.1)
        mouse(2)
        for step in range(1, steps + 1):
            user.SetCursorPos(*(round(a + (b - a) * step / steps) for a, b in zip(start, end)))
            mouse(1)
            time.sleep(0.02)
        if arrived:
            arrived()
        mouse(4)
        time.sleep(0.05)

    def tap(self, x, y, at=0):
        """A finger."""
        x, y = self.screen(x, y, at)
        contact = Touch(Pointer(type=2, x=x, y=y, flags=0x10000 | 2 | 4), 0, 7, w.RECT(x - 4, y - 4, x + 4, y + 4), w.RECT(), 90, 512)
        user.InitializeTouchInjection(1, 1)
        for flags in (0x10000 | 2 | 4, 0x40000):
            contact.pointer.flags = flags
            if not user.InjectTouchInput(1, ctypes.byref(contact)):
                raise Failed(f"Windows refused the finger ({ctypes.get_last_error()})")
            time.sleep(0.05)

    def move(self, x, y, at=0):
        user.SetCursorPos(*self.screen(x, y, at))
        mouse(1)  # a real movement of nothing, so that the window hears of it
        time.sleep(0.03)

    def click(self, x, y, at=0, button="left", times=1):
        self.move(x, y, at)
        down, up, data = {"left": (2, 4, 0), "right": (8, 16, 0), "middle": (32, 64, 0), "back": (128, 256, 1), "forward": (128, 256, 2)}[button]
        for _ in range(times):
            mouse(down, data)
            time.sleep(0.03)
            mouse(up, data)
            time.sleep(0.03)

    def drag(self, start, end, at=0, steps=12, arrived=None):
        self.pull(self.screen(*start, at), self.screen(*end, at), steps, arrived)

    def wheel(self, x, y, turns, at=0, sideways=False):
        self.move(x, y, at)
        mouse(0x1000 if sideways else 0x800, turns * 120)
        time.sleep(0.05)

    def drawn(self, at=0):
        """The interface is there, not only its page."""
        return self.window(at)["ready"] and self.ui("!!document.querySelector('[aria-label=\"New tab\"]')", self.window(at)["id"])

    def box(self, selector, at=0):
        """The middle of something in the interface."""
        found = self.ui(
            f"(() => {{ const e = document.querySelector({json.dumps(selector)}); if (!e) return null;"
            "const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2] })()",
            self.window(at)["state"]["id"],
        )
        if not found:
            raise Failed(f"the interface has no {selector}")
        return found

    def click_ui(self, selector, at=0, **more):
        # When a person would: nothing lies over it any more and it has stopped moving.
        script = f"""(async () => {{ const e = document.querySelector({json.dumps(selector)}); if (!e) return null
            const middle = () => {{ const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2] }}, before = middle()
            await new Promise(done => setTimeout(done, 60))
            const now = middle(); return e.contains(document.elementFromPoint(...now)) && String(before) === String(now) && now }})()"""
        x, y = until(f"{selector} can be clicked", lambda: self.ui(script, self.window(at)["state"]["id"]))
        self.click(x, y, at, **more)

    def pane(self, tab=None, at=0):
        """Where a tab's page is: x, y, width, height."""
        tab = tab or self.active(at)
        return next((p["rect"] for p in self.window(at)["panes"] if p["tab"] == tab), None)

    def in_page(self, selector, tab=None, at=0):
        """The middle of something in a page, in the interface's pixels, where a person would see it: scrolled to, and standing still."""
        tab = tab or self.active(at)
        pane = until("the page is on screen", lambda: self.pane(tab, at))
        x, y = until(f"the page has {selector}", lambda: self.page(
            f"(async () => {{ const e = document.querySelector({json.dumps(selector)}); if (!e) return null;"
            "const middle = () => { const r = e.getBoundingClientRect(); return [(r.x + r.width / 2) * devicePixelRatio, (r.y + r.height / 2) * devicePixelRatio] };"
            "e.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: 'instant' }); const before = middle(); await new Promise(done => setTimeout(done, 60));"
            "return String(before) === String(middle()) && before })()", tab))
        scale = self.window(at)["scale"]
        x, y = x / scale, y / scale
        if not (0 <= x < pane["w"] and 0 <= y < pane["h"]):
            # A click there would go to the taskbar or another program, and Windows would keep the keyboard for all tests after this one.
            raise Failed(f"{selector} can't be scrolled to: it is at {x:.0f}, {y:.0f} of a page of {pane['w']:.0f} by {pane['h']:.0f}")
        return pane["x"] + x, pane["y"] + y

    def click_page(self, selector, tab=None, at=0, **more):
        self.click(*self.in_page(selector, tab, at), at, **more)

    def color(self, x, y, at=0):
        """What is on the screen there."""
        return ImageGrab.grab(all_screens=True).convert("RGB").getpixel(self.screen(x, y, at))

    def shot(self, name):
        """A picture of the whole screen, as a person sees it."""
        SHOTS.mkdir(parents=True, exist_ok=True)
        picture = ImageGrab.grab(all_screens=True)
        picture.save(SHOTS / f"{name}.png")
        return picture


def first_start(exe):
    """Starts VANTA for the first time and skips the film and the questions, as a person may. Every `Vanta` after this begins
    where that one ended, with an engine that has seen nothing."""
    start = time.time()
    with Vanta(exe, name="first-start") as v:
        # Nobody has used the browser engine on this machine yet, and its very first start takes longer than any later one.
        until("the first start of all", lambda: v.window()["ready"], 120)
        print(f"The engine's first start on this machine: {time.time() - start:.1f} s", flush=True)
        v.click_ui(".intro-keys button:last-child")
        v.click_ui(".f-sheet header button")
        until("the window is free", lambda: not v.ui("!!document.querySelector('.intro, .f-sheet')") and v.box('[aria-label="Address"]'))
        # Once everything that moves has arrived.
        time.sleep(3)
        v.shot("new-tab")
        v.stop()
        for file in v.folder.glob("vanta.db*"):
            shutil.copy(file, USED)


class Site:
    """A small web site on this computer. `pages` maps a path to html, to (type, bytes), or to a function of the handler."""

    def __init__(self, pages):
        site = self
        self.pages, self.asked = pages, []

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                path = self.path.split("?")[0]
                site.asked.append(path)
                page = site.pages.get(path)
                if callable(page):
                    return page(self)
                kind, body = ("text/html; charset=utf-8", page.encode()) if isinstance(page, str) else page or ("text/plain", b"")
                self.send_response(200 if page else 404)
                self.send_header("Content-Type", kind)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *_):
                pass

        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.server.daemon_threads = True
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.url = f"http://127.0.0.1:{self.server.server_port}"

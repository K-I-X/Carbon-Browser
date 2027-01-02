"""Starts the program and does what a person does: moves the real mouse, presses real keys, looks at the real screen.

    with Vanta(exe) as v:
        v.click_ui('[aria-label="New tab"]')

Windows only. Needs Pillow and a program built with the feature `qa`.
"""
import ctypes, http.server, json, os, pathlib, shutil, subprocess, sys, tempfile, threading, time
from ctypes import wintypes as w

from PIL import ImageGrab

user = ctypes.WinDLL("user32", use_last_error=True)
user.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))  # count in the same pixels as the program
user.SendMessageW.restype = ctypes.c_ssize_t
user.SendMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
SHOTS = pathlib.Path(os.environ.get("VANTA_SHOTS", "shots"))


class Failed(Exception):
    pass


class Mouse(ctypes.Structure):
    _fields_ = [("dx", w.LONG), ("dy", w.LONG), ("data", w.DWORD), ("flags", w.DWORD), ("time", w.DWORD), ("extra", ctypes.c_size_t)]


class Key(ctypes.Structure):
    _fields_ = [("vk", w.WORD), ("scan", w.WORD), ("flags", w.DWORD), ("time", w.DWORD), ("extra", ctypes.c_size_t)]


class Input(ctypes.Structure):
    class Of(ctypes.Union):
        _fields_ = [("mouse", Mouse), ("key", Key)]

    _fields_ = [("type", w.DWORD), ("of", Of)]


def send(*inputs):
    array = (Input * len(inputs))(*inputs)
    if user.SendInput(len(inputs), array, ctypes.sizeof(Input)) != len(inputs):
        raise Failed("Windows refused the input (is the desktop locked?)")


def mouse(flags, data=0):
    send(Input(0, Input.Of(mouse=Mouse(0, 0, data & 0xFFFFFFFF, flags, 0, 0))))


KEYS = {"ctrl": 0x11, "shift": 0x10, "alt": 0x12, "win": 0x5B, "tab": 9, "enter": 13, "esc": 27, "space": 32, "backspace": 8,
        "delete": 46, "left": 37, "up": 38, "right": 39, "down": 40, "home": 36, "end": 35, "pagedown": 34, "pageup": 33,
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
    def __init__(self, exe, *args, folder=None, keep=False):
        self.exe, self.args = exe, args
        self.keep = keep or folder is not None
        self.folder = pathlib.Path(folder or tempfile.mkdtemp(prefix="vanta-test-"))
        self.pipe = self.process = None

    def __enter__(self):
        return self.start()

    def __exit__(self, kind, *_):
        if kind:
            self.shot("failed")
        self.stop()
        if not self.keep:
            shutil.rmtree(self.folder, ignore_errors=True)

    def start(self, *more):
        self.process = subprocess.Popen([self.exe, "--profile", str(self.folder), *self.args, *more])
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
        self.pipe.write((json.dumps({"op": op, **more}) + "\n").encode())
        line = b""
        while not line.endswith(b"\n"):
            part = self.pipe.read(1 << 16)
            if not part:
                raise Failed("the test channel closed")
            line += part
        reply = json.loads(line)
        if "err" in reply:
            raise Failed(f"{op}: {reply['err']}")
        return reply["ok"]

    def state(self):
        return self.ask("state")

    def window(self, at=0):
        return self.state()["windows"][at]

    def ui(self, script, window=""):
        return self.ask("ui", script=script, window=window)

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

    def drag(self, start, end, at=0, steps=12):
        self.move(*start, at)
        mouse(2)
        for step in range(1, steps + 1):
            self.move(start[0] + (end[0] - start[0]) * step / steps, start[1] + (end[1] - start[1]) * step / steps, at)
        mouse(4)
        time.sleep(0.05)

    def wheel(self, x, y, turns, at=0, sideways=False):
        self.move(x, y, at)
        mouse(0x1000 if sideways else 0x800, turns * 120)
        time.sleep(0.05)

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
        x, y = until(f"{selector} appears", lambda: self.box(selector, at))
        self.click(x, y, at, **more)

    def pane(self, tab=None, at=0):
        """Where a tab's page is: x, y, width, height."""
        tab = tab or self.active(at)
        return next((p["rect"] for p in self.window(at)["panes"] if p["tab"] == tab), None)

    def in_page(self, selector, tab=None, at=0):
        """The middle of something in a page, in the interface's pixels."""
        tab = tab or self.active(at)
        pane = until("the page is on screen", lambda: self.pane(tab, at))
        x, y = until(f"the page has {selector}", lambda: self.page(
            f"(() => {{ const e = document.querySelector({json.dumps(selector)}); if (!e) return null;"
            "const r = e.getBoundingClientRect(); return [(r.x + r.width / 2) * devicePixelRatio, (r.y + r.height / 2) * devicePixelRatio] })()", tab))
        scale = self.window(at)["scale"]
        return pane["x"] + x / scale, pane["y"] + y / scale

    def click_page(self, selector, tab=None, at=0, **more):
        self.click(*self.in_page(selector, tab, at), at, **more)

    def shot(self, name):
        """A picture of the whole screen, as a person sees it."""
        SHOTS.mkdir(parents=True, exist_ok=True)
        picture = ImageGrab.grab(all_screens=True)
        picture.save(SHOTS / f"{name}.png")
        return picture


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

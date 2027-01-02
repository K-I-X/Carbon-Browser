import json, sys, time, ctypes
from vanta import *

PAGE = """<!doctype html><title>Local page</title><body style="margin:0;background:#fff;font:20px sans-serif">
<input id=i style="margin:40px 20px;width:300px;height:40px;font-size:20px"> <button id=b>Press</button>
<p id=p>Some words to select here</p><div style="height:3000px;background:linear-gradient(#fe8,#38f)"></div>
<script>window.seen=[];for(const t of['mousedown','mouseup','click','dblclick','contextmenu','auxclick','wheel','mouseleave','mouseenter','pointerdown','keydown'])document.documentElement.addEventListener(t,e=>seen.push(t+':'+(e.button??'')+':'+(e.key??'')+':'+Math.round(e.clientX)+','+Math.round(e.clientY)),{passive:true})</script>"""
site = Site({"/": PAGE})
Vanta.start = lambda self: (setattr(self, "process", subprocess.Popen([self.exe, str(self.folder), site.url + "/"])), self.connect(), self)[2]
bad = []
def check(what, ok, more=""):
    print("ok  " if ok else "BAD ", what, more, flush=True)
    if not ok: bad.append(what)
v = Vanta(sys.argv[1]); v.start()
try:
    st = until("window", lambda: v.state()["windows"])[0]
    print(json.dumps(st)[:1500])
    until("ui", lambda: v.ui("!!document.querySelector('[aria-label=\"Address\"]')"), 30)
    page = lambda s: v.ask("page", script=s, tab="t1")
    until("page", lambda: page("document.title") == "Local page", 30)
    time.sleep(1.5); v.shot("1-start")
    hwnd = v.state()["windows"][0]["handle"]
    rects = v.ui("[...document.querySelectorAll('.pane')].map(e=>{const r=e.getBoundingClientRect();return[r.x,r.y,r.width,r.height]})")
    print("pane", rects, "size", v.state()["windows"][0]["size"])
    x0, y0 = rects[0][0], rects[0][1]
    def inp(sel):
        r = page(f"(()=>{{const r=document.querySelector('{sel}').getBoundingClientRect();return[r.x+r.width/2,r.y+r.height/2]}})()")
        return x0 + r[0], y0 + r[1]
    v.click(*inp("#i")); time.sleep(.3)
    print("seen", page("seen")); print("log", v.state()["log"])
    write("Hello wörld"); time.sleep(.3)
    check("typing reaches the page", page("document.querySelector('#i').value") == "Hello wörld", page("document.querySelector('#i').value"))
    v.wheel(x0 + 300, y0 + 300, -3); time.sleep(.6)
    check("wheel scrolls", page("scrollY") > 50, page("scrollY")); page("scrollTo(0,0)"); time.sleep(.3)
    px, py = inp("#p")
    v.click(x0 + 30, py, times=2); time.sleep(.2); check("double click selects a word", page("''+getSelection()").strip() == "Some", page("''+getSelection()"))
    v.click(x0 + 400, py); v.drag((x0 + 2, py), (x0 + 200, py)); time.sleep(.2); check("drag selects", len(page("''+getSelection()")) > 8, page("''+getSelection()"))
    print("clicking new tab, which fails and shows a toast")
    v.click_ui('[aria-label="New tab"]'); until("toast", lambda: v.ui("!!document.querySelector('.toast')"))
    time.sleep(.5); v.shot("2-toast")
    print(v.state()["windows"][0]["layout"])
    page("seen.length=0"); tx, ty = v.box(".toast"); print("toast at", tx, ty)
    v.click(tx - 20, ty); time.sleep(.2); check("a toast over the page takes the mouse", not [s for s in page("seen") if "click" in s], page("seen"))
    v.click_ui(".toast button"); time.sleep(.5); check("toast closes", not v.ui("!!document.querySelector('.toast')"))
    page("seen.length=0"); v.click(tx, ty); time.sleep(.2); check("the page gets the mouse back", [s for s in page("seen") if s.startswith("click")], page("seen"))
    page("seen.length=0"); v.click(x0+300,y0+200,button="back"); v.click(x0+300,y0+200,button="middle"); v.click(x0+300,y0+200,button="right"); time.sleep(.6); v.shot("3-menu"); print(page("seen")); press("esc")
    for name, (x, y) in {"top": (300, 1), "corner": (2, 1), "drag": (600, 15), "client": (300, 300), "max": v.box('[aria-label="Maximize"]'), "newtab": v.box('[aria-label="New tab"]')}.items():
        sx, sy = v.screen(x, y); print("hit", name, user.SendMessageW(hwnd, 0x84, 0, (sy << 16) | (sx & 0xffff)))
    v.move(*v.box('[aria-label="Maximize"]')); time.sleep(1.5); v.shot("4-snap")
    v.click_ui('[aria-label="Maximize"]'); time.sleep(1); check("maximized", v.state()["windows"][0]["state"]["maximized"]); v.shot("5-max")
    v.click_ui('[aria-label="Maximize"]'); time.sleep(1); check("restored", not v.state()["windows"][0]["state"]["maximized"])
    v.click_ui('[aria-label="Address"]'); time.sleep(.2); write("abc"); time.sleep(.2); check("typing in the interface", v.ui("document.activeElement.value").endswith("abc"), v.ui("document.activeElement.value"))
    seen=[]
    for _ in range(6):
        press("tab"); time.sleep(.15); seen.append((v.state()["log"][-1], page("document.activeElement?.id||document.activeElement?.tagName"), v.ui("document.activeElement?.ariaLabel||document.activeElement?.textContent?.slice(0,12)")))
    print("tab walk", seen)
    v.call("window", cmd="toggleFullscreen"); time.sleep(1); v.shot("6-full"); print(v.state()["windows"][0]["state"]); v.call("window", cmd="toggleFullscreen"); time.sleep(1); v.shot("7-back")
    kids = []
    cb = ctypes.WINFUNCTYPE(ctypes.c_bool, w.HWND, w.LPARAM)(lambda h, _: kids.append(h) or True)
    user.EnumChildWindows(hwnd, cb, 0)
    for k in kids:
        b = ctypes.create_unicode_buffer(99); user.GetClassNameW(k, b, 99); r = w.RECT(); user.GetWindowRect(k, ctypes.byref(r)); print("child", b.value, r.left, r.top, r.right, r.bottom, user.IsWindowVisible(k))
    subprocess.run(["powershell", "-NoProfile", "-Command", f"""Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
$r=[System.Windows.Automation.AutomationElement]::FromHandle({hwnd}); $all=$r.FindAll('Descendants',[System.Windows.Automation.Condition]::TrueCondition)
"count $($all.Count)"; $all | select -First 40 | % {{ "$($_.Current.ControlType.ProgrammaticName) | $($_.Current.Name) | $($_.Current.BoundingRectangle)" }}"""], timeout=60)
    v.ui("document.documentElement.style.background=document.body.style.background='transparent';document.querySelector('.window').style.background='transparent';1"); time.sleep(.5); v.shot("8-clear")
    page("addEventListener('beforeunload',e=>{e.preventDefault();return 'x'});1"); v.click(*inp("#i")); write("zz")
    n=len(v.state()["log"]); print("Page.close says", v.ask("devtools", tab="t1", method="Page.close", args={})); time.sleep(1.5); v.shot("8b-beforeunload"); print("after close", v.state()["log"][n:])
    print("foreground", user.GetForegroundWindow(), hwnd); press("esc"); time.sleep(.7); print("page alive", page("1+1"), v.state()["log"][n:])
    print("again", v.ask("devtools", tab="t1", method="Page.close", args={})); time.sleep(1); press("enter"); time.sleep(1); print("after leave", v.state()["log"][n:]); v.shot("8c-left")
    print("log", v.state()["log"])
finally:
    v.shot("9-end"); print("errors.log:\n" + v.errors()); v.stop()
sys.exit(bool(bad))

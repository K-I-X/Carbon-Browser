"""The pages the tests use, served from this computer."""
import time
from vanta import Site

STYLE = "<meta charset=utf-8><style>body{margin:0;font:18px sans-serif}p,button,input,a{margin:12px;font-size:18px}.tall{height:3000px;background:linear-gradient(#fe8,#8ef)}</style>"
SEEN = """<script>const seen=[];for(const e of ['click','auxclick','contextmenu','mousedown','mouseup','dblclick','touchstart','pointerdown'])
addEventListener(e,x=>seen.push(e+':'+(x.button??'')+':'+(x.target.id||'')),true)</script>"""
PIXEL = bytes.fromhex("89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000d49444154789c63f8cfc0f01f0005000"
                      "1ff5d0a2db40000000049454e44ae426082")


def slow(handler):
    """A page that never finishes."""
    handler.send_response(200)
    handler.send_header("Content-Type", "text/html")
    handler.end_headers()
    handler.wfile.write(b"<title>Slow</title><p>Half a page")
    handler.wfile.flush()
    time.sleep(20)


def cookie(handler):
    body = (handler.headers.get("Cookie") or "none").encode()
    handler.send_response(200)
    handler.send_header("Content-Type", "text/html")
    handler.send_header("Set-Cookie", "seen=yes; Max-Age=9999")
    handler.send_header("Content-Length", str(len(body)))
    handler.end_headers()
    handler.wfile.write(body)


site = Site({
    "/": f"""<title>Home page</title><meta name=theme-color content="#123456"><link rel=icon href=/icon.png>{STYLE}{SEEN}
        <p><input id=field><button id=press onclick="this.textContent='Pressed'">Press</button><a id=next href=/two>Next page</a></p>
        <p id=words>Some words to select here</p><div class=tall></div>""",
    "/two": f"<title>Second page</title>{STYLE}<p>Two</p><a id=home href=/>Home</a>",
    "/slow": slow,
    "/cookie": cookie,
    "/icon.png": ("image/png", PIXEL),
    "/opens": f"""<title>Opens</title>{STYLE}{SEEN}<p><a id=tab href=/opened target=_blank rel=opener>New tab</a>
        <button id=window onclick="w=window.open('/opened','small','width=420,height=320')">Window</button></p>
        <p id=heard></p><script>onmessage=e=>heard.textContent=e.data;if(location.hash=='#uninvited')window.open('/opened')</script>""",
    "/opened": f"<title>Opened</title>{STYLE}<p>Opened</p><button id=bye onclick='window.close()'>Close</button><script>opener?.postMessage('hello from the other page','*')</script>",
    "/asks": f"<title>Asks</title>{STYLE}<p><input id=field></p><script>onbeforeunload=e=>{{if(field.value)e.preventDefault()}}</script>",
    "/full": f"<title>Full</title>{STYLE}<button id=full onclick='document.documentElement.requestFullscreen()'>Full screen</button>",
    "/keys": f"""<title>Keys</title>{STYLE}<p><input id=field></p><script>const keys=[];
        addEventListener('keydown',e=>{{if(e.ctrlKey&&'sm'.includes(e.key)){{keys.push(e.key);if(e.key=='s')e.preventDefault()}}}})</script>""",
    "/drag": f"""<title>Drag</title>{STYLE}<p id=thing draggable=true style="width:200px;background:#fc8">Drag me</p>
        <p id=target style="width:300px;height:120px;background:#8cf">Here</p><script>
        thing.ondragstart=e=>e.dataTransfer.setData('text/plain','carried');target.ondragover=e=>e.preventDefault();
        target.ondrop=e=>{{e.preventDefault();target.textContent=e.dataTransfer.getData('text/plain')}}</script>""",
    "/camera": f"""<title>Camera</title>{STYLE}<button id=on onclick="navigator.mediaDevices.getUserMedia({{video:true,audio:true}}).then(s=>{{window.s=s;on.textContent='On'}},e=>on.textContent=e)">Camera</button>
        <button id=off onclick="s.getTracks().forEach(t=>t.stop())">Off</button>""",
    "/frame": f"<title>Frame</title>{STYLE}<p>Outside</p><iframe id=inside width=500 height=200></iframe>",
    "/sound": f"""<title>Sound</title>{STYLE}<button id=play onclick="a=new AudioContext();o=a.createOscillator();o.connect(a.destination);o.start()">Play</button>
        <button id=stop onclick="a.close()">Stop</button>""",
    "/moves": """<title>Moves</title><meta charset=utf-8><style>body{margin:0;background:#103}</style><canvas id=c width=1600 height=900></canvas><script>
        const g = c.getContext('2d'), stream = c.captureStream(30), v = document.createElement('video')
        let n = 0; setInterval(() => { n++; g.fillStyle = '#103'; g.fillRect(0, 0, 1600, 900); g.fillStyle = '#fc0'; g.fillRect(n * 40 % 1400, 0, 200, 900) }, 33)
        v.srcObject = stream; v.muted = true; v.style = 'position:fixed;inset:0;width:100vw;height:100vh;object-fit:fill'; document.body.append(v); v.play()</script>""",
})

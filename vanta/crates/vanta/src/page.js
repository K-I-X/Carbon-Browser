// Runs first in every page and frame, and tells VANTA what it can't see from outside. The page could send the same
// messages, so VANTA believes them only about the page itself: whether it is busy, and who used a key VANTA is asking about.
(() => {
  const port = window.chrome?.webview;
  if (!port?.postMessage) return;
  const post = port.postMessage.bind(port);
  const later = setTimeout.bind(window);
  const top = window === window.top;
  const streams = new Set(), peers = new Set(), typed = new Set();
  const alive = (set, test) => {
    let any = false;
    for (const ref of set) {
      const it = ref.deref();
      if (it && test(it)) any = true;
      else set.delete(ref);
    }
    return any;
  };
  const live = (kind) => (stream) => stream.getTracks().some((t) => t.readyState === "live" && (!kind || t.kind === kind));
  const text = (e) => (e.isConnected && (e.isContentEditable ? e.textContent.trim() : e.value)) || "";
  const color = () => {
    const meta = [...document.querySelectorAll('meta[name="theme-color"]')].find((m) => !m.media || matchMedia(m.media).matches);
    if (!meta?.content || !CSS.supports("color", meta.content)) return null;
    const pen = new OffscreenCanvas(1, 1).getContext("2d");
    pen.fillStyle = meta.content;
    return /^#[0-9a-f]{6}$/.test(pen.fillStyle) ? pen.fillStyle : null;
  };

  let sent = "", waiting = false;
  const look = () => {
    waiting = false;
    // A set drops what has ended, so the camera and the microphone are looked up before that.
    const on = [...streams].map((ref) => ref.deref()).filter(Boolean);
    const now = {
      camera: on.some(live("video")),
      microphone: on.some(live("audio")),
      call: alive(peers, (p) => !["closed", "failed", "disconnected"].includes(p.connectionState)),
      // shortcut: a video inside a closed shadow tree isn't found, add one when a site that matters hides its video so
      media: [...document.querySelectorAll("video,audio")].some((m) => !m.paused && !m.ended),
      typed: alive(typed, text),
      floating: !!document.pictureInPictureElement,
      notify: top && window.Notification?.permission === "granted",
      pdf: !!document.querySelector('embed[type="application/pdf"]'),
      color: top ? color() : null,
    };
    alive(streams, live());
    const json = JSON.stringify(now);
    if (json !== sent) {
      sent = json;
      post({ vanta: "page", ...now });
    }
  };
  const soon = () => {
    if (!waiting) {
      waiting = true;
      later(look, 100);
    }
  };

  const devices = navigator.mediaDevices, ask = devices?.getUserMedia;
  if (ask) {
    devices.getUserMedia = async function getUserMedia(...args) {
      const stream = await ask.apply(this, args);
      streams.add(new WeakRef(stream));
      for (const track of stream.getTracks()) track.addEventListener("ended", soon);
      soon();
      return stream;
    };
    const stop = MediaStreamTrack.prototype.stop;
    MediaStreamTrack.prototype.stop = function () {
      stop.call(this);
      soon();
    };
  }
  const Peer = window.RTCPeerConnection;
  if (Peer) {
    window.RTCPeerConnection = class RTCPeerConnection extends Peer {
      constructor(...args) {
        super(...args);
        peers.add(new WeakRef(this));
        this.addEventListener("connectionstatechange", soon);
        soon();
      }
    };
  }

  for (const event of ["play", "playing", "pause", "ended", "emptied", "enterpictureinpicture", "leavepictureinpicture"]) addEventListener(event, soon, true);
  for (const event of ["change", "submit", "focusout", "pageshow", "load"]) addEventListener(event, soon, true);
  addEventListener("input", (e) => {
    const field = e.composedPath()[0];
    if (e.isTrusted && field instanceof Element && ![...typed].some((ref) => ref.deref() === field)) typed.add(new WeakRef(field));
    soon();
  }, true);
  document.addEventListener("DOMContentLoaded", () => {
    soon();
    if (top && document.head) {
      new MutationObserver(soon).observe(document.head, { childList: true, subtree: true, attributes: true, attributeFilter: ["content", "media"] });
    }
  });

  // Only keys with Ctrl or Alt and the function keys, never what someone types.
  addEventListener("keydown", (e) => {
    if (e.isTrusted && (e.ctrlKey || e.altKey || (e.key.length > 1 && e.keyCode > 111))) {
      later(() => post({ vanta: "key", key: e.keyCode, used: e.defaultPrevented }));
    }
  }, true);
})();

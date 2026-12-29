// Carbon's page tools (MainWindow.Tools.cs): snip a part of the page, highlight text and find it again, read aloud, video
// speed and floating video. It runs in Carbon's own world, so a page's scripts can't see or change it, and what it draws
// sits in a closed shadow root, so a page's styles can't either. Styles go on element by element (no style tag, no HTML
// strings), because a page's security policy may refuse those.
globalThis.carbonTools ??= (() => {
 const INK = "#1c1c1e", PAPER = "#ffffff";
 const make = (tag, css, text) => { const e = document.createElement(tag); e.style.cssText = css; if (text) e.textContent = text; return e; };
 const layer = () => {
  const host = make("carbon-tool", "all:initial;position:fixed;inset:0;z-index:2147483647;pointer-events:none");
  (document.fullscreenElement ?? document.documentElement).append(host);
  return [host, host.attachShadow({ mode: "closed" })];
 };
 const bar = css => make("div", `position:fixed;display:flex;gap:4px;align-items:center;padding:6px;border-radius:12px;background:${INK};color:${PAPER};box-shadow:0 8px 28px #0006;font:500 13px system-ui;pointer-events:auto;${css}`);
 // A press only counts when a person made it, never a page's script.
 const button = (text, label, run) => {
  const b = make("button", `all:unset;box-sizing:border-box;padding:7px 11px;border-radius:8px;font:500 13px system-ui;color:${PAPER};cursor:pointer;white-space:nowrap`, text);
  b.setAttribute("aria-label", label);
  b.onpointerenter = b.onfocus = () => b.style.background = "#ffffff24";
  b.onpointerleave = b.onblur = () => b.style.background = "none";
  b.onclick = e => { if (e.isTrusted) run(b); };
  return b;
 };

 // Every bit of visible text in the page, in order, with where each piece starts: how a highlight is saved and found again.
 const texts = () => {
  const nodes = [], walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT, n =>
   n.parentElement?.closest("script,style,noscript,textarea,carbon-tool") ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT);
  let all = "";
  while (walk.nextNode()) { nodes.push([walk.currentNode, all.length]); all += walk.currentNode.data; }
  return { nodes, all };
 };
 const rangeOf = ({ nodes }, start, end) => {
  const at = (pos, last) => { let i = nodes.length - 1; while (i > 0 && (last ? nodes[i][1] >= pos : nodes[i][1] > pos)) i--; return [nodes[i][0], pos - nodes[i][1]]; };
  const range = document.createRange();
  range.setStart(...at(start, false)); range.setEnd(...at(end, true));
  return range;
 };

 let cancelSnip;
 /// Drag over a part of the page, then pick what to do with it. Null when it's cancelled.
 const snip = canAsk => new Promise(done => {
  cancelSnip?.();
  const [host, root] = layer();
  const shade = make("div", "position:fixed;inset:0;cursor:crosshair;background:#0005;pointer-events:auto;touch-action:none");
  const hint = bar("top:20px;left:50%;transform:translateX(-50%);padding:11px 16px;pointer-events:none");
  hint.textContent = "Drag over the part you want. Esc to cancel.";
  const box = make("div", `position:fixed;display:none;box-sizing:border-box;border:2px solid ${PAPER};border-radius:4px;box-shadow:0 0 0 9999px #0007;pointer-events:none`);
  root.append(shade, box, hint);
  let from, area, menu;
  const finish = act => {
   cancelSnip = undefined; removeEventListener("keydown", key, true); removeEventListener("resize", stop); host.remove();
   if (!act) return done(null);
   const text = textIn(area);
   // Two frames later the shade is off the screen, so it isn't in the picture.
   requestAnimationFrame(() => requestAnimationFrame(() => done({ ...area, act, text, viewWidth: innerWidth, viewHeight: innerHeight })));
  };
  const stop = () => finish("");
  const key = e => { if (e.key === "Escape") { e.preventDefault(); e.stopImmediatePropagation(); stop(); } };
  const draw = e => {
   const x = Math.max(0, Math.min(from.x, e.clientX)), y = Math.max(0, Math.min(from.y, e.clientY));
   area = { x, y, width: Math.min(innerWidth, Math.max(from.x, e.clientX)) - x, height: Math.min(innerHeight, Math.max(from.y, e.clientY)) - y };
   Object.assign(box.style, { display: "block", left: x + "px", top: y + "px", width: area.width + "px", height: area.height + "px" });
  };
  shade.onpointerdown = e => { if (e.button) return; e.preventDefault(); menu?.remove(); hint.remove(); from = { x: e.clientX, y: e.clientY }; shade.style.background = "none"; shade.setPointerCapture(e.pointerId); draw(e); };
  shade.onpointermove = e => { if (from) draw(e); };
  shade.onpointerup = e => {
   if (!from) return;
   draw(e); from = undefined;
   if (area.width < 8 || area.height < 8) { box.style.display = "none"; shade.style.background = "#0005"; root.append(hint); return; }
   menu = bar("visibility:hidden");
   if (canAsk) menu.append(button("Ask Carbon AI", "Ask Carbon AI about this part", () => finish("ask")));
   menu.append(button("Copy", "Copy this part as a picture", () => finish("copy")), button("Save", "Save this part as a picture", () => finish("save")), button("✕", "Cancel", stop));
   root.append(menu);
   const m = menu.getBoundingClientRect(), below = area.y + area.height + 10;
   menu.style.left = Math.max(8, Math.min(innerWidth - m.width - 8, area.x + area.width - m.width)) + "px";
   menu.style.top = (below + m.height < innerHeight ? below : Math.max(8, area.y - m.height - 10)) + "px";
   menu.style.visibility = "visible"; menu.firstChild.focus();
  };
  cancelSnip = stop;
  addEventListener("keydown", key, true); addEventListener("resize", stop);
 });
 /// The words inside a part of the page, for an AI that can't see pictures.
 const textIn = r => {
  let out = "";
  for (const [node] of texts().nodes) {
   if (!node.data.trim()) continue;
   const range = document.createRange(); range.selectNodeContents(node);
   if ([...range.getClientRects()].some(c => c.width && c.right > r.x && c.left < r.x + r.width && c.bottom > r.y && c.top < r.y + r.height)) out += node.data.trim() + "\n";
   if (out.length > 4000) break;
  }
  return out.replace(/[ \t]+/g, " ").trim().slice(0, 4000);
 };

 // Highlights are painted by the browser (CSS highlights), so the page itself never changes.
 const paint = (marks, tries = 0) => {
  if (!CSS.highlights || !document.body) return 0;
  const page = texts(), ranges = [];
  for (const m of marks) {
   const around = page.all.indexOf(m.before + m.text + m.after), at = around >= 0 ? around + m.before.length : page.all.indexOf(m.text);
   if (at >= 0) ranges.push(rangeOf(page, at, at + m.text.length));
  }
  if (!marks.length) CSS.highlights.delete("carbon"); else CSS.highlights.set("carbon", new Highlight(...ranges));
  if (marks.length && !paint.styled) { const s = new CSSStyleSheet(); s.replaceSync("::highlight(carbon){background-color:#ffe066;color:#1c1c1e}"); document.adoptedStyleSheets = [...document.adoptedStyleSheets, s]; paint.styled = true; }
  clearTimeout(paint.later);
  if (ranges.length < marks.length && tries < 4) paint.later = setTimeout(() => paint(marks, tries + 1), 1200 * (tries + 1)); // the rest of the page may still be coming in
  return ranges.length;
 };
 /// What's selected, as something to find again later: its text and a little of what's around it. Null when it can't be.
 const picked = () => {
  const s = getSelection();
  if (!s?.rangeCount || s.isCollapsed) return null;
  const range = s.getRangeAt(0), page = texts();
  const inside = page.nodes.filter(([n]) => range.intersectsNode(n));
  if (!inside.length) return null;
  const [first, firstAt] = inside[0], [last, lastAt] = inside.at(-1);
  let start = firstAt + (range.startContainer === first ? range.startOffset : 0), end = lastAt + (range.endContainer === last ? range.endOffset : last.data.length);
  while (start < end && /\s/.test(page.all[start])) start++;
  while (end > start && /\s/.test(page.all[end - 1])) end--;
  if (end <= start || end - start > 5000) return null;
  s.removeAllRanges();
  return { text: page.all.slice(start, end), before: page.all.slice(Math.max(0, start - 40), start), after: page.all.slice(end, end + 40) };
 };

 let reading;
 const sentences = text => {
  const parts = Intl.Segmenter ? [...new Intl.Segmenter(undefined, { granularity: "sentence" }).segment(text)].map(s => s.segment) : text.match(/[^.!?]+[.!?]*\s*/g) ?? [text];
  const out = [];
  for (const p of parts.flatMap(p => p.match(/[\s\S]{1,220}(?=\s|$)|[\s\S]{1,220}/g) ?? [])) { if (out.length && out.at(-1).length + p.length < 180) out[out.length - 1] += p; else if (p.trim()) out.push(p); }
  return out;
 };
 /// Reads the selection, or the page's main text, out loud with this computer's own voices. Again: stops.
 const listen = () => new Promise(done => {
  if (reading) { reading(); return done("stopped"); }
  if (!globalThis.speechSynthesis) return done("silent");
  const main = document.querySelector("article, main, [role=main]");
  const said = getSelection()?.toString().trim() || (main?.innerText.trim().length > 200 ? main : document.body).innerText.trim();
  const lines = sentences(said);
  if (!lines.length) return done("empty");
  const [host, root] = layer(), controls = bar("bottom:20px;left:50%;transform:translateX(-50%)");
  const lang = document.documentElement.lang || navigator.language, voices = speechSynthesis.getVoices().filter(v => v.lang.slice(0, 2) === lang.slice(0, 2));
  const voice = voices.find(v => /natural|online/i.test(v.name)) ?? voices.find(v => v.default) ?? voices[0];
  let at = 0, rate = 1, turn = 0, paused = false;
  const stop = () => { turn++; reading = undefined; speechSynthesis.cancel(); host.remove(); };
  const say = () => {
   const mine = ++turn;
   speechSynthesis.cancel();
   if (at >= lines.length) return stop();
   const u = new SpeechSynthesisUtterance(lines[at]);
   if (voice) u.voice = voice; u.lang = voice?.lang ?? lang; u.rate = rate;
   u.onend = () => { if (mine === turn && !paused) { at++; say(); } };
   u.onstart = () => done("reading");
   u.onerror = e => { if (mine === turn && !["interrupted", "canceled"].includes(e.error)) { stop(); done("silent"); } };
   place.textContent = `${at + 1} of ${lines.length}`;
   speechSynthesis.speak(u);
  };
  const jump = n => { at = Math.max(0, Math.min(lines.length - 1, at + n)); if (!paused) say(); else place.textContent = `${at + 1} of ${lines.length}`; };
  const place = make("span", "min-width:70px;text-align:center;font:12px system-ui;opacity:.7");
  controls.append(button("Back", "Back a sentence", () => jump(-1)),
   button("Pause", "Pause or carry on", b => { paused = !paused; b.textContent = paused ? "Play" : "Pause"; if (paused) { turn++; speechSynthesis.cancel(); } else say(); }),
   button("Skip", "Skip a sentence", () => jump(1)), place,
   button("1×", "Reading speed", b => { rate = { 1: 1.25, 1.25: 1.5, 1.5: 2, 2: .75, .75: 1 }[rate]; b.textContent = rate + "×"; if (!paused) say(); }),
   button("✕", "Stop reading", stop));
  root.append(controls);
  reading = stop; say();
  setTimeout(() => done("reading"), 4000); // a voice that's slow to start
 });

 let rate = 1;
 const keepRate = e => { if (e.target instanceof HTMLMediaElement && e.target.playbackRate !== rate) e.target.defaultPlaybackRate = e.target.playbackRate = rate; };
 /// Every video and sound in the page plays at this speed, the ones that start later too. How many there are now.
 /// shortcut: players inside another site's frame keep their own speed; run this in each frame if people ask for it.
 const speed = to => {
  rate = to;
  for (const type of ["play", "loadedmetadata"]) { document.removeEventListener(type, keepRate, true); if (rate !== 1) document.addEventListener(type, keepRate, true); }
  const all = [...document.querySelectorAll("video, audio")];
  for (const m of all) m.defaultPlaybackRate = m.playbackRate = rate;
  return all.length;
 };

 let floated;
 /// Floats the playing video over other windows when its tab goes away, and puts it back when you return.
 const float = async on => {
  if (!on) { if (floated && document.pictureInPictureElement === floated) await document.exitPictureInPicture(); floated = undefined; return "back"; }
  if (document.pictureInPictureElement) return "already";
  const video = [...document.querySelectorAll("video")].filter(v => !v.muted && v.volume && !v.paused && !v.ended && v.readyState > 2 && !v.disablePictureInPicture).sort((a, b) => b.clientWidth * b.clientHeight - a.clientWidth * a.clientHeight)[0];
  if (!video) return "none";
  await video.requestPictureInPicture(); floated = video;
  return "floating";
 };
 return { snip, paint, picked, listen, speed, float, textIn, sentences };
})();

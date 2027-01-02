// Runs apart from the page's own scripts and returns its article, or null when it has none: the part with the most running
// text, without menus, forms, adverts and pictures. Everything is returned as plain text.
(() => {
  const SKIP = "nav,aside,footer,form,button,select,input,textarea,script,style,noscript,template,iframe,object,svg,canvas,video,audio,dialog,[hidden],[aria-hidden=true],[role=navigation],[role=complementary],[role=banner],[role=dialog]";
  const clean = (text) => text.replace(/\s+/g, " ").trim();
  const seen = (e) => e.checkVisibility?.({ opacityProperty: true, visibilityProperty: true }) ?? true;
  const words = (e) => clean(e.innerText ?? "");
  const linked = (e, all = words(e).length) => (all ? [...e.querySelectorAll("a")].reduce((sum, a) => sum + words(a).length, 0) / all : 0);

  // Each paragraph speaks for what it stands in, and half as much for what that stands in.
  const score = new Map();
  for (const p of document.querySelectorAll("p,pre,blockquote,section>div,article>div")) {
    if (p.closest(SKIP) || !seen(p) || (p.localName === "div" && p.querySelector("p,div"))) continue;
    const text = words(p);
    if (text.length < 25) continue;
    const worth = (1 + text.split(/[,،、;؛]/).length + Math.min(text.length / 100, 3)) * (1 - linked(p, text.length));
    let weight = 1;
    for (let e = p.parentElement; e && e !== document.documentElement && weight > 0.2; e = e.parentElement, weight /= 2) score.set(e, (score.get(e) ?? 0) + worth * weight);
  }
  let best = [...score].sort((a, b) => b[1] - a[1])[0]?.[0];
  if (!best) return null;
  // Long articles are cut into sections, so what holds them all is taken when a page names it.
  const named = best.closest("article,[role=article],[itemprop=articleBody]") ?? best.closest("main,[role=main]");
  if (named && linked(named) < 0.4) best = named;

  const blocks = [], add = (kind, text) => text && blocks.length < 3000 && blocks.push({ kind, text: text.slice(0, 20000) });
  // What stands between two blocks without a tag of its own is a paragraph too, and two line breaks end one.
  let loose = "";
  const flush = () => (loose.split(/\u2028\s*\u2028/).forEach((part) => add("text", clean(part))), (loose = ""));
  const walk = (node) => {
    for (const e of node.childNodes) {
      if (e.nodeType === Node.TEXT_NODE) loose += e.data;
      if (e.nodeType !== Node.ELEMENT_NODE || e.matches(SKIP) || !seen(e)) continue;
      const tag = e.localName;
      if (tag === "figcaption") continue;
      else if (tag === "br") loose += "\u2028";
      else if (/^h[1-6]$/.test(tag)) flush(), add("heading", words(e));
      else if (tag === "pre") flush(), add("code", e.innerText.replace(/\s+$/, ""));
      else if (tag === "blockquote") flush(), add("quote", words(e));
      else if (tag === "li" && !e.querySelector("li,p")) flush(), linked(e) < 0.8 && add("item", words(e));
      else if (tag === "p") flush(), add("text", words(e));
      else if (getComputedStyle(e).display.startsWith("inline")) loose += e.innerText;
      else if (linked(e) > 0.6) flush();
      else flush(), walk(e), flush();
    }
  };
  walk(best);
  flush();

  const meta = (...names) => names.map((name) => document.querySelector(`meta[property="${name}"],meta[name="${name}"]`)?.content).map((text) => clean(text ?? "")).find(Boolean);
  const title = words(best.querySelector("h1") ?? document.createElement("p")) || meta("og:title") || clean(document.title);
  if (blocks[0]?.kind === "heading" && blocks[0].text === title) blocks.shift();
  if (blocks.reduce((sum, b) => sum + (b.kind === "text" || b.kind === "quote" ? b.text.length : 0), 0) < 400) return null;
  const by = meta("author", "article:author");
  return {
    url: location.href, title: title.slice(0, 500), by: by && !/^https?:/.test(by) ? by.slice(0, 200) : null,
    language: (best.closest("[lang]")?.lang || "").slice(0, 35) || null, rightToLeft: getComputedStyle(best).direction === "rtl", blocks,
  };
})()

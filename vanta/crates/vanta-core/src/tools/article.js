// The words of a page, without what stands around them. Runs in the page, which isn't trusted: what it returns is checked
// again in tools.rs. `root` is the document (or, in the stand-in, one pretend page).
(root) => {
  const AWAY = "nav, aside, footer, form, button, select, textarea, script, style, noscript, template, iframe, svg, math, video, audio, [hidden], [aria-hidden=true], [role=navigation], [role=complementary], [role=banner], [role=contentinfo], [role=dialog], [role=menu]";
  const KINDS = { H1: "heading", H2: "heading", H3: "heading", H4: "heading", H5: "heading", H6: "heading", P: "text", LI: "item", DT: "text", DD: "text", BLOCKQUOTE: "quote", PRE: "code", FIGCAPTION: "text", TR: "text" };
  const OWN = "h1, h2, h3, h4, h5, h6, p, li, dt, dd, blockquote, pre, figcaption, tr, div, section, article, ul, ol, table";
  const MOST = 2000, LONGEST = 20000;
  const clean = (text) => text.replace(/\s+/g, " ").trim();
  const seen = (e) => !e.checkVisibility || e.checkVisibility({ visibilityProperty: true });
  const body = root.body ?? root;

  // Paragraphs vote for what they stand in. Lists of links have few votes, because their words are links.
  const votes = new Map();
  for (const p of body.querySelectorAll("p, pre, blockquote, li, div, section, article")) {
    // Of a plain box only the words that are directly in it count, as on pages that break lines with <br>.
    const box = /^(DIV|SECTION|ARTICLE)$/.test(p.tagName);
    const words = clean(box ? [...p.childNodes].filter((n) => n.nodeType === 3).map((n) => n.nodeValue).join(" ") : p.textContent);
    if (words.length < 40 || p.closest(AWAY) || !seen(p)) continue;
    const linked = [...p.querySelectorAll("a")].reduce((n, a) => n + a.textContent.length, 0), worth = Math.max(0, words.length - 2 * linked);
    for (let at = box ? p : p.parentElement, part = 1; at && part > 0.1 && body.contains(at); at = at.parentElement, part /= 2) votes.set(at, (votes.get(at) ?? 0) + worth * part);
  }
  let best = null, most = 0;
  for (const [e, n] of votes) if (n > most) (best = e), (most = n);
  if (!best || most < 400) return null;
  // Parts of one article that stand side by side: what holds them has nearly as many votes as they have together.
  const whole = best.closest("article, main, [role=main]");
  if (whole && body.contains(whole) && clean(whole.textContent).length < 3 * clean(best.textContent).length) best = whole;

  const blocks = [];
  const add = (kind, text) => text && blocks.length < MOST && blocks.push({ kind, text: text.slice(0, LONGEST) });
  // `within` is the quote or the item that the paragraphs stand in.
  const walk = (e, within) => {
    if (e.matches(AWAY) || !seen(e)) return;
    const is = KINDS[e.tagName], kind = (is === "text" && within) || is, inner = kind === "quote" || kind === "item" ? kind : within;
    if (kind === "code") return add(kind, e.innerText.replace(/\s+$/, ""));
    if (e.tagName === "TR") return add(kind, [...e.cells].map((c) => clean(c.textContent)).filter(Boolean).join(" | "));
    if (kind && (kind !== "item" && kind !== "quote" || !e.querySelector(OWN))) return add(kind, clean(e.innerText ?? e.textContent));
    // Words between boxes are a paragraph of their own.
    let loose = "";
    const end = () => (add(inner ?? "text", clean(loose)), (loose = ""));
    for (const child of e.childNodes) {
      if (child.nodeType === 3) loose += child.nodeValue;
      else if (child.nodeType !== 1) continue;
      else if (child.tagName === "BR") child.nextElementSibling?.tagName === "BR" ? end() : (loose += " ");
      else if (child.matches(OWN) || child.querySelector(OWN)) end(), walk(child, inner);
      else if (!child.matches(AWAY) && seen(child)) loose += child.textContent;
    }
    end();
  };
  walk(best);

  const meta = (name) => root.querySelector(`meta[name="${name}"], meta[property="${name}"]`)?.content;
  const title = clean((best.querySelector("h1") ?? root.querySelector("h1"))?.textContent || meta("og:title") || root.title || "");
  // The title stands above the article by itself; what comes before it, a menu or a date, isn't the article.
  const at = blocks.findIndex((b) => b.kind === "heading" && b.text === title);
  if (at >= 0 && at < 6) blocks.splice(0, at + 1);
  return {
    title, blocks,
    by: clean(meta("author") || best.querySelector("[rel=author], [itemprop=author]")?.textContent || "") || null,
    language: best.closest("[lang]")?.lang || null,
    rightToLeft: getComputedStyle(best).direction === "rtl",
  };
}

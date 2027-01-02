// Runs in every page and frame, right after page.js. It asks VANTA what to hide here, tells it the classes, ids, pictures and frames
// that appear, and hides what comes back. The page can see and undo what is done here, and could send the same messages: all it can learn
// is what is hidden on it and which addresses are blocked, which it finds out anyway by asking for them.
(() => {
  const port = window.chrome?.webview;
  if (!port?.postMessage || !/^(https?|about|blob|data):$/.test(location.protocol)) return;
  const post = port.postMessage.bind(port);
  const later = setTimeout.bind(window);
  const sheet = new CSSStyleSheet();
  let style = "", steps = [], general = true, waiting = false, busy = false;
  const seen = new Set(), waits = new Map(), holes = new WeakMap();
  let classes = [], ids = [], looks = [], roots = [document], stale = true, number = 0;

  // A style tag is refused by strict sites. A page that sets its own list of sheets drops this one, so it is looked after.
  // One that writes itself anew drops the listeners too.
  const wear = () => {
    if (style && !document.adoptedStyleSheets.includes(sheet)) document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    addEventListener("error", look, true);
    document.addEventListener("load", look, true); // never reaches the window
  };

  // In a form, `form.style` and `form.id` are its fields of that name.
  const attribute = Function.prototype.call.bind(Element.prototype.getAttribute);
  const formStyle = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "style").get;
  const styleOf = (element) => (element instanceof HTMLFormElement ? formStyle.call(element) : element.style);
  const before = new WeakMap();
  const gone = (own) => own.getPropertyValue("display") === "none" && own.getPropertyPriority("display") === "important";
  const hide = (element) => {
    const own = styleOf(element);
    if (gone(own)) return;
    before.set(element, [own.getPropertyValue("display"), own.getPropertyPriority("display")]);
    own.setProperty("display", "none", "important");
  };
  const show = (element) => {
    if (before.has(element) && gone(styleOf(element))) styleOf(element).setProperty("display", ...before.get(element));
    before.delete(element);
  };

  const note = (kind, name, list) => {
    const key = kind + name;
    if (!name || name.length > 200 || seen.has(key)) return;
    if (seen.size > 50000) seen.clear();
    seen.add(key);
    list.push(name);
  };
  const names = (element) => {
    note("#", attribute(element, "id"), ids);
    for (const name of attribute(element, "class")?.split(/\s+/) ?? []) note(".", name, classes);
  };

  // What a rule says beyond CSS: [{type, arg}, …], each step from the elements of the last.
  const pattern = (text) => {
    const regex = /^\/(.+)\/([a-z]*)$/s.exec(text);
    if (regex) return new RegExp(regex[1], regex[2]);
    return { test: (value) => value.includes(text) };
  };
  const bare = (text) => text.replace(/^(["'])(.*)\1$/s, "$2");
  const styled = (pseudo) => (nodes, arg) => {
    const colon = arg.indexOf(":"), name = arg.slice(0, colon).trim(), value = bare(arg.slice(colon + 1).trim());
    const wanted = value.startsWith("/") ? pattern(value) : { test: (v) => v === value || v === `"${value}"` };
    return nodes.filter((n) => n instanceof Element && wanted.test(getComputedStyle(n, pseudo).getPropertyValue(name)));
  };
  const css = (nodes, arg) => {
    if (!arg && nodes[0] !== document) return nodes;
    if (!arg || /[\s>+~]$/.test(arg)) arg += "*";
    return nodes.flatMap((n) => {
      if (n === document) return [...document.querySelectorAll(arg)];
      // What follows an earlier step goes on from its elements: `:not(…)`, `> a`, ` b`, `+ c`.
      if (/^\s*[+~]/.test(arg)) return [...(n.parentElement?.querySelectorAll(`:scope > :nth-child(${[...n.parentElement.children].indexOf(n) + 1}) ${arg}`) ?? [])];
      if (/^[\s>]/.test(arg)) return [...n.querySelectorAll(`:scope ${arg}`)];
      return n.matches(arg) ? [n] : [];
    });
  };
  // Where the bracket ends that was opened just before `at`; with `comma`, or the first comma outside of any.
  const end = (text, at, comma) => {
    for (let depth = 1, quote = ""; at < text.length; at++) {
      const c = text[at];
      if (c === "\\") at++;
      else if (quote) quote = c === quote ? "" : quote;
      else if (/["']/.test(c) && /[\s(=,]/.test(text[at - 1] ?? " ")) quote = c;
      else if (c === "(" || c === "[") depth++;
      else if ((c === ")" || c === "]") && !--depth) return at;
      else if (comma && c === "," && depth === 1) return at;
    }
    return text.length;
  };
  const parts = (text) => {
    const list = [];
    for (let at = 0, to; at < text.length; at = to + 1) list.push(text.slice(at, (to = end(text, at, true))).trim());
    return list;
  };
  // A selector with such steps in its `:has(…)` and `:not(…)`, which is how most rules find a post by the word "Sponsored" in it.
  const find = (nodes, text) => {
    const next = /\[|:([a-z-]+)\(/g;
    for (let m; (m = next.exec(text)); ) {
      const from = next.lastIndex, to = end(text, from), body = text.slice(from, to), name = m[1];
      const inside = (name === "has" || name === "not") && /:(has-text|matches-|min-text|upward|xpath)/.test(body);
      if (!inside && !(name && Object.hasOwn(does, name))) {
        next.lastIndex = to + 1;
        continue;
      }
      let found = css(nodes, text.slice(0, m.index));
      if (!inside) found = does[name](found, body);
      else {
        const within = parts(body).map((part) => (name === "has" && !/^[>+~]/.test(part) ? ` ${part}` : part));
        found = found.filter((n) => within.some((part) => find([n], part).length) === (name === "has"));
      }
      return to + 1 < text.length ? find(found, text.slice(to + 1)) : found;
    }
    return css(nodes, text);
  };
  const does = {
    "css-selector": (nodes, arg) => (nodes[0] === document ? parts(arg).flatMap((part) => find(nodes, part)) : find(nodes, arg)),
    "has-text": (nodes, arg) => { const wanted = pattern(bare(arg)); return nodes.filter((n) => wanted.test(n.textContent)); },
    "matches-attr": (nodes, arg) => {
      const [, name, value] = /^(\/.+?\/[a-z]*|"[^"]*"|'[^']*'|[^=]*)(?:=(.*))?$/s.exec(arg) ?? [];
      if (!name) return [];
      const key = bare(name), is = value === undefined ? null : pattern(bare(value));
      const named = key.startsWith("/") ? pattern(key) : { test: (n) => n === key };
      return nodes.filter((n) => [...n.attributes].some((a) => named.test(a.name) && (!is || is.test(a.value))));
    },
    "matches-css": styled(null),
    "matches-css-before": styled("::before"),
    "matches-css-after": styled("::after"),
    "matches-path": (nodes, arg) => (pattern(arg).test(location.pathname + location.search) ? nodes : []),
    "min-text-length": (nodes, arg) => nodes.filter((n) => n.textContent.length >= +arg),
    upward: (nodes, arg) => nodes.flatMap((n) => {
      let up = n;
      if (/^\d+$/.test(arg)) for (let i = +arg; i > 0 && up; i--) up = up.parentElement;
      else up = n.parentElement?.closest(arg);
      return up && up !== document.documentElement ? [up] : [];
    }),
    xpath: (nodes, arg) => nodes.flatMap((n) => {
      const found = document.evaluate(bare(arg), n, null, XPathResult.ORDERED_NODE_SNAPSHOT_TYPE, null);
      return Array.from({ length: found.snapshotLength }, (_, i) => found.snapshotItem(i)).filter((e) => e instanceof Element);
    }),
  };
  const act = (element, action) => {
    if (!action) return void hide(element);
    if (action.type === "remove") element.remove();
    else if (action.type === "remove-attr") element.removeAttribute(action.arg);
    else if (action.type === "remove-class") element.classList.remove(action.arg);
    else if (action.type === "style") {
      for (const part of action.arg.split(";")) {
        const colon = part.indexOf(":"), value = part.slice(colon + 1).trim();
        if (colon > 0) element.style.setProperty(part.slice(0, colon).trim(), value.replace(/\s*!important$/, ""), value.endsWith("!important") ? "important" : "");
      }
    }
  };
  // What is hidden by its text, and whether it stays so for good: once it is hidden, how it looked can't be asked again.
  const posts = new Map();
  // Returns how long it took.
  const run = () => {
    const begun = performance.now();
    const found = new Set();
    stale = false;
    steps = steps.filter((rule) => {
      try {
        const first = rule.selector[0]?.type === "css-selector" ? [document] : /^(matches-path|xpath)$/.test(rule.selector[0]?.type) ? [document] : [...document.querySelectorAll("*")];
        let nodes = first;
        for (const step of rule.selector) nodes = nodes.length ? does[step.type](nodes, step.arg) : nodes;
        const looks = rule.selector.some((step) => /matches-css/.test(step.type + step.arg));
        for (const node of new Set(nodes)) {
          if (!(node instanceof Element)) continue;
          act(node, rule.action);
          if (rule.action) continue;
          found.add(node);
          posts.set(node, looks || posts.get(node));
        }
        return true;
      } catch {
        return false; // a rule Chromium can't read would fail every time
      }
    });
    // Long lists use their boxes again: what was an advert is a friend's post now.
    for (const [node, stays] of posts) {
      if (found.has(node) || (stays && node.isConnected)) continue;
      posts.delete(node);
      show(node);
    }
    return performance.now() - begun;
  };

  const flush = () => {
    waiting = false;
    wear();
    let rest = 50;
    for (const root of roots.splice(0)) {
      if (!general) break;
      if (root instanceof Element) names(root);
      for (const element of root.querySelectorAll("[id],[class]")) names(element);
    }
    // At most a tenth of the page's time, however much the page changes.
    if (steps.length && stale) rest = Math.max(100, run() * 10);
    if (classes.length || ids.length || looks.length) {
      post({ vanta: "block", classes: classes.splice(0, 2000), ids: ids.splice(0, 2000), looks: looks.splice(0, 200) });
    }
    busy = true;
    later(() => {
      busy = false;
      if (roots.length || classes.length || ids.length || looks.length || (steps.length && stale)) soon(0);
    }, rest);
  };
  const soon = (wait) => {
    if (waiting || busy) return;
    waiting = true;
    later(flush, wait);
  };
  const changed = (records) => {
    for (const record of records) {
      if (record.type === "attributes") names(record.target);
      else if (general) for (const node of record.addedNodes) if (node instanceof Element) roots.push(node);
    }
    // Everything at once costs less than very many pieces.
    if (roots.length > 500) roots = [document];
    stale = true;
    soon(0);
  };
  const watcher = new MutationObserver(changed);
  watcher.observe(document, { childList: true, subtree: true, attributes: true, attributeFilter: ["class", "id"] });

  // A blocked picture or frame leaves a hole. VANTA says which ones it blocked.
  function look(event) {
    const element = event.target, kind = { IMG: "image", IFRAME: "frame" }[element?.tagName];
    const url = element?.currentSrc || element?.src;
    if (!kind) return;
    // It has something else in it now.
    if (holes.has(element) && holes.get(element) !== url) show(element), holes.delete(element);
    if ((kind === "image" && event.type === "load") || !/^https?:/.test(url) || url.length > 8000) return;
    waits.set(++number, [new WeakRef(element), url]);
    if (waits.size > 1000) waits.delete(number - 1000);
    looks.push({ number, kind, url });
    soon(0);
  }

  port.addEventListener("message", ({ data }) => {
    if (data?.vanta !== "hide") return;
    if (data.start) {
      general = data.general;
      steps = data.steps;
      if (!general && !steps.length && !data.css) watcher.disconnect();
      else if (steps.length) soon(0);
    }
    if (data.css) {
      style += data.css;
      // In a layer, what is important wins over whatever the page calls important.
      sheet.replaceSync(`@layer{${style}}`);
      wear();
    }
    for (const one of data.gone ?? []) {
      const [element, url] = [waits.get(one)?.[0].deref(), waits.get(one)?.[1]];
      if (!element || url !== (element.currentSrc || element.src)) continue;
      holes.set(element, url);
      hide(element);
    }
  });
  wear();
  post({ vanta: "block", start: true });
  document.addEventListener("DOMContentLoaded", wear);
})();

// Small things about text and numbers that controls share.

const SIGNS: Record<string, string> = {
  Plus: "+", Minus: "-", Comma: ",", Period: ".", Slash: "/", Semicolon: ";", Backquote: "`", BracketLeft: "[", Backslash: "\\", BracketRight: "]", Quote: "'",
  Left: "←", Right: "→", Up: "↑", Down: "↓", Escape: "Esc", PageUp: "Page Up", PageDown: "Page Down", Delete: "Del", Insert: "Ins",
  BrowserBack: "Back key", BrowserForward: "Forward key", BrowserRefresh: "Refresh key", BrowserHome: "Home key",
};
/** Preact leaves numbers in styles as they are. */
export const px = (length: number | string | undefined) => (typeof length === "number" ? `${length}px` : length);

/** How a shortcut is written for people: `Ctrl+Shift+Comma` is `Ctrl Shift ,`. */
export const keyWords = (shortcut: string) => shortcut.split("+").map((part) => SIGNS[part] ?? part).join(" ");
/** The same for `aria-keyshortcuts`. */
export const ariaKeys = (shortcut: string) => shortcut.split("+").map((part) => ({ Ctrl: "Control", Left: "ArrowLeft", Right: "ArrowRight", Up: "ArrowUp", Down: "ArrowDown" })[part] ?? (SIGNS[part]?.length === 1 ? SIGNS[part] : part)).join("+");

// The names `vanta-core/src/keys.rs` gives to Windows' key codes, which are also what `keyCode` holds.
const NAMED: Record<number, string> = {
  8: "Backspace", 9: "Tab", 13: "Enter", 27: "Escape", 32: "Space", 33: "PageUp", 34: "PageDown", 35: "End", 36: "Home", 37: "Left", 38: "Up", 39: "Right", 40: "Down",
  45: "Insert", 46: "Delete", 107: "Plus", 109: "Minus", 166: "BrowserBack", 167: "BrowserForward", 168: "BrowserRefresh", 172: "BrowserHome",
  186: "Semicolon", 187: "Plus", 188: "Comma", 189: "Minus", 190: "Period", 191: "Slash", 192: "Backquote", 219: "BracketLeft", 220: "Backslash", 221: "BracketRight", 222: "Quote",
};
/** What was pressed, in the program's own writing: `Ctrl+Shift+T`. Nothing while only Ctrl, Alt or Shift is down. */
export function pressed(e: { keyCode: number; ctrlKey: boolean; altKey: boolean; shiftKey: boolean }): string | undefined {
  const code = e.keyCode;
  const key = (code >= 48 && code <= 57) || (code >= 65 && code <= 90) ? String.fromCharCode(code)
    : code >= 96 && code <= 105 ? String(code - 96)
    : code >= 112 && code <= 135 ? `F${code - 111}`
    : NAMED[code];
  return key && `${e.ctrlKey ? "Ctrl+" : ""}${e.altKey ? "Alt+" : ""}${e.shiftKey ? "Shift+" : ""}${key}`;
}

const fold = (text: string) => text.normalize("NFD").replace(/\p{M}/gu, "").toLocaleLowerCase();
/** Typing to find a line: which one the letters mean, starting after `from`. The same letter again goes to the next one. */
export function typed(labels: readonly string[], letters: string, from: number): number {
  const same = [...letters].every((c) => c === letters[0]);
  const wanted = fold(same ? letters[0]! : letters);
  const first = same ? from + 1 : Math.max(from, 0);
  for (let i = 0; i < labels.length; i++) {
    const at = (first + i) % labels.length;
    if (fold(labels[at]!).startsWith(wanted)) return at;
  }
  return -1;
}
/** Collects letters typed within a moment of each other. */
export function letters() {
  let text = "", last = 0;
  return (key: string) => {
    const now = Date.now();
    text = now - last > 700 ? key : text + key;
    last = now;
    return text;
  };
}

/** The marks of a scale from `min` to `max`: one for each `each`, a long one for each `long`, always at round values. */
export function graduate(min: number, max: number, step: number, most = 50): { at: number; long: boolean }[] {
  const span = max - min;
  let each = step;
  while (span / each > most) each = [2, 2.5, 2].reduce((n, by) => (span / n > most ? n * by : n), each);
  const long = [5, 10, 4, 2].map((n) => n * each).find((n) => Math.abs(max / n - Math.round(max / n)) < 1e-6 && span / n <= 8 && span / n >= 1) ?? 10 * each;
  const near = (a: number, b: number) => Math.abs(a / b - Math.round(a / b)) < 1e-6;
  const marks = [];
  for (let n = Math.ceil(min / each - 1e-6); n * each <= max + each * 1e-6; n++) {
    const value = n * each;
    marks.push({ at: span ? (value - min) / span : 0, long: near(value, long) || near(value - min, span || 1) });
  }
  return marks;
}

/** The nearest value a slider can have. */
export function snap(value: number, min: number, max: number, step: number) {
  const places = (String(step).split(".")[1] ?? "").length;
  return Number(Math.min(max, Math.max(min, min + Math.round((value - min) / step) * step)).toFixed(places));
}

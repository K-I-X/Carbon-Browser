// What this page knows: the search it was opened for, what was found, and what the person did with it. The search is the address,
// what was chosen and opened is in the history entry, so going back brings the very same page.
import { batch, computed, effect, signal } from "@preact/signals";
import type { Boot } from "../api/gen/Boot";
import type { Found } from "../api/gen/Found";
import type { Results } from "../api/gen/Results";
import type { Search } from "../api/gen/Search";
import type { SearchBoot } from "../api/gen/SearchBoot";
import type { Source } from "../api/gen/Source";
import { call, on } from "../bridge";
import { boot as shared, kept } from "../state/store";
import { read, span, USUAL, write, type Usual } from "./address";
import { begin } from "./link";
import { blocks, type Block } from "./blocks";
import { late, settle } from "./settle";
import { isArabic, WORDS, Writing } from "./words";

export const boot = signal<SearchBoot>(null!);
export const sources = signal<Source[]>([]);
let settled = true;

const text = (key: string) => {
  const value = kept.value[key];
  return typeof value === "string" && value ? value : null;
};
export const flag = (key: string, otherwise: boolean) => (typeof kept.value[key] === "boolean" ? (kept.value[key] as boolean) : otherwise);
export const fixed = (key: string) => boot.value.fixed.includes(key);

/** Changes a setting of this page. It is there at once, and back as it was when the program can't keep it. */
export function set(key: string, value: string | boolean | string[]) {
  const before = kept.value[key] ?? null;
  kept.value = { ...kept.value, [key]: value };
  return call("search", { cmd: "set", key, value }).catch((error: Error) => {
    kept.value = { ...kept.value, [key]: before };
    throw error;
  });
}
export const setting = (key: string) => kept.value[key];

/** What the settings say about every search. */
export const wished = computed((): Usual => ({
  language: text("search.language"), region: text("search.region"), near: text("search.near"),
  safe: (["strict", "moderate", "off"] as const).find((s) => s === text("search.safe")) ?? "moderate",
}));
const usual = () => (settled ? wished.value : USUAL);

export const search = signal<Search>(read(""));
/** The ready-made span in the address, like `7d`. */
export const ago = span(location.search);
/** The address of another search. Links use it, so the middle button and Ctrl work as on any page. */
export const to = (change: Partial<Search>, span: string | null = "from" in change ? null : ago) =>
  // Any other change starts from the first page again.
  write({ ...search.value, page: 1, ...change }, usual(), span);
export const go = (change: Partial<Search>, span?: string | null) => location.assign(to(change, span));
/** The same search for other words: what was decided about the old words goes, what the person filters by stays. */
export const words = (text: string): Partial<Search> => ({ text, asTyped: false, plain: false });

const tongue = computed(() => {
  const wanted = text("search.pageLanguage");
  return wanted === "en" || wanted === "ar" ? wanted : isArabic(search.value.text) ? "ar" : "en";
});
/** The page's words: `say.value.search`. */
export const say = computed(() => WORDS[tongue.value]);
export const rtl = computed(() => tongue.value === "ar" || isArabic(search.value.text));
export const writing = computed(() => new Writing(tongue.value, search.value.region ?? wished.value.region));
/** Miles and Fahrenheit, or what most of the world uses. */
export const imperial = computed(() => {
  const wanted = text("search.units");
  return wanted === "imperial" || (wanted !== "metric" && ["US", "LR", "MM"].includes(search.value.region ?? wished.value.region ?? ""));
});

// --- what was found ---

export const results = signal<Results | null>(null);
/** Why there is nothing, when the search itself went wrong. */
export const trouble = signal<string | null>(null);
/** The page from top to bottom, and what stands beside it. Only ever added to below what was seen. */
export const main = signal<Block[]>([]);
export const side = signal<Block[]>([]);
/** What is said above the results: what was known when they were first drawn. Anything later is said at the end of the page. */
export const noted = signal<string[]>([]);
export const ruled = (r: Results) => r.notes.some((n) => n.kind === "hidden" || n.kind === "lens") || r.items.some((i) => i.moved);
export const noteKey = (note: Results["notes"][number]) => `${note.kind} ${note.what}`;
const allNotes = (r: Results) => [...(r.spelling ? ["spelling"] : []), ...(ruled(r) ? ["rules"] : []), ...r.notes.map(noteKey)];
/** Results that came late and belong higher up. */
export const behind = signal(0);
/** Is there room beside the results? */
export const wide = signal(innerWidth >= 1180);

/** The lowest place on the page that was ever on the screen. */
let lowest = 0;
const look = () => void (lowest = Math.max(lowest, scrollY + innerHeight));
function seen() {
  look();
  let count = 0;
  for (const element of document.querySelectorAll<HTMLElement>("[data-block]")) {
    if (element.getBoundingClientRect().top + scrollY >= lowest) break;
    count++;
  }
  return count;
}

export function take(next: Results, order = false) {
  // A late answer to another question.
  if (next.search.text !== search.peek().text || next.search.kind !== search.peek().kind) return;
  if (!flag("search.discussions", true)) next = { ...next, groups: next.groups.filter((g) => g.kind !== "discussions") };
  const wanted = blocks(next, wide.peek()), before = main.peek(), count = order ? 0 : seen();
  batch(() => {
    results.value = next;
    trouble.value = null;
    if (!count) noted.value = allNotes(next);
    // What comes too late for the top goes beside the results, where nothing has to make room for it.
    const tardy = count && wide.peek() ? wanted.main.filter((b) => (b.is === "answer" || b.is === "card") && !before.some((o) => o.key === b.key)) : [];
    main.value = settle(before, wanted.main.filter((b) => !tardy.includes(b)), count);
    side.value = settle(side.peek(), [...wanted.side, ...tardy], order ? 0 : side.peek().length);
    behind.value = count ? late(main.value.filter((b) => b.is === "found"), wanted.main.filter((b) => b.is === "found")) : 0;
  });
  keep();
}
/** The person asked for the order the newest answer has. */
export const inOrder = () => results.value && take(results.value, true);

let asked: Promise<void> | null = null;
/** Asks, or asks again. The program goes on with this very search when it is already running it. */
export function ask() {
  if (!search.value.text.trim()) return;
  asked = call<Results, "search">("search", { cmd: "run", search: search.value }).then((found) => take(found), (error: Error) => void (trouble.value = error.message));
}
/** The program can only say something about results it has found for this page itself. Those that came with the page or from the
 * history are looked for again first, and stay where they are. */
export async function alive() {
  if (!asked) ask();
  await asked;
  if (trouble.value) throw new Error(trouble.value);
  if (results.value?.done) return;
  let stop = () => {};
  // A source that never answers must not keep the person waiting: after this the program says what it knows.
  await new Promise<void>((ready) => (setTimeout(ready, 5000), (stop = effect(() => void (results.value?.done && ready())))));
  stop();
}
/** After the person changed a rule: what is there now may look different. */
export function afresh() {
  lowest = 0;
  main.value = side.value = [];
  ask();
}

// --- what the person did ---

/** The results chosen for comparing, in the order they were chosen. */
export const chosen = signal<Found[]>([]);
export const isChosen = (url: string) => chosen.value.some((f) => f.url === url);
/** What was opened on the page: questions, by their key. */
export const opened = signal<string[]>([]);
/** Where the keyboard is among the results, for coming back to it. */
export const at = signal<string | null>(null);
/** The picture in the large view. */
export const viewed = signal<string | null>(null);

interface Entry {
  results: Results | null;
  main: string[];
  side: string[];
  noted: string[];
  chosen: Found[];
  opened: string[];
  at: string | null;
  /** Was the keyboard on that result? */
  held: boolean;
  viewed: string | null;
  top: number;
  height: number;
  lowest: number;
}
let waiting = 0;
function writeEntry() {
  clearTimeout(waiting);
  const entry: Entry = { results: results.peek(), main: main.peek().map((b) => b.key), side: side.peek().map((b) => b.key), noted: noted.peek(), chosen: chosen.peek(), opened: opened.peek(), at: at.peek(), held: !!document.activeElement?.closest("[data-result]"), viewed: viewed.peek(), top: scrollY, height: document.body.offsetHeight, lowest };
  try {
    history.replaceState(entry, "");
  } catch { /* More than a history entry can hold: then going back asks again. */ }
}
/** Soon, and once for everything that happens together. */
const keep = () => {
  clearTimeout(waiting);
  waiting = window.setTimeout(writeEntry, 250);
};

function restore(): boolean {
  const entry = history.state as Entry | null;
  const how = (performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming | undefined)?.type;
  if (how !== "back_forward" || !entry?.results) return false;
  const all = blocks(entry.results, wide.value);
  const order = (list: Block[], keys: string[]) => keys.flatMap((key) => list.find((b) => b.key === key) ?? []);
  const every = [...all.main, ...all.side];
  results.value = entry.results;
  main.value = order(every, entry.main);
  side.value = order(every, entry.side);
  [noted.value, chosen.value, opened.value, at.value, viewed.value, lowest] = [entry.noted, entry.chosen, entry.opened, entry.at, entry.viewed, entry.lowest];
  return true;
}
/** Before the first frame is drawn, so the page is never seen anywhere else. */
export function returnTo() {
  const entry = history.state as Entry | null;
  if (!back || !entry) return;
  // Pictures and fonts may still be on their way, and a shorter page can't be scrolled as far.
  document.body.style.minHeight = `${entry.height}px`;
  scrollTo(0, entry.top);
  if (entry.held && entry.at) document.querySelector<HTMLElement>(`[data-block="${CSS.escape(entry.at)}"] [data-result]`)?.focus({ preventScroll: true });
}
let back = false;

export async function start() {
  const begun = await begin();
  settled = begun.settled;
  boot.value = begun.boot;
  sources.value = begun.boot.sources;
  kept.value = begun.boot.settings;
  // The look, the controls and the motion read the settings of the window; here these are the same thing.
  shared.value = { settings: begun.boot.settings } as Boot;
  search.value = { ...read(location.search, usual()) };

  history.scrollRestoration = "manual";
  // A picture picked on the page before this one.
  if (search.value.kind === "images" && location.hash.length > 1) viewed.value = decodeURIComponent(location.hash.slice(1));
  back = restore();
  on<Results>("search.results", (next) => take(next));
  const given = begun.boot.results;
  if (!back && given) take(given);
  if (!results.value?.done) ask();
  if (!sources.value.length) call<Source[], "search">("search", { cmd: "sources" }).then((list) => void (sources.value = list), () => {});

  effect(() => (void [chosen.value, opened.value, at.value, viewed.value], keep()));
  addEventListener("scroll", () => (look(), keep()), { passive: true });
  addEventListener("pagehide", writeEntry);
  addEventListener("resize", () => {
    if (wide.value === innerWidth >= 1180) return;
    wide.value = !wide.value;
    // The whole page is laid out anew anyway, so the blocks can go to their new places too.
    inOrder();
  });
  on<Boot["settings"]>("settings.changed", (changed) => void (kept.value = { ...kept.value, ...changed }));
  effect(() => {
    const root = document.documentElement;
    root.lang = tongue.value;
    root.dir = rtl.value ? "rtl" : "ltr";
    document.title = search.value.text ? `${search.value.text} - VANTA Search` : "VANTA Search";
  });
}
/** The source that is the map: VANTA's own, with details for Kuwait only. */
export const MAP = "vanta-map";
export const sourceName = (id: string) => {
  const source = sources.value.find((s) => s.id === id);
  return id === MAP ? say.value.map : source?.own ? say.value.own : (source?.name ?? id);
};

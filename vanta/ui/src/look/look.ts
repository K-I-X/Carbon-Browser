// Puts the chosen look on the page. Importing this is enough: it follows the settings from then on. Components read CSS
// variables; the few that draw or measure by themselves (a dial, a long list) read the signals below.
import { computed, effect, signal } from "@preact/signals";
import { boot, settings, win } from "../state/store";
import "./look.css";
import { THEMES } from "./themes";
import { colours, isDark, type Colours, type Hex, type Theme, type Wish } from "./theme";

function read(key: string, otherwise: string): string;
function read(key: string, otherwise: number): number;
function read(key: string, otherwise: boolean): boolean;
function read(key: string, otherwise: unknown) {
  const value = settings.value[key];
  return typeof value === typeof otherwise ? value : otherwise;
}

const light = matchMedia("(prefers-color-scheme: light)");
const day = signal(light.matches);
light.addEventListener("change", () => (day.value = light.matches));

/** A theme being looked at before it is chosen. It is worn until this is null again. */
export const trying = signal<Theme | null>(null);

/** The theme that is worn. */
export const theme = computed((): Theme => {
  const wanted = !read("appearance.followWindows", false) ? read("appearance.theme", "obsidian")
    : day.value ? read("appearance.dayTheme", "glacier") : read("appearance.nightTheme", "obsidian");
  return trying.value ?? THEMES.find((t) => t.id === wanted) ?? THEMES[0]!;
});

/** What the person wants on top of any theme. */
export const wish = computed((): Wish => ({
  accent: (trying.value || !read("appearance.ownAccent", false) ? "" : read("appearance.accent", "#dddee3")) as Hex || undefined,
  strong: read("accessibility.contrast", "system") === "more" || win.value?.highContrast,
  glass: win.value?.backdrop ? read("appearance.seeThrough", 35) / 100 : 0,
}));
export const worn = computed(() => colours(theme.value, wish.value));

/** The height of a tab, a line in a list and so on, in pixels. In CSS it is `--row`. */
export const row = computed(() => Number(read("appearance.rows", "32")));

/** How much VANTA moves. Windows' own wish for less wins, unless the person said in Accessibility that it shouldn't. */
export const life = computed((): "full" | "calm" | "off" => {
  const motion = read("accessibility.motion", "system"), wanted = read("appearance.life", "full");
  if (motion === "less" || (motion === "system" && win.value?.reducedMotion)) return "off";
  return wanted === "calm" || wanted === "off" ? wanted : "full";
});
/** Nothing slides or grows, things only fade. */
export const calm = computed(() => life.value === "off");
/** How long something that takes `n` milliseconds should take for this person, for `element.animate`. */
export const ms = (n: number) => (calm.peek() ? 0 : n / read("appearance.speed", 1));

const names = new Map<string, string>();
const variable = (name: string) => {
  let made = names.get(name);
  if (!made) names.set(name, (made = `--${name.replace(/[A-Z0-9]+$|[A-Z]/g, (c) => (/\d/.test(c) ? c : `-${c.toLowerCase()}`))}`));
  return made;
};

/** Dresses one element, and everything in it, in a theme. Used for the whole window, and to show a theme in a small picture. */
export function dress(element: HTMLElement, colours: Colours, dark: boolean) {
  for (const [name, colour] of Object.entries(colours)) element.style.setProperty(variable(name), colour);
  element.dataset.tone = dark ? "dark" : "light";
}

const root = document.documentElement;
// The browser can only fade a variable when it knows that it is a colour.
for (const name of Object.keys(worn.peek())) CSS.registerProperty({ name: variable(name), syntax: "<color>", inherits: true, initialValue: "#0000" });

effect(() => {
  // Before the program has said what the settings are there is nothing to draw, and the wrong theme would flash.
  if (!boot.value) return;
  dress(root, worn.value, isDark(theme.value));
  root.style.setProperty("--row", `${row.value}px`);
  root.style.setProperty("--r-pane", `${read("appearance.corners", 7)}px`);
  root.style.setProperty("--speed", String(read("appearance.speed", 1)));
  root.style.setProperty("--row-icon", row.value < 32 ? "16px" : "20px");
  root.dataset.life = life.value;
  root.dataset.focus = read("accessibility.focus", false) ? "always" : "keyboard";
  // The first theme is simply there. Later ones fade in.
  if (!root.dataset.worn) requestAnimationFrame(() => requestAnimationFrame(() => (root.dataset.worn = "")));
});

/** One pixel of the screen, so that hairlines and marks stay sharp when Windows scales by 125 or 150%. */
function pixel() {
  root.style.setProperty("--px", `${1 / devicePixelRatio}px`);
  matchMedia(`(resolution: ${devicePixelRatio}dppx)`).addEventListener("change", pixel, { once: true });
}
pixel();

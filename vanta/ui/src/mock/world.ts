// What the stand-in knows: a believable window with a few days of use in it.
import type { Boot } from "../api/gen/Boot";
import type { Folder } from "../api/gen/Folder";
import type { Tab } from "../api/gen/Tab";

const asked = new URLSearchParams(location.search);
const HOUR = 3_600_000;
let made = 0;
export const newId = (kind: string) => `${kind}${++made}`;

/** A site's icon, drawn from its colour and a letter or a shape, so that none has to be fetched. */
const site = (colour: string, shape: string, ink = "#fff") =>
  `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><rect width="24" height="24" rx="5" fill="${colour}"/><g fill="${ink}" stroke="${ink}" stroke-width="0">${shape}</g></svg>`)}`;
const letter = (l: string) => `<text x="12" y="17.3" font-family="Georgia,serif" font-weight="700" font-size="15" text-anchor="middle">${l}</text>`;
const ICONS = {
  meridian: site("#f4f4f4", `<ellipse cx="12" cy="12" rx="4.5" ry="8" fill="none" stroke="#111" stroke-width="2"/><path d="M12 4v16" stroke="#111" stroke-width="2"/>`, "#111"),
  archive: site("#25408f", `<circle cx="12" cy="12" r="3.5"/><path d="M3 15c6 2 12 0 18-7" fill="none" stroke-width="2.4" stroke="#f16a50"/>`),
  handbook: site("#efe6d8", `<path d="M6 5h5v14H6zM13 5h5v14h-5z" fill="#b0452f"/>`),
  chip: site("#0f766e", `<path d="M7 7h10v10H7z"/>`),
  drizzle: site("#4b4b8f", `<path d="M6 6h5v5H6zM13 13h5v5h-5z"/><path d="M13 6h5v5h-5zM6 13h5v5H6z" opacity=".45"/>`),
  redshift: site("#1b1d23", `<path d="M4 17c5 0 4-10 8-10s3 10 8 10" fill="none" stroke="#ff6b5f" stroke-width="2.4"/>`),
  music: site("#e5a823", `<path d="M7 9v6M12 6v12M17 9v6" stroke-width="2.6" stroke="#1b1508"/>`),
  flight: site("#2f86d6", `<path d="M4 12 20 5l-5 15-3-6z"/>`),
  lens: site("#eeeeee", `<circle cx="12" cy="12" r="7.5" fill="#17181c"/><circle cx="12" cy="12" r="3.4" fill="#5b6472"/>`),
  code: site("#2b313b", `<path d="M9 7l-5 5 5 5M15 7l5 5-5 5" fill="none" stroke-width="2.2"/>`),
  invoice: site("#2f9e63", `<path d="M6 5h12v14l-3-2-3 2-3-2-3 2z"/>`),
  bread: site("#c98a46", `<path d="M5 11a7 5 0 0 1 14 0v7H5z"/>`),
  weather: site("#3f6fb5", `<circle cx="9" cy="9" r="4" fill="#ffd15c"/><path d="M6 18a4 4 0 0 1 1-7 5 5 0 0 1 9 1 3 3 0 0 1 1 6z"/>`),
  video: site("#d23b34", `<path d="M9.5 7.5v9l7.5-4.500z"/>`),
  mail: site("#dfe6f2", `<path d="M4 7h16v11H4z" fill="#3f6fb5"/><path d="M4 7l8 6 8-6" fill="none" stroke="#fff" stroke-width="1.8"/>`),
  calendar: site("#f3f5f8", `<path d="M4 5h16v5H4z" fill="#3b7ddd"/><path d="M7 13h4v4H7z" fill="#3b7ddd"/>`),
  chat: site("#6d54c9", `<path d="M5 6h14v9h-8l-4 4v-4H5z"/>`),
  docs: site("#3b7ddd", `<path d="M7 7h10M7 11h10M7 15h6" stroke-width="2"/>`),
  map: site("#8cc98a", `<path d="M12 5a5 5 0 0 1 5 5c0 4-5 9-5 9s-5-5-5-9a5 5 0 0 1 5-5z" fill="#d23b34"/>`),
  wiki: site("#f6f6f6", letter("W"), "#111"),
  nueva: site("#141414", letter("N"), "#f5ecd9"),
};

export const makeTab = (url: string, title: string, more: Partial<Tab> = {}): Tab => ({
  stage: "complete", id: newId("t"), window: "w1", space: "s1", folder: null, url, title, name: null, icon: null, customIcon: null, pinned: false,
  life: "awake", loading: false, canBack: false, canForward: false, audible: false, muted: false, zoom: 1,
  security: url.startsWith("https:") ? "secure" : "local", camera: false, microphone: false, color: null,
  lastActive: Date.now() - made * 61_000, snoozedUntil: null, ...more,
}) as Tab;
const folder = (id: string, name: string, color: string, more: Partial<Folder> = {}): Folder => ({ id, space: "s1", parent: null, name, color, icon: null, collapsed: false, ...more });

function usual() {
  const at = (url: string, title: string, icon: keyof typeof ICONS | null, more: Partial<Tab> = {}) => makeTab(`https://${url}`, title, { icon: icon && ICONS[icon], ...more });
  const old = (hours: number) => ({ life: "asleep" as const, lastActive: Date.now() - hours * HOUR });
  return [
    at("mail.example/inbox", "Inbox (4)", "mail", { pinned: true }), at("calendar.example/week", "This week", "calendar", { pinned: true }),
    at("chat.example/night-crew", "Night crew", "chat", { pinned: true }), at("docs.example/la-palma", "La Palma, 12 to 19 March", "docs", { pinned: true }),
    at("maps.example/la-palma", "La Palma", "map", { pinned: true, ...old(3) }),
    at("meridian.press/features/ten-days-on-an-empty-patch-of-sky", "Ten days on an empty patch of sky", "meridian", { folder: "f1", canBack: true, lastActive: Date.now() }),
    at("archive.example/deep-field", "Deep field, original 1996 release", "archive", { folder: "f1" }),
    at("handbook.example/wide-field/4", "Wide field camera handbook, chapter 4", "handbook", { folder: "f2" }),
    at("sensors.example/charge-transfer", "Charge transfer in old sensors", "chip", { folder: "f2" }),
    at("drizzle.example/docs", "Drizzle: joining dithered frames", "drizzle", { folder: "f2", ...old(2) }),
    at("redshift.example", "Redshift calculator", "redshift", { folder: "f1" }),
    at("radio.example/long-night", "Long night mix, side B", "music", { audible: true }),
    at("flights.example/spc", "Flights to La Palma, 12 March", "flight"), at("hire.example/300mm", "Hire a 300 mm f/2.8", "lens"),
    at("code.example/issues/1184", "Issue 1184: async traits in dyn", "code"), at("billing.example/0412", "Invoice 0412", "invoice", old(5)),
    at("bread.example/hydration", "Dough hydration table", "bread"), at("weather.example/roque", "Roque de los Muchachos, tonight", "weather"),
    at("video.example/servicing", "Servicing mission, full tape", "video"),
  ];
}
/** More than anybody can look over: long, empty, right-to-left and emoji titles among them, and icons that don't load. */
function crowd(count: number) {
  const names = Object.keys(ICONS) as (keyof typeof ICONS)[];
  const titles = ["Ten days on an empty patch of sky, a longer look at what nobody expected to find in it", "", "خرائط الكويت: حالة الطقس والمرور اليوم", "🔭🌌 Star party 2027 🎉", "שלום עולם", "Notes", "東京の天気予報", "a"];
  return Array.from({ length: count }, (_, i) => makeTab(`https://site${i}.example/page/${i}`, titles[i % titles.length]! && `${titles[i % titles.length]} ${i}`, {
    icon: i % 9 === 4 ? null : i % 9 === 7 ? "/missing.png" : ICONS[names[i % names.length]!], folder: i > 20 && i < 60 ? "f1" : i >= 60 && i < 80 ? "f2" : null,
    pinned: i < 3, life: i % 3 === 1 ? "asleep" : i % 7 === 2 ? "unloaded" : "awake", audible: i === 25,
  }));
}

const settings: Record<string, unknown> = { "tabs.layout": "horizontal", "tabs.previews": true };
for (const one of asked.get("set")?.split(",") ?? []) {
  const at = one.indexOf(":"), value = one.slice(at + 1);
  try {
    settings[one.slice(0, at)] = JSON.parse(value);
  } catch {
    settings[one.slice(0, at)] = value;
  }
}
// What the interface keeps for itself: `?keep={"tabs.side":"narrow"}`.
for (const [name, value] of Object.entries(JSON.parse(asked.get("keep") ?? "{}"))) {
  localStorage.setItem(`vanta.${name}`, JSON.stringify(value));
  // It has been read already: this is how it hears of another window's change.
  dispatchEvent(new StorageEvent("storage", { key: `vanta.${name}` }));
}

const many = Number(asked.get("crowd")), has = (name: string) => asked.has(name);
const tabs = many ? crowd(many) : has("few") ? [makeTab("vanta://newtab", "New tab"), makeTab("https://en.wikipedia.org/wiki/Vantablack", "Vantablack", { icon: ICONS.wiki })] : usual();

export const world = {
  version: "2.0.0", engine: "development", firstRun: has("first"), settings,
  window: { id: "w1", ghost: has("ghost"), focused: true, maximized: false, fullscreen: false, pageFullscreen: false, backdrop: has("backdrop"), reducedMotion: false, highContrast: false },
  tabs: {
    space: "s1", active: tabs.find((t) => t.url.includes("meridian"))?.id ?? tabs[has("few") ? 0 : 3]!.id, splits: [], tabs: [...tabs, ...(many || has("few") ? [] : [
      makeTab("https://news.example/morning", "Morning papers", { space: "s2", icon: ICONS.nueva }), makeTab("https://code.example/runtime", "runtime/src/task.rs", { space: "s2", icon: ICONS.code }),
      makeTab("https://code.example/changes/77", "Draft change, 14 files", { space: "s2", icon: ICONS.code, life: "asleep", lastActive: Date.now() - 4 * HOUR }),
    ])],
    folders: has("few") ? [] : [folder("f1", "Deep field", "f1"), folder("f2", "Cameras", "f2", { parent: many ? null : "f1" })],
  },
  spaces: [
    { id: "s1", name: "Night sky", icon: "research", color: "#6fa8dc", values: {}, isolated: false }, { id: "s2", name: "Work", icon: "work", color: "#d9a45b", values: {}, isolated: false },
    { id: "s3", name: "Games", icon: "game", color: "#7dbf93", values: {}, isolated: true },
  ],
} as unknown as Boot & { spaces: NonNullable<Boot["spaces"]> };
export const find = (id: string) => {
  const tab = world.tabs.tabs.find((t) => t.id === id);
  if (!tab) throw new Error("That tab is already closed.");
  return tab;
};

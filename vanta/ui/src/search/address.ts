// A search as the address of its page, and back. The address holds all of it, so back, a bookmark and a copied address mean the
// same search again. Rust reads it the same way for the first frame. An address can come from anywhere: every part is checked.
import type { Safe } from "../api/gen/Safe";
import type { Search } from "../api/gen/Search";
import type { SearchKind } from "../api/gen/SearchKind";

export const KINDS = ["web", "images", "videos", "news", "maps", "shopping", "discussions"] as const satisfies readonly SearchKind[];
const SAFE: readonly Safe[] = ["strict", "moderate", "off"];
export const DAY = 86_400_000;

/** What each kind can be filtered by besides date, language and region, and the values there are. An empty list: any short word. */
export const FILTERS: Record<SearchKind, Record<string, readonly string[]>> = {
  web: {},
  images: {
    size: ["small", "medium", "large"],
    shape: ["square", "wide", "tall"],
    colour: ["colour", "grey", "red", "orange", "yellow", "green", "blue", "purple", "brown", "black", "white"],
    type: ["photo", "drawing", "animated", "transparent"],
    licence: ["public", "share", "shareCommercially", "modify", "modifyCommercially"],
  },
  videos: { length: ["short", "medium", "long"], order: ["date"] },
  news: { outlet: [], order: ["date"] },
  maps: { open: ["now"] },
  shopping: { price: [], shop: [], stock: ["yes"] },
  discussions: { order: ["date"] },
};

/** What the person's settings say; an address that says nothing means these. */
export type Usual = Pick<Search, "language" | "region" | "safe" | "near">;
export const USUAL: Usual = { language: null, region: null, safe: "moderate", near: null };

export const blank = (text = "", usual: Usual = USUAL): Search => ({
  text, kind: "web", asTyped: false, from: null, to: null, lens: null, plain: false, filters: {}, page: 1, ...usual,
});

const short = (value: string | null, most = 80) => (value && value.length <= most && !/\p{Cc}/u.test(value) ? value : null);
const shaped = (value: string | null, shape: RegExp) => (value && shape.test(value) ? value : null);

/** `7d` is seven days before now, and stays that when the address is opened again next month. */
const AGO = /^(1|7|31|365)d$/;
const midnight = (text: string | null) => {
  const at = shaped(text, /^\d{4}-\d\d-\d\d$/) ? Date.parse(`${text}T00:00:00Z`) : NaN;
  return Number.isNaN(at) ? null : at;
};
export const day = (at: number) => new Date(at).toISOString().slice(0, 10);

/** Which of the ready-made spans the address asks for, like `7d`. */
export const span = (query: string) => shaped(new URLSearchParams(query).get("from"), AGO);

export function read(query: string, usual: Usual = USUAL, now = Date.now()): Search {
  const has = new URLSearchParams(query), get = (name: string) => has.get(name);
  const kind = KINDS.find((k) => k === get("kind")) ?? "web";
  const ago = AGO.exec(get("from") ?? "")?.[1], to = midnight(get("to"));
  const filters: Record<string, string> = {};
  for (const [name, values] of Object.entries(FILTERS[kind])) {
    const value = short(get(name));
    if (value && (!values.length || values.includes(value))) filters[name] = value;
  }
  const or = (name: string, shape: RegExp, other: string | null) => (has.has(name) ? shaped(get(name), shape) : other);
  return {
    text: (get("q") ?? "").slice(0, 1000), kind, asTyped: get("typed") === "1", plain: get("rules") === "0", filters,
    page: Math.min(100, Math.max(1, parseInt(get("page") ?? "1", 10) || 1)),
    language: or("lang", /^[a-z]{2,3}(-[A-Za-z\d]{2,8})*$/, usual.language),
    region: or("region", /^[A-Z]{2}$/, usual.region),
    safe: SAFE.find((s) => s === get("safe")) ?? usual.safe,
    near: has.has("near") ? short(get("near")) : usual.near,
    from: ago ? now - +ago * DAY : midnight(get("from")),
    // The last day counts too.
    to: to === null ? null : to + DAY - 1,
    lens: short(get("lens")),
  };
}

/** `ago` keeps a ready-made span as one. */
export function write(search: Search, usual: Usual = USUAL, ago: string | null = null): string {
  const out = new URLSearchParams({ q: search.text });
  const put = (name: string, value: string | null, unless: string | null = null) => value !== unless && out.set(name, value ?? "");
  put("kind", search.kind, "web");
  put("page", String(search.page), "1");
  put("typed", search.asTyped ? "1" : null);
  put("lang", search.language, usual.language);
  put("region", search.region, usual.region);
  put("from", ago ?? (search.from === null ? null : day(search.from)));
  put("to", search.to === null ? null : day(search.to));
  put("safe", search.safe, usual.safe);
  put("near", search.near, usual.near);
  put("lens", search.lens);
  put("rules", search.plain ? "0" : null);
  for (const name of Object.keys(FILTERS[search.kind])) put(name, search.filters[name] ?? null);
  return `?${out}`;
}

/** The same words as another kind. What only the old kind knows goes; time, place, lens and "as typed" stay. */
export const turned = (search: Search, kind: SearchKind): Search => ({ ...search, kind, page: 1, filters: {} });

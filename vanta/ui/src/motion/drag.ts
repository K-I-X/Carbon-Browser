// Picking things up. A list becomes sortable with `sort`, anything else that takes a dropped thing with `target`. The
// lifted row stays in the page as an empty place; a card follows the hand. The program decides the new order, so the card
// waits in its gap until the list has really changed.
import { body, hasBody, type Body } from "./body.ts";
import { life } from "./life.ts";
import { halt, run } from "./loop.ts";
import { boxIn, moves, type Box, type MovesWish } from "./moves.ts";
import { edge, nearest, slots, type Axis, type Slots } from "./order.ts";
import { CARD, PANEL } from "./spring.ts";

export interface SortWish extends MovesWish {
  /** The way the list runs. A grid is "both". */
  axis: Axis;
  id(row: HTMLElement): string;
  /** What is read out about a row, and shown on nothing. */
  name?(row: HTMLElement): string;
  /** Lists with the same group give and take each other's rows. */
  group?: string;
  /** May this row be lifted? */
  can?(row: HTMLElement): boolean;
  /** What to carry instead of a copy of the row. It may be larger: it grows out of the row. */
  card?(row: HTMLElement): HTMLElement;
  lifted?(id: string): void;
  /** Put down in this list. `before` is the row after it, null at the end. Return a promise if the change takes a moment. */
  drop(id: string, before: string | null, from: Sort): unknown;
  /** Let go over nothing. Return true if something was done with it, otherwise it goes back. */
  outside?(id: string, x: number, y: number): unknown;
  /** Whichever way it ended. */
  ended?(id: string): void;
}
export interface Sort {
  element: HTMLElement;
  wish: SortWish;
  /** After every change of the list, before the screen is drawn: rows glide to their new places. */
  changed(): void;
  /** Lifts a row for the keyboard, as Ctrl+Shift and an arrow do. */
  lift(row: HTMLElement): void;
  stop(): void;
}
export interface TargetWish {
  /** Does it want this one? */
  takes?(id: string): boolean;
  /** Opens (a folder, a tab) when the card waits over it this long. */
  wait?: number;
  open?(id: string): void;
  enter?(id: string): void;
  /** Every frame while over it, in its own coordinates: to show where in it the thing would go. */
  over?(x: number, y: number, box: DOMRect): void;
  leave?(): void;
  drop(id: string, x: number, y: number): unknown;
  /** Where the card should land, in the window. Otherwise it shrinks into the middle. */
  land?(): DOMRect | undefined;
  /** Said when the keyboard reaches it. */
  name?: string;
}

const sorts = new Map<HTMLElement, Sort>(), targets = new Map<HTMLElement, TargetWish>();
let held: Carry | undefined, last: Carry | undefined;
/** What is being carried now, or nothing. */
export const carried = () => held?.id;

/** Something besides a list that takes what is dropped on it: a folder's line, half of the page area, a Space. */
export function target(element: HTMLElement, wish: TargetWish) {
  targets.set(element, wish);
  element.dataset.drop = "";
  return () => {
    held?.forget(element);
    targets.delete(element);
    delete element.dataset.drop;
  };
}

let speaker: HTMLElement | undefined;
function say(words: string) {
  if (!speaker) {
    speaker = document.createElement("div");
    speaker.className = "m-say";
    speaker.setAttribute("aria-live", "assertive");
    document.body.append(speaker);
  }
  speaker.textContent = words;
}

interface Held {
  sort: Sort;
  rows: HTMLElement[];
  slots: Slots;
  k: number | null;
}
/** The program's reply can come just before the event with the new order. */
const SETTLE = 120;
const STEP = { ArrowUp: ["y", -1], ArrowDown: ["y", 1], ArrowLeft: ["x", -1], ArrowRight: ["x", 1] } as const;

class Carry {
  readonly id: string;
  private from: Sort;
  private name: string;
  private card: HTMLElement;
  private body: Body;
  private box: Box;
  /** The pointer's place on the card. */
  private grip: { x: number; y: number };
  private x: number;
  private y: number;
  private keys: boolean;
  private lists = new Map<Sort, Held>();
  private list: Held | null = null;
  private spot: HTMLElement | null = null;
  private since = 0;
  private opened = false;
  private landing = false;
  private done = false;
  private listening = new AbortController();
  private pointer: number | null;

  constructor(from: Sort, row: HTMLElement, x: number, y: number, pointer: number | null) {
    last?.finish();
    this.from = from;
    this.id = from.wish.id(row);
    this.name = from.wish.name?.(row) ?? row.textContent?.trim() ?? "";
    this.keys = pointer === null;
    this.pointer = pointer;
    const rect = row.getBoundingClientRect();
    this.box = { x: rect.left, y: rect.top, w: rect.width, h: rect.height };

    const card = from.wish.card?.(row) ?? (row.cloneNode(true) as HTMLElement);
    const shell = (this.card = document.createElement("div"));
    shell.className = "m-card";
    shell.ariaHidden = "true";
    shell.inert = true;
    for (const e of [card, ...card.querySelectorAll("[id]")]) e.removeAttribute("id");
    delete card.dataset.under;
    Object.assign(card.style, { translate: "", scale: "", rotate: "", opacity: "" });
    shell.append(card);
    document.body.append(shell);
    if (!from.wish.card) Object.assign(card.style, { width: `${rect.width}px`, height: `${rect.height}px`, margin: "0" });
    const w = shell.offsetWidth, h = shell.offsetHeight;
    this.grip = { x: Math.min(w - 8, ((x - rect.left) / rect.width) * w), y: Math.min(h - 8, ((y - rect.top) / rect.height) * h) };
    shell.style.transformOrigin = `${this.grip.x}px ${this.grip.y}px`;
    this.size = { w, h };
    this.x = x;
    this.y = y;
    // It starts exactly over the row, as large as the row, and grows from there.
    this.body = body(shell).jump({ x: x - this.grip.x, y: y - this.grip.y, scale: rect.width / w, turn: 0 });
    row.dataset.carried = "";
    document.documentElement.dataset.carrying = this.keys ? "keys" : "pointer";
    requestAnimationFrame(() => (shell.dataset.up = ""));

    const { signal } = this.listening;
    addEventListener("keydown", (e) => this.key(e), { signal, capture: true });
    addEventListener("blur", () => this.back(), { signal });
    if (this.keys) addEventListener("keyup", (e) => (e.key === "Control" || e.key === "Shift") && this.drop(), { signal, capture: true });
    else {
      from.element.setPointerCapture(pointer!);
      addEventListener("pointermove", (e) => e.pointerId === pointer && ([this.x, this.y] = [e.clientX, e.clientY]), { signal, capture: true });
      addEventListener("pointerup", (e) => {
        if (e.pointerId !== pointer) return;
        [this.x, this.y] = [e.clientX, e.clientY];
        this.look(0);
        this.drop();
      }, { signal, capture: true });
      addEventListener("pointercancel", (e) => e.pointerId === pointer && this.back(), { signal, capture: true });
      // A finger that carries must not scroll the list as well.
      addEventListener("touchmove", (e) => e.preventDefault(), { signal, capture: true, passive: false });
    }
    const home = this.hold(from);
    this.put(home, this.home);
    from.wish.lifted?.(this.id);
    run(this.look, "measure");
  }
  private size: { w: number; h: number };
  private home = 0;
  /** Where a leaving list keeps the keyboard. */
  private row = () => [...this.from.element.querySelectorAll<HTMLElement>(this.from.wish.items)].find((r) => this.from.wish.id(r) === this.id);

  private hold(sort: Sort): Held {
    let list = this.lists.get(sort);
    if (list) return list;
    const rows = [...sort.element.querySelectorAll<HTMLElement>(sort.wish.items)].filter((r) => !r.dataset.leaving);
    const own = sort === this.from ? rows.findIndex((r) => sort.wish.id(r) === this.id) : -1;
    const boxes = rows.map((r) => boxIn(r, sort.element));
    const box = own < 0 ? { ...this.box, ...(boxes[0] && { w: boxes[0].w, h: boxes[0].h }) } : boxes[own]!;
    if (own >= 0) {
      rows.splice(own, 1);
      boxes.splice(own, 1);
      this.home = own;
    }
    this.lists.set(sort, (list = { sort, rows, slots: slots(boxes, box, own < 0 ? null : own, sort.wish.axis), k: null }));
    return list;
  }
  /** Opens the gap before row k of a list, and closes the one it was over. */
  private put(list: Held | null, k: number | null) {
    if (this.list && this.list !== list) this.make(this.list, null);
    if (list && (list !== this.list || list.k !== k)) this.make(list, k);
    this.list = list;
  }
  private make(list: Held, k: number | null) {
    list.k = k;
    // With nothing to put down here the others close up, except at home, which keeps its place open.
    const at = k ?? (list.sort === this.from ? this.home : list.rows.length);
    list.rows.forEach((row, i) => {
      const aside = list.slots.aside(i, at);
      if (aside.x || aside.y || body(row).now.x || body(row).now.y) body(row).to(aside, PANEL);
    });
  }

  /** Once a frame: what is under the card, who steps aside, what scrolls, how the card leans. */
  private look = (seconds: number): boolean => {
    if (this.landing) return this.land();
    if (!this.keys) this.scroll(seconds);
    const spot = this.keys ? this.spot : this.spotAt();
    if (spot !== this.spot) this.reach(spot);
    if (spot) {
      const box = spot.getBoundingClientRect(), wish = targets.get(spot)!;
      if (this.keys) [this.x, this.y] = [box.left + Math.min(box.width / 2, 120), box.top + box.height / 2];
      wish.over?.(this.x - box.left, this.y - box.top, box);
      if (wish.open && !this.opened && performance.now() - this.since > (wish.wait ?? 550)) {
        this.opened = true;
        wish.open(this.id);
      }
      if (this.list) this.put(null, null);
    } else if (!this.keys) {
      const list = this.listAt();
      if (list) {
        const own = list.sort.element.getBoundingClientRect(), { element } = list.sort;
        const x = this.x - this.grip.x + this.size.w / 2 - own.left + element.scrollLeft, y = this.y - this.grip.y + this.size.h / 2 - own.top + element.scrollTop;
        // A large card is aimed with the hand, a copy of the row with its middle.
        const hand = !!this.from.wish.card;
        this.put(list, nearest(list.slots.at, hand ? this.x - own.left + element.scrollLeft : x, hand ? this.y - own.top + element.scrollTop : y, list.sort.wish.axis, list.k));
      } else this.put(null, null);
    }
    if (this.keys && !spot && this.list) {
      const at = this.slot();
      [this.x, this.y] = [at.x + this.grip.x, at.y + this.grip.y];
    }
    // The lean comes from how fast it really moves, so it swings back by itself when the hand stops.
    const lean = life.peek() === "full" && !this.keys ? Math.max(-5, Math.min(5, this.body.speed.x / 260)) : 0;
    this.body.to({ x: this.x - this.grip.x, y: this.y - this.grip.y, scale: this.size.w === this.box.w ? 1.02 : 1, turn: lean }, CARD);
    return true;
  };
  private spotAt(): HTMLElement | null {
    const under = document.elementFromPoint(this.x, this.y);
    for (let at = under?.closest<HTMLElement>("[data-drop]") ?? null; at; at = at.parentElement?.closest<HTMLElement>("[data-drop]") ?? null) {
      const wish = targets.get(at);
      if (!wish || at.dataset.carried !== undefined || wish.takes?.(this.id) === false) continue;
      // A folder's line is also a row that others can go above or below: only its middle half takes things in.
      if (at.closest("[data-sort]") && !at.matches("[data-drop=all]")) {
        const { top, height, left, width } = at.getBoundingClientRect(), along = this.from.wish.axis === "x" ? (this.x - left) / width : (this.y - top) / height;
        if (along < 0.25 || along > 0.75) return null;
      }
      return at;
    }
    return null;
  }
  private reach(spot: HTMLElement | null) {
    if (this.spot) {
      delete this.spot.dataset.over;
      targets.get(this.spot)?.leave?.();
    }
    this.spot = spot;
    this.since = performance.now();
    this.opened = false;
    if (spot) {
      spot.dataset.over = "";
      targets.get(spot)?.enter?.(this.id);
    }
  }
  forget(spot: HTMLElement) {
    if (this.spot === spot && !this.landing) this.reach(null);
  }
  private listAt(): Held | null {
    for (const sort of sorts.values()) {
      if (sort !== this.from && (!sort.wish.group || sort.wish.group !== this.from.wish.group)) continue;
      const { left, top, right, bottom } = (sort.wish.scroll?.() ?? sort.element).getBoundingClientRect(), loose = sort === this.from ? 28 : 6;
      if (this.x > left - loose && this.x < right + loose && this.y > top - loose && this.y < bottom + loose) return this.hold(sort);
    }
    return null;
  }
  private scroll(seconds: number) {
    const list = this.listAt();
    if (!list) return;
    const box = list.sort.wish.scroll?.() ?? list.sort.element, { left, top, right, bottom } = box.getBoundingClientRect();
    if (list.sort.wish.axis !== "x" && box.scrollHeight > box.clientHeight) box.scrollTop += edge(this.y, top, bottom) * seconds;
    if (list.sort.wish.axis !== "y" && box.scrollWidth > box.clientWidth) box.scrollLeft += edge(this.x, left, right) * seconds;
  }
  /** The gap the card belongs to, in the window. */
  private slot(): Box {
    const list = this.list ?? this.hold(this.from), { element } = list.sort, own = element.getBoundingClientRect();
    const at = list.slots.at[list.k ?? this.home]!;
    return { ...at, x: own.left + at.x - element.scrollLeft, y: own.top + at.y - element.scrollTop };
  }

  private key(e: KeyboardEvent) {
    const step = STEP[e.key as keyof typeof STEP];
    if (e.key === "Escape") this.back();
    else if (!this.keys || (!step && e.key !== "Enter" && e.key !== " ")) return;
    else if (!step) this.drop();
    else this.step(step[0], step[1]);
    e.preventDefault();
    e.stopImmediatePropagation();
  }
  step(axis: "x" | "y", way: 1 | -1) {
    const { from } = this, own = from.wish.axis;
    if (own === "both" || own === axis) {
      const list = this.hold(from), most = list.slots.at.length - 1;
      let by: number = way;
      // In a grid up and down go to the next line.
      if (own === "both" && axis === "y") by = way * Math.max(1, list.slots.at.findIndex((b) => b.y > list.slots.at[0]!.y));
      const k = Math.max(0, Math.min(most, (list.k ?? this.home) + by));
      this.reach(null);
      this.put(list, k);
      list.rows[Math.min(k, list.rows.length - 1)]?.scrollIntoView({ block: "nearest", inline: "nearest" });
      say(`${this.name}, ${k + 1} of ${most + 1}`);
    } else {
      // Across the list: the places that take it, nearest first.
      const open = [...targets].filter(([e, w]) => e.checkVisibility() && e.dataset.carried === undefined && w.takes?.(this.id) !== false).map(([e]) => e);
      const at = this.spot ? open.indexOf(this.spot) + way : way > 0 ? 0 : -1, next = open[at] ?? null;
      this.reach(next);
      if (next) say(targets.get(next)!.name ?? next.textContent?.trim() ?? "");
      else this.put(this.hold(from), this.home);
    }
  }

  /** Where the hand got to before the card was there. */
  follow(x: number, y: number) {
    [this.x, this.y] = [x, y];
  }

  /** The list was drawn again while carrying: a folder opened, a tab closed. */
  changed(sort: Sort) {
    const list = this.lists.get(sort);
    if (!list) return;
    const { k } = list, before = k === null ? undefined : list.rows[k];
    this.lists.delete(sort);
    const row = this.row();
    if (row) row.dataset.carried = "";
    // This is the answer the card was waiting for: the rows are on their way to their own places already.
    if (this.landing) return void (this.answered = this.freed = true);
    const now = this.hold(sort);
    if (this.list === list) this.list = null;
    const at = before ? now.rows.indexOf(before) : -1;
    if (k !== null) this.put(now, at >= 0 ? at : Math.min(k, now.rows.length));
  }
  private drop() {
    if (this.landing) return;
    const { spot, list } = this;
    let result: unknown;
    if (spot) {
      const wish = targets.get(spot)!, box = spot.getBoundingClientRect();
      this.into = () => wish.land?.() ?? spot.getBoundingClientRect();
      this.small = !wish.land;
      result = wish.drop(this.id, this.x - box.left, this.y - box.top);
      say("");
    } else if (list && list.k !== null) {
      const before = list.rows[list.k], moved = list.sort !== this.from || list.k !== this.home;
      if (moved) result = list.sort.wish.drop(this.id, before ? list.sort.wish.id(before) : null, this.from);
      say(moved ? `${this.name}, moved` : "");
    } else if (!this.keys) {
      result = this.from.wish.outside?.(this.id, this.x, this.y);
      if (result) this.into = () => new DOMRect(this.x, this.y, 0, 0), (this.small = true);
    }
    this.end();
    if (result === undefined) return void setTimeout(() => (this.answered = true), SETTLE);
    // The list normally changes first (see `changed`). If it doesn't, everything goes back to what the list says.
    Promise.race([Promise.resolve(result), new Promise((late) => setTimeout(late, 1500))]).catch(() => {}).then(() => setTimeout(() => (this.answered = true), SETTLE));
  }
  private into: (() => DOMRect) | undefined;
  private small = false;
  private answered = false;

  /** Escape, or the pointer was taken away. */
  back() {
    if (this.landing) return;
    say(`${this.name}, put back`);
    this.put(null, null);
    this.end();
    this.answered = true;
  }
  private end() {
    this.listening.abort();
    this.landing = true;
    this.reach(null);
    held = undefined;
    last = this;
    document.documentElement.dataset.carrying = "landing";
    if (this.pointer !== null) {
      if (this.from.element.hasPointerCapture(this.pointer)) this.from.element.releasePointerCapture(this.pointer);
      // The release would otherwise count as a click on the row it began on.
      const swallow = (e: Event) => (e.stopPropagation(), e.preventDefault());
      addEventListener("click", swallow, { capture: true, once: true });
      setTimeout(() => removeEventListener("click", swallow, true));
    }
    run(this.look, "measure");
  }
  /** Every frame until it lies still: to where the row really is by now. */
  private land(): boolean {
    if (this.into) {
      const { left, top, width, height } = this.into(), scale = this.small ? 0.3 : width / this.size.w;
      const x = left + width / 2 - this.grip.x, y = top + height / 2 - this.grip.y;
      this.body.to(this.small ? { x, y, scale, turn: 0, opacity: 0 } : { x: left - this.grip.x * (1 - scale), y: top - this.grip.y * (1 - scale), scale, turn: 0, opacity: 0 }, PANEL);
    } else {
      let to: Box | undefined;
      if (this.answered) {
        for (const sort of [this.list?.sort ?? this.from, this.from]) {
          const row = [...sort.element.querySelectorAll<HTMLElement>(sort.wish.items)].find((r) => sort.wish.id(r) === this.id);
          if (!row) continue;
          const at = boxIn(row, sort.element), own = sort.element.getBoundingClientRect();
          row.dataset.carried = "";
          to = { ...at, x: own.left + at.x - sort.element.scrollLeft, y: own.top + at.y - sort.element.scrollTop };
          break;
        }
        this.free();
      }
      to ??= this.slot();
      const scale = to.w / this.size.w;
      const x = to.x - this.grip.x * (1 - scale), y = to.y - this.grip.y * (1 - scale), { now } = this.body;
      this.body.to({ x, y, scale, turn: 0 }, PANEL);
      // It keeps its ground and shadow until it is almost down, or its words would fly through other words.
      if (Math.hypot(now.x - x, now.y - y) < 5) delete this.card.dataset.up;
    }
    if (this.answered && (!this.body.moving || (this.into && this.body.now.opacity < 0.05))) return this.finish(), false;
    return true;
  }
  private freed = false;
  /** The gap closes, or has become the row's real place. */
  private free() {
    if (this.freed) return;
    this.freed = true;
    for (const list of this.lists.values()) for (const row of list.rows) if (row.isConnected && (body(row).now.x || body(row).now.y || body(row).moving)) body(row).to({ x: 0, y: 0 }, PANEL);
  }
  finish() {
    if (this.done) return;
    this.done = true;
    halt(this.look);
    this.free();
    this.card.remove();
    delete document.documentElement.dataset.carrying;
    for (const row of document.querySelectorAll<HTMLElement>("[data-carried]")) {
      // The card covers it exactly, so it has to be exactly there.
      if (hasBody(row)) body(row).jump({ x: 0, y: 0 });
      delete row.dataset.carried;
    }
    if (last === this) last = undefined;
    if (this.keys) this.row()?.focus({ preventScroll: true });
    this.from.wish.ended?.(this.id);
  }
}

/** Makes the rows of a list movable, by mouse, pen, finger and keyboard (Ctrl+Shift and an arrow; letting go puts down). */
export function sort(element: HTMLElement, wish: SortWish): Sort {
  const glide = moves(element, wish), leave = new AbortController(), { signal } = leave;
  const rowAt = (at: EventTarget | null) => {
    const row = at instanceof Element ? at.closest<HTMLElement>(wish.items) : null;
    return row && element.contains(row) && wish.can?.(row) !== false ? row : null;
  };
  element.dataset.sort = "";
  // The browser's own dragging of links and pictures would take the pointer away.
  element.addEventListener("dragstart", (e) => e.preventDefault(), { signal });
  element.addEventListener("pointerdown", (e) => {
    const row = rowAt(e.target);
    if (!row || e.button !== 0 || held || (e.target as Element).closest("input, textarea, [contenteditable], [data-still]")) return;
    const { clientX: x, clientY: y, pointerId } = e, touch = e.pointerType === "touch", far = e.pointerType === "pen" ? 7 : 4;
    const press = new AbortController(), wait = { signal: press.signal, capture: true };
    let now = { x, y };
    const up = () => {
      press.abort();
      clearTimeout(hold);
      if (!held && row.isConnected) held = new Carry(self, row, x, y, pointerId), held.follow(now.x, now.y);
    };
    // A finger that moves at once wants to scroll; one that rests wants to carry.
    const hold = touch ? window.setTimeout(up, 320) : 0;
    const stop = () => (press.abort(), clearTimeout(hold));
    addEventListener("pointermove", (m) => {
      if (m.pointerId !== pointerId) return;
      now = { x: m.clientX, y: m.clientY };
      if (Math.hypot(m.clientX - x, m.clientY - y) >= (touch ? 9 : far)) touch ? stop() : up();
    }, wait);
    addEventListener("pointerup", stop, wait);
    addEventListener("pointercancel", stop, wait);
    addEventListener("blur", stop, { signal: press.signal });
  }, { signal });
  element.addEventListener("keydown", (e) => {
    const step = STEP[e.key as keyof typeof STEP];
    if (!step || !e.ctrlKey || !e.shiftKey || e.altKey || held) return;
    const row = rowAt(e.target);
    if (!row) return;
    self.lift(row);
    (held as Carry | undefined)?.step(step[0], step[1]);
    e.preventDefault();
    e.stopPropagation();
  }, { signal });

  const self: Sort = {
    element, wish,
    changed() {
      glide.changed();
      held?.changed(self);
      last?.changed(self);
    },
    lift(row) {
      const { left, top } = row.getBoundingClientRect();
      held = new Carry(self, row, left + 12, top + 12, null);
    },
    stop() {
      if (held) held.back();
      leave.abort();
      glide.stop();
      sorts.delete(element);
      delete element.dataset.sort;
    },
  };
  sorts.set(element, self);
  return self;
}

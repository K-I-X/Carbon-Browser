// Words for times: how long a tab has slept, and when a snoozed one can come back.
const MINUTE = 60_000, HOUR = 60 * MINUTE;

/** How long ago, short enough for a tab: `12 min`, `3 h`, `2 d`. Nothing under a minute. */
export function since(then: number, now: number): string {
  const ms = now - then;
  return ms < MINUTE ? "" : ms < HOUR ? `${Math.floor(ms / MINUTE)} min` : ms < 24 * HOUR ? `${Math.floor(ms / HOUR)} h` : `${Math.floor(ms / (24 * HOUR))} d`;
}

export interface Later {
  label: string;
  /** The hour or the day, for the right end of the line. */
  note: string;
  until: number;
}
const clock = (at: Date, locale?: string) => at.toLocaleTimeString(locale, { hour: "numeric", minute: "2-digit" });
const day = (at: Date, locale?: string) => at.toLocaleDateString(locale, { weekday: "short", day: "numeric", month: "short" });

/** The times offered for a snooze, soonest first and each at least half an hour away. */
export function later(now: Date, locale?: string): Later[] {
  /** The hour, this many days from now: made of calendar parts, so a day with a clock change is right too. */
  const at = (days: number, hour: number) => new Date(now.getFullYear(), now.getMonth(), now.getDate() + days, hour);
  const inHours = new Date(now.getTime() + 3 * HOUR);
  const week = now.getDay(), toSaturday = (6 - week + 7) % 7 || 7, toMonday = (1 - week + 7) % 7 || 7;
  const all: [string, Date, boolean][] = [
    ["In three hours", inHours, inHours.getDate() === now.getDate()], ["This evening", at(0, 18), true], ["Tomorrow morning", at(1, 9), true],
    ["At the weekend", at(toSaturday, 9), toSaturday > 1 && week !== 0], ["Next Monday", at(toMonday, 9), toMonday > 1],
  ];
  return all.filter(([, when, fits]) => fits && when.getTime() - now.getTime() >= HOUR / 2).sort(([, a], [, b]) => a.getTime() - b.getTime())
    .map(([label, when]) => ({ label, note: when.getDate() === now.getDate() || label === "Tomorrow morning" ? clock(when, locale) : day(when, locale), until: when.getTime() }));
}

/** How many wait to be read, as sites write it in their titles: "(3) Videos", "Inbox (4)". Asked only for pinned tabs, which hide
 * their title, and where a number in brackets is hardly anything else. */
export const unread = (title: string) => Number(/\((\d{1,3})\+?\)/.exec(title)?.[1] ?? 0);

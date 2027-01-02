// "in 20 min", "tomorrow 9", "fri 14:30": when a snoozed tab comes back.
const MINUTE = 60_000, HOUR = 60 * MINUTE;
const DAYS = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];

const at = (now: number, days: number, hour: number, minute = 0) => {
  const day = new Date(now);
  return new Date(day.getFullYear(), day.getMonth(), day.getDate() + days, hour, minute).getTime();
};
/** Nothing when the words are no time, or one that has passed. */
export function readTime(words: string, now: number): number | undefined {
  const text = words.toLowerCase().trim().replace(/\s+/g, " ").replace(/^(until|till|on) /, "");
  const span = /^(?:in )?(\d+(?:\.\d+)?) ?(m|min|mins|minutes?|h|hrs?|hours?|d|days?|w|weeks?)$/.exec(text);
  if (span) {
    const each = { m: MINUTE, h: HOUR, d: 24 * HOUR, w: 7 * 24 * HOUR }[span[2]![0]!]!, long = Number(span[1]) * each;
    // A day later is the same time of day, also when the clocks change tonight.
    return long <= 0 || long > 366 * 24 * HOUR ? undefined : each < 24 * HOUR || long % (24 * HOUR) ? now + long : new Date(now).setDate(new Date(now).getDate() + long / (24 * HOUR));
  }
  const [, day = "", clock = ""] = /^([a-z]*) ?(?:at )?(\d{1,2}(?:[:.]\d\d)? ?(?:am|pm)?)?$/.exec(text) ?? [];
  if (!day && !clock) return;
  const [, h, m = "0", half] = /^(\d{1,2})(?:[:.](\d\d))? ?(am|pm)?$/.exec(clock) ?? [, "9", "0"];
  let hour = Number(h);
  if (half && (hour < 1 || hour > 12)) return;
  if (half) hour = (hour % 12) + (half === "pm" ? 12 : 0);
  if (hour > 23 || Number(m) > 59) return;
  if (!day || "today".startsWith(day)) {
    const today = at(now, 0, hour, Number(m));
    // 9 typed at ten means tomorrow.
    return today > now ? today : day ? undefined : at(now, 1, hour, Number(m));
  }
  if (day.length > 1 && "tonight".startsWith(day) && day.length > 3) return [at(now, 0, clock ? hour + (hour < 12 && !half ? 12 : 0) : 20, Number(m))].find((t) => t > now);
  if (day.length > 2 && "tomorrow".startsWith(day)) return at(now, 1, hour, Number(m));
  const which = day.length > 1 ? DAYS.findIndex((d) => d.startsWith(day)) : -1;
  if (which < 0) return;
  return at(now, (which - new Date(now).getDay() + 7) % 7 || 7, hour, Number(m));
}
/** What is offered before anything is typed. */
export function times(now: number): { title: string; until: number }[] {
  const day = new Date(now), monday = (8 - day.getDay()) % 7 || 7;
  return [
    { title: "In an hour", until: now + HOUR },
    ...(day.getHours() < 18 ? [{ title: "This evening", until: at(now, 0, 20) }] : []),
    { title: "Tomorrow morning", until: at(now, 1, 9) },
    ...(day.getDay() > 0 && day.getDay() < 5 ? [{ title: "Saturday morning", until: at(now, 6 - day.getDay(), 10) }] : []),
    ...(monday > 1 ? [{ title: "Monday morning", until: at(now, monday, 9) }] : []),
  ];
}

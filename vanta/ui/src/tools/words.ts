// How sizes, times and days are written in the library.
const UNITS = ["bytes", "KB", "MB", "GB", "TB"];
/** As Windows writes them: 1 KB is 1024 bytes. */
export function size(bytes: number): string {
  let unit = 0;
  while (bytes >= 1023.5 && unit < UNITS.length - 1) (bytes /= 1024), unit++;
  return `${bytes.toLocaleString("en", { maximumFractionDigits: unit < 2 || bytes >= 100 ? 0 : 1 })} ${UNITS[unit]}`;
}
/** How much longer. Nothing when nobody can know. */
export function left(bytes: number, speed: number): string {
  const seconds = Math.ceil(bytes / speed);
  if (!(speed > 0) || !Number.isFinite(seconds)) return "";
  return seconds < 60 ? `${seconds} s left` : seconds < 3600 ? `${Math.ceil(seconds / 60)} min left` : seconds < 172_800 ? `${Math.ceil(seconds / 3600)} h left` : `${Math.ceil(seconds / 86_400)} days left`;
}
const clock = new Intl.DateTimeFormat(undefined, { hour: "numeric", minute: "2-digit" });
const day = new Intl.DateTimeFormat("en-GB", { weekday: "long", day: "numeric", month: "long" }), year = new Intl.DateTimeFormat("en-GB", { weekday: "long", day: "numeric", month: "long", year: "numeric" });
export const timeOf = (at: number) => clock.format(at);
const start = (at: number, back = 0) => {
  const d = new Date(at);
  return new Date(d.getFullYear(), d.getMonth(), d.getDate() - back).getTime();
};
export const startOfDay = start;
export function dayOf(at: number, now = Date.now()): string {
  if (at >= start(now)) return "Today";
  if (at >= start(now, 1)) return "Yesterday";
  return (new Date(at).getFullYear() === new Date(now).getFullYear() ? day : year).format(at);
}
/** The site, for reading. Foreign letters stay coded, so none can pass for another. */
export function siteOf(url: string): string {
  try {
    const at = new URL(url);
    return at.host.replace(/^www\./, "") || at.protocol.replace(":", "");
  } catch {
    return "";
  }
}
/** Signs that turn the letters after them round: with one, `evil\u202efdp.exe` would read as a PDF. */
export const honest = (name: string) => name.replace(/[\u200e\u200f\u202a-\u202e\u2066-\u2069]/g, "");
/** `3 bookmarks`, `1,204 bookmarks`. */
export const count = (n: number, one: string, many = `${one}s`) => `${n.toLocaleString("en")} ${n === 1 ? one : many}`;

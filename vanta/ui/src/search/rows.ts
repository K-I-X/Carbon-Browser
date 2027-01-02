// The wall of pictures: every row the same height and, by cutting a little off the sides, exactly as wide as the wall. A row that
// is full never changes again, whatever arrives after it.
export interface Shape {
  width: number;
  height: number;
}
/** The widest and the narrowest a picture is shown, in parts of the row's height. Beyond that it is cut. */
const WIDEST = 2.6, NARROWEST = 0.62;
export const wideness = ({ width, height }: Shape) => Math.max(NARROWEST, Math.min(WIDEST, width > 0 && height > 0 ? width / height : 1.4));

/** For each row, the widths of its pictures. `open`: more may come, so a last row that isn't full yet is left out. */
export function rows(shapes: readonly Shape[], width: number, height: number, gap: number, open = false): number[][] {
  const out: number[][] = [];
  let row: number[] = [], sum = 0;
  for (const shape of shapes) {
    const wide = wideness(shape) * height;
    row.push(wide);
    sum += wide;
    const room = width - gap * (row.length - 1);
    if (sum < room) continue;
    // Too much: each gives in the same part, to the pixel, and the last takes what rounding leaves.
    const fit = row.map((w) => Math.floor((w * room) / sum));
    fit[fit.length - 1]! += Math.max(0, Math.floor(room) - fit.reduce((a, b) => a + b, 0));
    out.push(fit);
    [row, sum] = [[], 0];
  }
  // Never an empty wall, though: a first row stands from the start.
  if (row.length && (!open || !out.length)) out.push(row.map(Math.floor));
  return out;
}

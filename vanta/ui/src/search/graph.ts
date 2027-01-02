/** A line through points of time and value, filling the height, with a pixel of air above and below. */
export function graph(past: readonly [number, number][], width: number, height: number): { path: string; low: number; high: number } | null {
  if (past.length < 2) return null;
  const values = past.map(([, v]) => v), low = Math.min(...values), high = Math.max(...values), first = past[0]![0], span = past.at(-1)![0] - first;
  if (!(span > 0)) return null;
  const y = (v: number) => (high === low ? height / 2 : 1.5 + (1 - (v - low) / (high - low)) * (height - 3));
  return { low, high, path: past.map(([at, v], i) => `${i ? "L" : "M"}${(((at - first) / span) * width).toFixed(1)} ${y(v).toFixed(1)}`).join("") };
}

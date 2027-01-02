/** Where everything stands on the new tab page, from its size. */
export function places(width: number, height: number, productive: boolean) {
  // Low pages pull together; very large ones take their time.
  const k = Math.max(0.62, Math.min(1.35, height / 852)), at = (n: number) => Math.round(n * k), small = Math.min(1, k);
  const radius = width > 2900 ? 3000 : width > 2000 ? 1900 : 1180, wide = Math.max(0, Math.min(640, width - 32));
  const [top, band, pointer, wish] = productive ? [at(194), 44, Math.round(44 * small), at(286)] : [at(276), 54, Math.round(56 * small), at(430)];
  // The corners of the glass stay clear of the scale, which falls away to both sides.
  const inner = radius - band, falls = inner - Math.sqrt(inner ** 2 - (wide / 2) ** 2), field = Math.max(wish, Math.round(top + band + falls + 8));
  return { dial: { top, radius, band, pointer, depth: Math.max(200, height - top + 60) }, time: at(productive ? 30 : 74), figures: at(productive ? 48 : 68), field, board: field + 56 + 26, wide };
}

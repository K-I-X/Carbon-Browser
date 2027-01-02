// The new tab page as it is saved, in lines of text.

/** The fine tuning of a wallpaper: `metal.grain=0.5`, a line for each part that was changed. */
export function optionsOf(lines: unknown, wallpaper: string): Record<string, number> {
  return Object.fromEntries((Array.isArray(lines) ? lines : []).flatMap((line) => {
    const [, id, key, value] = /^([\w-]+)\.([\w-]+)=(-?[\d.]+)$/.exec(String(line)) ?? [];
    return id === wallpaper && Number.isFinite(Number(value)) ? [[key!, Number(value)]] : [];
  }));
}
/** The lines with one part changed, or taken out when `value` is what the wallpaper has by itself. */
export function withOption(lines: unknown, wallpaper: string, key: string, value: number | null): string[] {
  const rest = (Array.isArray(lines) ? lines.map(String) : []).filter((line) => !line.startsWith(`${wallpaper}.${key}=`));
  return value === null ? rest : [...rest, `${wallpaper}.${key}=${Number(value.toFixed(3))}`];
}

/** In columns and rows of the grid. */
export const SIZES = { small: [1, 1], wide: [2, 1], tall: [1, 2], large: [2, 2] } as const;
export type Size = keyof typeof SIZES;
export interface Placed {
  id: string;
  size: Size;
}
/** From the setting, leaving out what this VANTA doesn't know: it stays in the setting, for the one that does. */
export function placed(setting: unknown, all: readonly { id: string; sizes: readonly Size[] }[]): Placed[] {
  const seen = new Set<string>();
  return (Array.isArray(setting) ? setting : []).flatMap((line) => {
    const [id = "", size = ""] = String(line).split(" "), widget = all.find((w) => w.id === id);
    if (!widget || seen.has(id)) return [];
    seen.add(id);
    return [{ id, size: widget.sizes.find((s) => s === size) ?? widget.sizes[0]! }];
  });
}
export const written = (list: readonly Placed[]) => list.map(({ id, size }) => `${id} ${size}`);

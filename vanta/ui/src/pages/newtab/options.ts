// The fine tuning of wallpapers, as it is saved: `metal.grain=0.5`, a line for each part that was changed.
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

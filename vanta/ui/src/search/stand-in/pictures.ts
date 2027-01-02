// Made-up pictures, drawn here. Each is an address the page can show without a network.
const HUES = [212, 28, 190, 265, 12, 96, 340, 44, 168, 228];
export function picture(seed: number, width: number, height: number): string {
  const hue = HUES[seed % HUES.length]!, low = height * (0.52 + ((seed * 7) % 20) / 100), sun = width * (0.2 + ((seed * 13) % 60) / 100), r = Math.min(width, height) * (0.06 + (seed % 4) / 50);
  const hill = (k: number, y: number, a: number) => {
    const steps = 9, at = (i: number) => y + Math.sin(i * 1.3 + seed * k) * a + Math.sin(i * 0.5 + seed) * a;
    return `M0 ${height}V${at(0)}${Array.from({ length: steps }, (_, i) => `L${((i + 1) / steps) * width} ${at(i + 1)}`).join("")}V${height}z`;
  };
  const towers = seed % 3 === 0 ? [0.46, 0.6, 0.67].map((x, i) => `<path d="M${width * x} ${low}l${width * 0.012} ${-height * (0.5 - i * 0.1)}l${width * 0.012} ${height * (0.5 - i * 0.1)}z" fill="hsl(${hue} 20% 88%)"/><circle cx="${width * x + width * 0.012}" cy="${low - height * (0.24 - i * 0.05)}" r="${width * (0.03 - i * 0.008)}" fill="hsl(${hue + 20} 50% 40%)"/>`).join("") : "";
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}"><defs><linearGradient id="a" x2="0" y2="1"><stop stop-color="hsl(${hue} 46% ${28 + (seed % 5) * 9}%)"/><stop offset="1" stop-color="hsl(${hue + 24} 60% 78%)"/></linearGradient></defs><rect width="100%" height="100%" fill="url(#a)"/><circle cx="${sun}" cy="${low * 0.5}" r="${r}" fill="hsl(${hue + 40} 90% 92%)"/><path d="${hill(1, low, height * 0.05)}" fill="hsl(${hue} 30% 44%)"/>${towers}<path d="${hill(2, low + height * 0.14, height * 0.04)}" fill="hsl(${hue + 10} 34% 30%)"/><path d="${hill(3, low + height * 0.28, height * 0.03)}" fill="hsl(${hue + 14} 40% 17%)"/></svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

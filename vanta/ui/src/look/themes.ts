import type { Theme } from "./theme.ts";

/** VANTA's own themes, in the order they are offered. The first is the default, in the owner's exact colours. */
export const THEMES: readonly Theme[] = [
  { id: "obsidian", name: "Obsidian", about: "Deep black, liquid silver", window: "#09090b", raised: "#19191d", ink: "#f5f5f7", ink2: "#97979f", accent: "#dddee3", metal: { tint: [0.9, 0.92, 0.97], dark: 0.045, lamp: 0.34 } },
  { id: "glacier", name: "Glacier", about: "Frosted white, ice blue", window: "#e9eff4", raised: "#ffffff", ink: "#12202b", accent: "#2c7fb0", metal: { tint: [0.8, 0.92, 1], dark: 0.52, lamp: 0.5 } },
  { id: "eclipse", name: "Eclipse", about: "Midnight purple, black", window: "#0c0912", raised: "#1c1627", ink: "#f1edf8", accent: "#a58be0", metal: { tint: [0.62, 0.48, 0.95], dark: 0.09, lamp: 0.42 } },
  { id: "inferno", name: "Inferno", about: "Charcoal, deep crimson", window: "#120b0b", raised: "#241516", ink: "#f8eeec", accent: "#c8322f", metal: { tint: [1, 0.24, 0.22], dark: 0.1, lamp: 0.55 } },
  { id: "titanium", name: "Titanium", about: "Brushed metal, graphite", window: "#1b1c1e", raised: "#2b2d30", ink: "#f1f1f0", accent: "#c2c3c2", metal: { tint: [0.8, 0.8, 0.79], dark: 0.2, lamp: 0.55 } },
  { id: "aurora", name: "Aurora", about: "Northern lights, emerald", window: "#071211", raised: "#10211f", ink: "#e9f7f3", accent: "#3ccba0", metal: { tint: [0.22, 0.86, 0.68], dark: 0.09, lamp: 0.48 } },
  { id: "royal", name: "Royal", about: "Black, old gold", window: "#0b0a07", raised: "#1d1a12", ink: "#f7f2e6", accent: "#d9b45e", metal: { tint: [1, 0.8, 0.4], dark: 0.07, lamp: 0.6 } },
  { id: "spectre", name: "Spectre", about: "Clear smoked glass", window: "#14161a", raised: "#23272d", ink: "#e8ebef", accent: "#9aa6b4", metal: { tint: [0.66, 0.7, 0.76], dark: 0.13, lamp: 0.26 }, glass: 2.5 },
  { id: "nebula", name: "Nebula", about: "Cosmic violet, blue", window: "#0a0b18", raised: "#171a31", ink: "#ecedfb", accent: "#7c86f0", metal: { tint: [0.44, 0.46, 1], dark: 0.1, lamp: 0.52 } },
  { id: "monochrome", name: "Monochrome", about: "Grey and nothing else", window: "#000000", raised: "#1a1a1a", ink: "#ffffff", accent: "#ffffff", metal: { tint: [1, 1, 1], dark: 0.03, lamp: 0.66 } },
  { id: "sandstone", name: "Sandstone", about: "Warm cream, bronze", window: "#f0e8db", raised: "#fbf6ee", ink: "#2a2018", accent: "#96612f", metal: { tint: [1, 0.88, 0.72], dark: 0.46, lamp: 0.5 } },
  { id: "emerald", name: "Emerald", about: "Deep green, silver", window: "#08100c", raised: "#14211a", ink: "#eaf3ee", accent: "#bfcdc5", metal: { tint: [0.24, 0.64, 0.42], dark: 0.09, lamp: 0.44 } },
];

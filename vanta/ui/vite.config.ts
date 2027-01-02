import preact from "@preact/preset-vite";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [preact()],
  // WebView2 updates itself, so only a recent Chromium ever runs this.
  build: { target: "chrome140", assetsInlineLimit: 0, modulePreload: false, reportCompressedSize: false },
});

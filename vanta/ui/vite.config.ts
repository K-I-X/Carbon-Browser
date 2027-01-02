import preact from "@preact/preset-vite";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [preact(), { name: "first-frame", transformIndexHtml: { order: "post", handler: (html, { filename }) => (filename.endsWith("search.html") ? html.replace('type="module" crossorigin', 'type="module" blocking="render" crossorigin') : html) } }],
  // WebView2 updates itself, so only a recent Chromium ever runs this.
  build: { target: "chrome140", assetsInlineLimit: 0, modulePreload: false, reportCompressedSize: false, rollupOptions: { input: ["index.html", "search.html"] } },
});

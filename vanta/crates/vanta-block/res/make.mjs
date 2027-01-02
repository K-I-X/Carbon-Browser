// Makes the two files the program carries:
//   node res/make.mjs <checkout of github.com/gorhill/uBlock> <folder with the lists, named as in src/lists.rs>
// scripts.bin   uBlock Origin's scriptlets and stand-in files, in the form the crate `adblock` reads (GPL-3.0-or-later, see docs/BLOCKING.md)
// lists.bin     the first set of filter lists
// Both are raw deflate. The scriptlets lose their indentation and whole-line comments, nothing else.
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";
import crypto from "node:crypto";
import { pathToFileURL } from "node:url";

const [ublock, lists] = process.argv.slice(2).map((p) => path.resolve(p));
const here = import.meta.dirname;
const from = (file) => import(pathToFileURL(path.join(ublock, file)).href);
const { builtinScriptlets } = await from("src/js/resources/scriptlets.js");
const { default: standIns } = await from("src/js/redirect-resources.js");
const base64 = (data) => Buffer.from(data).toString("base64");
const names = (alias) => [alias ?? []].flat();

const small = (source) => {
  // A template string may hold lines that matter.
  if (source.includes("`\n") || /`[^`\n]*\n/.test(source)) return source;
  const text = source.split("\n").map((l) => l.trim()).filter((l) => l && !l.startsWith("//")).join("\n");
  new Function(`(${text})`);
  return text;
};
const out = [];
for (const s of builtinScriptlets) {
  out.push({
    name: s.name,
    aliases: s.aliases ?? [],
    kind: { mime: s.name.endsWith(".fn") ? "fn/javascript" : "application/javascript" },
    content: base64(small(s.fn.toString())),
    dependencies: s.dependencies ?? [],
    // May set cookies, click or rewrite answers: only for uBlock Origin's own lists.
    ...(s.requiresTrust ? { permission: 1 } : {}),
  });
}
const types = { js: "application/javascript", gif: "image/gif", png: "image/png", mp3: "audio/mp3", mp4: "video/mp4", xml: "text/xml", css: "text/css", html: "text/html", json: "application/json", txt: "text/plain" };
for (const [name, { alias, params }] of standIns) {
  // Pages of the extension that need the extension.
  if (params) continue;
  const data = fs.readFileSync(path.join(ublock, "src/web_accessible_resources", name));
  out.push({ name, aliases: names(alias), kind: { mime: types[name.split(".").pop()] ?? "text/plain" }, content: base64(data) });
}
const pack = (file, text) => {
  const data = zlib.deflateRawSync(text, { level: 9 });
  fs.writeFileSync(path.join(here, file), data);
  console.log(file, "holds", Buffer.byteLength(text), "bytes in", data.length);
  return `${file} ${crypto.createHash("sha256").update(data).digest("hex")}\n`;
};
const made = pack("scripts.bin", JSON.stringify(out));
console.log(builtinScriptlets.length, "scriptlets,", out.length - builtinScriptlets.length, "stand-ins");

const first = ["easylist", "easyprivacy", "ublock-filters", "ublock-badware", "ublock-privacy", "ublock-unbreak", "ublock-quick-fixes"];
const texts = first.map((id) => [id, fs.readFileSync(path.join(lists, `${id}.txt`), "utf8")]);
const when = texts[0][1].match(/^! Last modified: (.+)$/m)[1];
fs.writeFileSync(path.join(here, "first.txt"), `The lists of ${when}\n` + made + pack("lists.bin", JSON.stringify(Object.fromEntries(texts))));

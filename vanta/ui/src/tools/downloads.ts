// What was downloaded and what still is. The program does it; this is the interface's copy, with a word when one ends.
import { computed, signal } from "@preact/signals";
import type { Download } from "../api/gen/Download";
import type { DownloadsCmd } from "../api/gen/DownloadsCmd";
import { call, on } from "../bridge";
import { ask, tell, toast } from "../controls";
import { boot } from "../state/store";
import { honest } from "./words";

declare module "../bridge" {
  interface Areas {
    downloads: DownloadsCmd;
  }
}

const list = signal<readonly Download[] | null>(null);
/** The program has told what there is, so it knows how. */
export const canDownload = computed(() => list.value !== null);
/** The newest first. */
export const downloads = computed(() => list.value ?? []);
export const going = computed(() => downloads.value.filter((d) => d.state === "going"));
/** How far all of them are together. Null while one of them doesn't say how large it is. */
export const progress = computed(() => {
  const all = going.value;
  if (!all.length || all.some((d) => !d.total)) return null;
  return all.reduce((n, d) => n + d.received, 0) / all.reduce((n, d) => n + d.total!, 0);
});
/** One ended, and the person hasn't looked yet. */
export const fresh = signal(false);

let asked = false;
boot.subscribe((now) => {
  if (!now || asked) return;
  asked = true;
  call<Download[], "downloads">("downloads", { cmd: "list" }).then((all) => void (list.value = all.map((d) => ({ ...d, name: honest(d.name) }))), () => {});
});
on<Download>("downloads.changed", (now) => {
  const all = list.value;
  // What comes before the list is in it.
  if (!all) return;
  now.name = honest(now.name);
  const old = all.find((d) => d.id === now.id);
  list.value = old ? all.map((d) => (d === old ? now : d)) : [now, ...all];
  if (old?.state !== "going" || now.state === "going") return;
  if (now.state === "done") {
    fresh.value = true;
    toast({ text: "Downloaded", note: now.name, icon: "download", name: now.id, action: { label: "Open", run: () => send({ cmd: "open", id: now.id }) } });
  } else if (now.state === "failed") toast({ text: `${now.name} didn't arrive.`, note: now.problem ?? undefined, bad: true, icon: "warning", name: now.id, ...(now.canResume && { action: { label: "Try again", run: () => send({ cmd: "resume", id: now.id }) } }) });
});
on<string[]>("downloads.removed", (ids) => void (list.value = (list.value ?? []).filter((d) => !ids.includes(d.id))));

export const send = (cmd: DownloadsCmd) => tell(call("downloads", cmd));
export async function cancel(d: Download) {
  if ((await ask({ title: "Stop this download?", text: `What has arrived of “${d.name}” is deleted.`, yes: "Stop and delete it", no: "Go on", danger: true })).yes) send({ cmd: "cancel", id: d.id });
}

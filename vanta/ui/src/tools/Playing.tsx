// What is playing: the film or music of a page with its controls, and every other tab that makes a sound.
import { signal } from "@preact/signals";
import { useEffect, useRef, useState } from "preact/hooks";
import type { Media } from "../api/gen/Media";
import type { MediaAct } from "../api/gen/MediaAct";
import type { Tab } from "../api/gen/Tab";
import { call, on } from "../bridge";
import { IconKey, SiteIcon, Slider, tell, toast } from "../controls";
import { activeTab, isOwnPage, tabs } from "../state/store";
import * as act from "../tabs/act";
import { can } from "./can";
import { openSmall } from "./Menu";

/** Of the tab that is followed. */
const media = signal<Media | null>(null);
let followed: string | null = null;
/** One that is gone is told as one without a name that doesn't play. */
const there = (m: Media | null) => (m && (m.title || m.playing || m.length !== null) ? m : null);
on<Media>("tools.media", (now) => void (now.tab === followed && (media.value = there(now))));
const follow = (tab: string) => ((followed = tab), call<Media | null, "tools">("tools", { cmd: "media", tab }).then((now) => void (tab === followed && (media.value = there(now)))));
const wish = (tab: string, what: MediaAct) => call("tools", { cmd: "mediaDo", tab, what });
const clock = (n: number) => {
  const s = Math.floor(n), two = (k: number) => String(k).padStart(2, "0");
  return s >= 3600 ? `${Math.floor(s / 3600)}:${two(Math.floor(s / 60) % 60)}:${two(s % 60)}` : `${Math.floor(s / 60)}:${two(s % 60)}`;
};

export const openPlaying = () => openSmall("What is playing", Playing, () => {
  media.value = followed = null;
  if (can("media")) void call("tools", { cmd: "media", tab: null }).catch(() => {});
});
function Playing() {
  // A tab that falls silent while this is open stays: it was paused here.
  const was = useRef(new Set<string>()), all = tabs.value.tabs;
  for (const t of all) if (t.audible) was.current.add(t.id);
  const sounding = all.filter((t) => was.current.has(t.id)), front = activeTab.value;
  const [main] = useState(() => (front && !isOwnPage(front.url) && (front.audible || !sounding.length) ? front : (sounding[0] ?? null))?.id ?? null);
  useEffect(() => {
    if (main && can("media")) void follow(main).catch(() => {});
  }, [main]);
  const m = media.value, of = all.find((t) => t.id === main), others = sounding.filter((t) => !m || t.id !== main);
  return (
    <>
      {m && of && <Player media={m} tab={of} />}
      {others.length > 0 && <ul class="g-sounds" aria-label="Tabs with sound">{others.map((t) => (
        <li key={t.id}><SiteIcon src={t.icon} /><button type="button" class="cut" dir="auto" onClick={() => act.activate(t.id)}>{act.nameOf(t)}</button><IconKey icon={t.muted ? "mute" : "sound"} size="small" label={t.muted ? "Sound on" : "Mute"} pressed={t.muted} onClick={() => act.mute([t.id], !t.muted)} /></li>
      ))}</ul>}
      {!m && !others.length && <p class="second">Nothing is playing in this window.</p>}
    </>
  );
}
function Player({ media: m, tab }: { media: Media; tab: Tab }) {
  const [held, hold] = useState<number | null>(null), at = held ?? m.at;
  return (
    <div class="g-player">
      <div><SiteIcon src={tab.icon} /><p class="cut" dir="auto"><b>{m.title || act.nameOf(tab)}</b>{m.by && <span class="dim"> · {m.by}</span>}</p></div>
      {m.length !== null && <Slider label="Where it is" width="100%" min={0} max={Math.max(1, Math.round(m.length))} step={1} value={Math.min(Math.round(at), Math.round(m.length))} say={(s) => clock(s)} onInput={hold} onDone={(to) => tell(wish(tab.id, { go: to }).finally(() => hold(null)))} />}
      <div>
        <IconKey icon={m.playing ? "pause" : "play"} label={m.playing ? "Pause" : "Play"} onClick={() => tell(wish(tab.id, m.playing ? "pause" : "play"))} />
        <IconKey icon={tab.muted ? "mute" : "sound"} label={tab.muted ? "Sound on" : "Mute"} pressed={tab.muted} onClick={() => act.mute([tab.id], !tab.muted)} />
        {m.canPictureInPicture && <IconKey icon="pip" label="Picture in picture" pressed={m.pictureInPicture} onClick={() => tell(wish(tab.id, { pictureInPicture: !m.pictureInPicture }))} />}
        <span>{m.length === null ? "Live" : `${clock(at)} of ${clock(m.length)}`}</span>
      </div>
    </div>
  );
}
/** The film of the page in front, in a small window above everything, and back. */
export async function pictureInPicture() {
  const tab = activeTab.value!.id, now = await call<Media | null, "tools">("tools", { cmd: "media", tab });
  await call("tools", { cmd: "media", tab: null });
  if (!now?.canPictureInPicture) return void toast({ text: "There is no film on this page that can leave it.", icon: "pip", name: "pip" });
  await call("tools", { cmd: "mediaDo", tab, what: { pictureInPicture: !now.pictureInPicture } });
}

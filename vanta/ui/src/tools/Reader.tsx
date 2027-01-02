// Reader: the words of a page without what stands around them, in VANTA's own type, over the page. Read aloud is the same
// words, spoken by a voice of this computer.
import { computed, signal } from "@preact/signals";
import { useEffect, useLayoutEffect, useRef } from "preact/hooks";
import type { Article } from "../api/gen/Article";
import type { BlockKind } from "../api/gen/BlockKind";
import { call } from "../bridge";
import { command } from "../command/commands";
import { IconKey, Key, Select, toast } from "../controls";
import { over, remeasure } from "../layout";
import { ms } from "../look/look";
import { keep } from "../state/keep";
import { activeSplit, activeTab, tabs } from "../state/store";
import { insets, overview, panel, wideness } from "../window/frame";
import { useRefs } from "../window/refs";
import { placeOf } from "../window/Stage";
import { leaveFind } from "./FindBar";

/** The pages that are being read, by tab. */
const open = signal<ReadonlyMap<string, Article>>(new Map());
const set = (tab: string, article?: Article) => {
  const next = new Map(open.value);
  if (article) next.set(tab, article);
  else next.delete(tab);
  open.value = next;
};
const same = (a: string, b: string) => a.split("#")[0] === b.split("#")[0];
export const isReading = () => !!activeTab.value && open.value.has(activeTab.value.id);

async function begin(): Promise<Article | undefined> {
  const tab = activeTab.value!, had = open.value.get(tab.id);
  if (had) return had;
  const article = await call<Article | null, "tools">("tools", { cmd: "article", tab: tab.id });
  if (!article) return void toast({ text: "There is no article on this page.", note: "Reader needs a page with some paragraphs of text.", icon: "reader", name: "reader" });
  leaveFind(tab.id);
  set(tab.id, article);
  return article;
}
export const leaveReader = (tab: string) => {
  if (spoken.value?.tab === tab) stop();
  set(tab);
};
export const toggleReader = () => (isReading() ? leaveReader(activeTab.value!.id) : begin());

// --- aloud ---

const voices = signal<SpeechSynthesisVoice[]>([]);
const speech = globalThis.speechSynthesis as SpeechSynthesis | undefined;
/** Only voices that speak on this computer: what is read goes nowhere. */
const look = () => void (voices.value = speech?.getVoices().filter((v) => v.localService) ?? []);
look();
speech?.addEventListener("voiceschanged", look);
export const canSpeak = computed(() => voices.value.length > 0);
/** What is being said: the tab, the block, and whether it has stopped for a moment. */
const spoken = signal<{ tab: string; at: number; paused: boolean } | null>(null);
const speed = keep("tools.voiceSpeed", 1), chosen = keep("tools.voices", {} as Record<string, string>, (v) => !!v && typeof v === "object" && !Array.isArray(v));
const SPEEDS = [0.75, 1, 1.25, 1.5, 1.75, 2];

/** The language of the article, or what its letters say when the page is silent. */
const languageOf = (a: Article) => (a.language ?? (/[\u0600-\u06ff]/.test(a.blocks.slice(0, 5).map((b) => b.text).join()) ? "ar" : "en")).split("-")[0]!.toLowerCase();
const fitting = (a: Article) => voices.value.filter((v) => v.lang.toLowerCase().startsWith(languageOf(a)));
const voiceOf = (a: Article) => fitting(a).find((v) => v.voiceURI === chosen.value[languageOf(a)]) ?? fitting(a).find((v) => v.default) ?? fitting(a)[0];
/** Counts what was begun: a voice that is stopped says "ended" too. */
let turn = 0;
function say(tab: string, at: number) {
  const article = open.value.get(tab), mine = ++turn;
  speech!.cancel();
  if (!article || at >= article.blocks.length) return void (spoken.value = null);
  const voice = voiceOf(article), words = new SpeechSynthesisUtterance(article.blocks[at]!.text);
  if (voice) (words.voice = voice), (words.lang = voice.lang);
  words.rate = speed.value;
  words.onend = () => mine === turn && say(tab, at + 1);
  words.onerror = (e) => {
    if (mine !== turn || e.error === "canceled" || e.error === "interrupted") return;
    spoken.value = null;
    toast({ text: "The voice didn't answer.", note: "Try another voice, or add one in Windows' settings under Speech.", bad: true, icon: "warning", name: "reader" });
  };
  spoken.value = { tab, at, paused: false };
  speech!.resume();
  speech!.speak(words);
}
function stop() {
  turn++;
  speech?.cancel();
  spoken.value = null;
}
const pause = (paused: boolean) => {
  if (!spoken.value || spoken.value.paused === paused) return;
  paused ? speech!.pause() : speech!.resume();
  spoken.value = { ...spoken.value, paused };
};
export const isSpeaking = () => !!spoken.value && spoken.value.tab === activeTab.value?.id;
export async function readAloud() {
  const tab = activeTab.value!.id;
  if (isSpeaking()) return stop();
  const article = await begin();
  if (!article) return;
  if (!voiceOf(article)) return void toast({ text: "Windows has no voice for this language.", note: "You can add one in Windows' settings under Speech.", icon: "sound", name: "reader" });
  say(tab, Math.max(0, firstSeen()));
}
addEventListener("pagehide", stop);
// Another page, another tab in front: nobody would know where the voice comes from, or how to stop it.
activeTab.subscribe((now) => {
  const s = spoken.peek();
  if (s && s.tab !== now?.id) pause(true);
});
tabs.subscribe(({ tabs: all }) => {
  for (const [id, article] of open.peek()) {
    const tab = all.find((t) => t.id === id);
    if (!tab || !same(tab.url, article.url)) leaveReader(id);
  }
});

// --- the page itself ---

const size = keep("tools.readerSize", 19);
const SIZES = [15, 17, 19, 22, 25, 29, 34];
const resize = (by: 1 | -1) => size.set(SIZES[Math.min(SIZES.length - 1, Math.max(0, SIZES.findIndex((s) => s >= size.value) + by))]!);
const TAG = { text: "p", heading: "h2", item: "p", quote: "blockquote", code: "pre" } as const satisfies Record<BlockKind, string>;
/** The first block that is in view. */
const firstSeen = () => [...document.querySelectorAll<HTMLElement>(".r-words [data-at]")].findIndex((e) => e.getBoundingClientRect().bottom > 60 + e.closest(".r-page")!.getBoundingClientRect().top);

export function Reader() {
  const tab = activeTab.value, article = tab && open.value.get(tab.id), box = useRef<HTMLDivElement>(null), ref = useRefs<HTMLDivElement>((e) => void (box.current = e), over);
  const now = spoken.value?.tab === tab?.id ? spoken.value : null;
  useLayoutEffect(() => {
    if (!article) return;
    box.current!.animate([{ opacity: 0 }, {}], { duration: ms(160) });
    box.current!.querySelector<HTMLElement>(".r-words")!.focus();
    remeasure();
    // The page below gets the keyboard back.
    return () => void call("window", { cmd: "focusPage" }).catch(() => {});
  }, [article]);
  useEffect(() => {
    if (now) box.current?.querySelector(`[data-at="${now.at}"]`)?.scrollIntoView({ block: "center", behavior: ms(1) > 0 ? "smooth" : "instant" });
  }, [now?.at]);
  void [insets.value, wideness.value, activeSplit.value, panel.value];
  if (!tab || !article || overview.value) return null;
  const [x, y, w, h] = placeOf(tab.id) as [number, number, number, number], list = fitting(article), close = () => leaveReader(tab.id);
  const minutes = Math.max(1, Math.round(article.blocks.reduce((n, b) => n + b.text.split(/\s+/).length, 0) / 220));
  const again = () => now && !now.paused && say(tab.id, now.at);
  return (
    <div class="r-page" ref={ref} role="region" aria-label={`Reader: ${article.title}`} style={{ left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px` }} onKeyDown={(e) => e.key === "Escape" && (e.stopPropagation(), close())}>
      <div class="r-bar" role="toolbar" aria-label="Reader">
        <Key look="quiet" icon="close" onClick={close}>Leave reader</Key>
        <span />
        <IconKey icon="zoomOut" label="Smaller text" disabled={size.value <= SIZES[0]!} onClick={() => resize(-1)} />
        <IconKey icon="zoomIn" label="Larger text" disabled={size.value >= SIZES.at(-1)!} onClick={() => resize(1)} />
        {canSpeak.value && (now ? (
          <>
            <IconKey icon="previous" label="The paragraph before" disabled={!now.at} onClick={() => say(tab.id, now.at - 1)} />
            <IconKey icon={now.paused ? "play" : "pause"} label={now.paused ? "Go on reading" : "Pause"} onClick={() => pause(!now.paused)} />
            <IconKey icon="next" label="The next paragraph" onClick={() => say(tab.id, now.at + 1)} />
            <IconKey icon="mute" label="Stop reading aloud" keys={command("page.readAloud")?.keys[0]} onClick={stop} />
            <Select label="Speed" width={78} options={SPEEDS.map((s) => ({ value: String(s), label: `${s}×` }))} value={String(speed.value)} onChange={(to) => (speed.set(Number(to)), again())} />
            {list.length > 1 && <Select label="Voice" width={150} options={list.map((v) => ({ value: v.voiceURI, label: v.name.replace(/^Microsoft | - .*$/g, "") }))} value={voiceOf(article)!.voiceURI} onChange={(to) => (chosen.set({ ...chosen.value, [languageOf(article)]: to }), again())} />}
          </>
        ) : <IconKey icon="sound" label="Read aloud" keys={command("page.readAloud")?.keys[0]} disabled={!list.length} onClick={() => say(tab.id, Math.max(0, firstSeen()))} />)}
      </div>
      <article class="r-words scroll" tabIndex={0} lang={article.language ?? undefined} dir={article.rightToLeft ? "rtl" : "auto"} style={{ "--r": `${size.value}px` }}>
        <div>
          <h1 dir="auto">{article.title}</h1>
          <p class="second">{article.by && <><bdi>{article.by}</bdi> · </>}<bdi>{minutes} min</bdi></p>
          {article.blocks.map(({ kind, text }, i) => {
            const Tag = TAG[kind] ?? "p";
            return <Tag key={i} dir="auto" data-at={i} data-kind={kind} data-now={now?.at === i || undefined}>{text}</Tag>;
          })}
        </div>
      </article>
    </div>
  );
}

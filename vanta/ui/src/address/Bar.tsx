// The address bar: what the connection is, where the page really is, and what can be done with it.
import { signal } from "@preact/signals";
import type { FunctionComponent } from "preact";
import { useEffect, useLayoutEffect, useMemo, useRef } from "preact/hooks";
import type { Tab } from "../api/gen/Tab";
import { call } from "../bridge";
import { LoadingScale } from "../dial/Scale";
import { Icon, openLayer, openPopover, tell, type IconName, type Layer } from "../controls";
import { Line, pick } from "./Field";
import { Finder, from } from "./find";
import { Suggestions } from "./List";
import { parts, readable } from "./show";
import "./address.css";

/** Something a page can do, at the end of the address bar. Draws an `IconKey` while it applies to the tab, otherwise nothing. */
export type PageAction = { id: string; draw: FunctionComponent<{ tab: Tab }>; /** Stands at the very end, whatever comes later. */ last?: boolean };
const actions = signal<PageAction[]>([]);
export const addPageAction = (action: PageAction) => void (actions.value = [...actions.value.filter((a) => a.id !== action.id), action].sort((a, b) => Number(!!a.last) - Number(!!b.last)));

const KIND: Record<"secure" | "notSecure" | "broken" | "local" | "own" | "coming" | "unknown", { icon: IconName; label: string; title: string; text: string }> = {
  secure: { icon: "lock", label: "Secure connection", title: "The connection is secure", text: "What you send to this site and what it sends back is encrypted, so nobody on the way can read it. That says nothing about who runs the site." },
  notSecure: { icon: "lockOpen", label: "Not secure", title: "The connection isn't secure", text: "Anyone between you and this site can read and change what is sent. Don't type passwords, card numbers or anything private here." },
  broken: { icon: "warning", label: "Certificate problem", title: "This site couldn't prove who it is", text: "Its certificate is wrong, so this may be somebody pretending to be the site. Don't type anything private here." },
  local: { icon: "page", label: "On this computer", title: "This page is on your computer", text: "It wasn't sent over the internet." },
  coming: { icon: "globe", label: "Not here yet", title: "This page hasn't arrived yet", text: "Whether the connection is secure shows when it does." },
  // `about:blank`, `blob:`, `data:`: a website can fill these with whatever it likes.
  unknown: { icon: "info", label: "Made by no known site", title: "It isn't known who made this page", text: "It came from no site VANTA can name, and another page may have written it. Don't type anything private here." },
  own: { icon: "dial", label: "A page of VANTA", title: "This is a page of VANTA", text: "It belongs to the browser and isn't a website." },
};
const uses = (tab: Tab) => `Using your ${[tab.camera && "camera", tab.microphone && "microphone"].filter(Boolean).join(" and ")} now`;
const nameOfKind = ({ url, security }: Tab) => (url.startsWith("vanta:") ? "own" : security === "unknown" && /^(view-source:)?https?:/.test(url) ? "coming" : security);
const kindOf = (tab: Tab) => KIND[nameOfKind(tab)];

const siteParts = signal<FunctionComponent<{ tab: Tab }>[]>([]);
/** Something more about the website, below what the lock says: what it may do. */
export const addSitePart = (part: FunctionComponent<{ tab: Tab }>) => void (siteParts.value = [...siteParts.value, part]);
function Site({ tab }: { tab: Tab }) {
  const kind = kindOf(tab), at = parts(tab.url);
  return (
    <div class="a-site">
      <h3>{kind.title}</h3>
      {at?.host && <p class="a-host" dir="ltr">{at.host}</p>}
      <p class="second">{kind.text}</p>
      {(tab.camera || tab.microphone) && <p>{uses(tab)}</p>}
      {siteParts.value.map((Part, i) => <Part key={i} tab={tab} />)}
    </div>
  );
}

const fields = new Map<string, HTMLInputElement>();
/** The field of a page, so that Ctrl+L finds it. The new tab page's is used when that page is in front. */
export function offerField(name: string, field: HTMLInputElement | null) {
  if (field) fields.set(name, field);
  else fields.delete(name);
}
export function focusAddress(text?: string) {
  const field = [...fields.values()].reverse().find((f) => f.checkVisibility());
  if (!field) return;
  field.focus();
  field.select();
  // Ctrl+E: the question mark says that words follow, whatever they look like.
  if (text !== undefined) document.execCommand("insertText", false, text);
}

/** What was typed and not sent, for each tab. */
const drafts = new Map<string, { url: string; text: string }>();

export function AddressBar({ tab }: { tab: Tab }) {
  // The new tab page has the field itself, larger.
  return tab.url.startsWith("vanta://newtab") ? <div class="a-none" /> : <Bar tab={tab} />;
}
function Bar({ tab }: { tab: Tab }) {
  const of = useMemo(() => new Finder(), []), box = useRef<HTMLDivElement>(null), field = useRef<HTMLInputElement>(null), lock = useRef<HTMLButtonElement>(null);
  const at = parts(tab.url), kind = kindOf(tab), open = of.open.value && of.items.value.length > 0;
  useEffect(() => of.end, []);
  useEffect(() => (offerField("bar", field.current), () => offerField("bar", null)), []);

  useLayoutEffect(() => {
    const draft = drafts.get(tab.id);
    drafts.delete(tab.id);
    of.close();
    of.text.value = draft?.url === tab.url ? draft.text : "";
    return () => {
      const text = of.text.peek();
      if (text) drafts.set(tab.id, { url: tab.url, text });
      else drafts.delete(tab.id);
    };
  }, [tab.id, tab.url]);

  const done = () => {
    of.close();
    of.text.value = "";
    field.current?.blur();
  };
  const layer = useRef<Layer | undefined>(undefined);
  useEffect(() => {
    if (!open) return void layer.current?.close();
    const width = Math.min(innerWidth - 12, Math.max(box.current!.offsetWidth, 520));
    layer.current = openLayer({ kind: "card", at: box.current!, gap: 5, body: () => <div class="a-card" style={{ width: `${width}px` }}><Suggestions of={of} id="a-bar" pick={pick(of, done)} /></div> });
    return () => layer.current?.close();
  }, [open]);

  // Only a load that was seen here fills the scale; going to a tab that is ready draws nothing.
  const seen = useRef("");
  if (tab.loading) seen.current = tab.id;
  else if (seen.current !== tab.id) seen.current = "";

  const text = of.text.value !== "" || of.open.value;
  return (
    <div class="a-bar" ref={box} role="search" data-kind={nameOfKind(tab)} data-typing={text || undefined} data-lamp>
      <button
        ref={lock} type="button" class="a-lock" aria-label={`${kind.label}. About this site`} aria-haspopup="dialog" data-tip={kind.label}
        onClick={() => openPopover(lock.current!, kind.title, () => <Site tab={tab} />, { gap: 7 })}
      >
        <Icon name={!text ? kind.icon : of.items.value[of.at.value] ? from(of.items.value[of.at.value]!).icon : "search"} />
        {!text && (tab.security === "notSecure" || tab.security === "broken") && <span>{kind.label}</span>}
      </button>
      <div class="a-line-box">
        <Line of={of} field={field} list="a-bar" rest={readable(tab.url)} real={tab.url} placeholder="Search or type an address" done={done} />
        {!text && <div class="a-at" dir="ltr" aria-hidden="true">{at && <><span>{at.before}</span><b>{at.host}</b><span>{at.after}</span></>}</div>}
      </div>
      {actions.value.map(({ id, draw: Draw }) => <Draw key={id} tab={tab} />)}
      <LoadingScale key={tab.id} stage={(seen.current && tab.stage) || null} />
    </div>
  );
}

addPageAction({ id: "uses", draw: ({ tab }) => (tab.camera || tab.microphone ? <span class="a-uses" role="img" aria-label={uses(tab)} data-tip={uses(tab)}><Icon name={tab.camera ? "camera" : "mic"} /></span> : null) });
addPageAction({
  id: "zoom",
  draw: ({ tab }) => Math.abs(tab.zoom - 1) < 0.005 ? null : (
    <button type="button" class="a-zoom" aria-label={`Size ${Math.round(tab.zoom * 100)}%. Back to normal size`} data-tip="Back to normal size" onClick={() => tell(call("tabs", { cmd: "zoom", tab: tab.id, zoom: 1 }))}>{Math.round(tab.zoom * 100)}%</button>
  ),
});

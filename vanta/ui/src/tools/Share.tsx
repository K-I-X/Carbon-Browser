// Giving a page to somebody: its address, a code for a phone, what Windows shares with; and the page in another language.
import { useRef, useState } from "preact/hooks";
import { go } from "../address";
import { Answers, Key, openDialog, Select, toast } from "../controls";
import { activeTab } from "../state/store";
import { copy } from "./Library";
import { openSmall } from "./Menu";
import { qr } from "./qr";

export const copyLink = () => copy(activeTab.value!.url, "Link copied");

/** Windows' own window for sharing, where the engine has it. */
export const canShare = "share" in navigator;
export const share = () => {
  const { title, url } = activeTab.value!;
  // Closing that window without choosing is an answer too.
  return navigator.share({ title, url }).catch((error: Error) => {
    if (error.name !== "AbortError") throw new Error("Windows couldn't share this page. Copy the link instead.");
  });
};

export function openQr(url = activeTab.value!.url) {
  openSmall("QR code", ({ close }) => <Code url={url} close={close} />);
}
function Code({ url, close }: { url: string; close: () => void }) {
  const rows = qr(url), svg = useRef<SVGSVGElement>(null);
  if (!rows) return <><p class="second">This address is too long for a code that a phone could read. Copy the link instead.</p><Key icon="link" onClick={() => (close(), void copy(url, "Link copied"))}>Copy link</Key></>;
  // Four modules of white around it belong to the code.
  const n = rows.length + 8, path = rows.flatMap((row, y) => row.flatMap((on, x) => (on ? [`M${x + 4} ${y + 4}h1v1h-1z`] : []))).join("");
  const picture = async () => {
    const canvas = new OffscreenCanvas(n * 10, n * 10), pen = canvas.getContext("2d")!;
    pen.fillStyle = "#fff";
    pen.fillRect(0, 0, canvas.width, canvas.height);
    pen.scale(10, 10);
    pen.fillStyle = "#000";
    pen.fill(new Path2D(path));
    await navigator.clipboard.write([new ClipboardItem({ "image/png": canvas.convertToBlob() })]);
    toast({ text: "Copied as a picture", icon: "check", name: "copied" });
  };
  return (
    <>
      <svg ref={svg} class="g-code" viewBox={`0 0 ${n} ${n}`} role="img" aria-label={`QR code for ${url}`} shape-rendering="crispEdges"><path d={`M0 0h${n}v${n}H0z`} fill="#fff" /><path d={path} fill="#000" /></svg>
      <p class="second g-url" dir="ltr">{url.length > 120 ? `${url.slice(0, 120)}…` : url}</p>
      <p class="second">A phone's camera opens the page. The code is made on this computer.</p>
      <Key icon="copy" onClick={() => picture().catch(() => void toast({ text: "Windows didn't let VANTA copy this.", bad: true, icon: "warning" }))}>Copy as a picture</Key>
    </>
  );
}

const LANGUAGES: [string, string][] = [["ar", "Arabic"], ["zh-CN", "Chinese, simplified"], ["zh-TW", "Chinese, traditional"], ["nl", "Dutch"], ["en", "English"], ["fr", "French"], ["de", "German"], ["hi", "Hindi"], ["id", "Indonesian"], ["it", "Italian"], ["ja", "Japanese"], ["ko", "Korean"], ["fa", "Persian"], ["pl", "Polish"], ["pt", "Portuguese"], ["ru", "Russian"], ["es", "Spanish"], ["sv", "Swedish"], ["tl", "Tagalog"], ["tr", "Turkish"], ["uk", "Ukrainian"], ["ur", "Urdu"]];
let into = LANGUAGES.find(([id]) => navigator.language.startsWith(id))?.[0] ?? "en";
// shortcut: the engine has no translation of its own, so it is Google's page; a model of the person's own can take over when VANTA Intelligence is there
export const openTranslate = () => void openDialog("Translate this page", (close) => <Translate close={close} url={activeTab.value!.url} />, { icon: "language", width: 420 });
function Translate({ url, close }: { url: string; close: () => void }) {
  const [to, choose] = useState(into);
  const open = () => {
    into = to;
    close();
    void go(`https://translate.google.com/translate?sl=auto&tl=${to}&u=${encodeURIComponent(url)}`, "tab");
  };
  return (
    <div class="l-edit">
      <Select label="Into" options={LANGUAGES.map(([value, label]) => ({ value, label }))} value={to} onChange={choose} width="100%" />
      <p>The address of this page goes to Google. Google loads the page and shows it translated in a new tab.</p>
      <p class="second">Pages behind a sign-in can't be translated this way, and what you do in the translated page goes through Google too.</p>
      <Answers><Key look="main" onClick={open}>Send it to Google</Key><Key look="quiet" autofocus onClick={close}>Cancel</Key></Answers>
    </div>
  );
}

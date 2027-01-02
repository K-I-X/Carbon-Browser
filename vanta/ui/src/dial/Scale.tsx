// The straight scale: marks on whole pixels, lit up to where the value is, and the pointer standing on it. What is lit is a
// second drawing uncovered by a clip, so a change costs the graphics card a moment and the processor nothing.
import { useEffect, useState } from "preact/hooks";
import { useCanvas } from "./canvas";
import { Mark } from "./Mark";
import "./dial.css";

interface Props {
  /** How many steps the scale has, and which of its marks are long and middling: every so many. */
  marks: number;
  long?: number;
  middle?: number;
  /** 0 to 1. */
  value: number;
  pointer?: boolean;
  /** The length of a long mark. */
  height?: number;
  /** A scale along the lower edge of something has its marks growing upwards; on its own they grow down from the pointer. */
  up?: boolean;
}
export function Scale({ marks, long = 10, middle = 0, value, pointer, height = 10, up }: Props) {
  const part = (lit: boolean) => <Marks key={`${lit}`} {...{ marks, long, middle, up, lit }} />;
  const at = `${Math.max(0, Math.min(1, value)) * 100}%`;
  return (
    <div class="scale" style={{ "--at": at, height: `${height}px` }} aria-hidden="true">
      {part(false)}
      {part(true)}
      {pointer && <Mark class="scale-point" size={12} flat />}
    </div>
  );
}

function Marks({ marks, long, middle, up, lit }: { marks: number; long: number; middle: number; up?: boolean; lit: boolean }) {
  const ref = useCanvas(
    (g, width, height, token, px) => {
      g.fillStyle = token(lit ? "--mark" : "--mark-off");
      for (let i = 0; i <= marks; i++) {
        const tall = i % long === 0 ? height : middle && i % middle === 0 ? height * 0.72 : height * 0.5;
        // On a whole pixel, or neighbouring marks would differ in sharpness.
        const x = Math.round(((width - px) * i) / marks / px) * px, wide = Math.max(px, Math.round(1 / px) * px);
        g.fillRect(Math.min(x, width - wide), up ? height - tall : 0, wide, tall);
      }
    },
    [marks, long, middle, up, lit],
  );
  return <canvas ref={ref} class={lit ? "scale-lit" : undefined} />;
}

/** The moments of a load the engine really reports. */
export type Stage = "asked" | "answered" | "readable" | "complete";
const STAGE: Record<Stage, [at: number, words: string]> = {
  asked: [0.045, "Waiting for the site"],
  answered: [1 / 3, "The page is arriving"],
  readable: [2 / 3, "Readable, still loading"],
  complete: [1, "Loaded"],
};
/** Along the lower edge of the address. It moves only when something is reported, fills when the page is complete, and leaves. */
export function LoadingScale({ stage }: { stage: Stage | null }) {
  const [shown, show] = useState<Stage | null>(stage);
  useEffect(() => {
    if (stage && stage !== "complete") return show(stage);
    // Stopped or finished: the last reading stays for the time it takes to fade.
    if (stage) show(stage);
    const timer = setTimeout(() => show(null), 500);
    return () => clearTimeout(timer);
  }, [stage]);
  if (!shown) return null;
  const [at, words] = STAGE[shown];
  return (
    <div class="loading" role="progressbar" aria-label="Loading the page" aria-valuetext={words} data-done={!stage || stage === "complete" || undefined}>
      <Scale marks={108} long={36} value={at} height={4} up />
    </div>
  );
}

/** Memory in use against the target, both in gigabytes. Past the target the scale goes on, and the target keeps its place. */
export function MemoryScale({ used, target }: { used: number; target: number }) {
  const top = Math.max(used, target), each = [0.05, 0.1, 0.25, 0.5, 1].find((step) => top / step <= 62) ?? 2;
  const end = Math.ceil(top / each - 0.001) * each, over = used > target;
  return (
    <div class="memory" role="meter" aria-label="Memory" aria-valuemin={0} aria-valuemax={+end.toFixed(2)} aria-valuenow={+used.toFixed(2)} aria-valuetext={`${used.toFixed(2)} gigabytes of a target of ${target.toFixed(1)}`} data-over={over || undefined}>
      <div><span>{used.toFixed(2)} GB</span><span>target {target.toFixed(1)}</span></div>
      <Scale marks={Math.round(end / each)} long={Math.round(1 / Math.min(1, each))} middle={each < 0.2 ? Math.round(0.5 / each) : 0} value={used / end} pointer height={8} />
      {over && <i style={{ left: `${(target / end) * 100}%` }} />}
    </div>
  );
}

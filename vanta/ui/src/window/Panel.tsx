// What a feature shows beside the page. The page makes room for it, and it stays while tabs change.
import { useEffect, useRef } from "preact/hooks";
import { Icon, IconKey } from "../controls";
import { ms } from "../look/look";
import { over, remeasure } from "../layout";
import { bare, GAP, insets, panel, showPanel } from "./frame";
import { useRefs } from "./refs";

export function PanelBox() {
  const now = panel.value, box = useRef<HTMLElement>(null), ref = useRefs<HTMLElement>((e) => void (box.current = e), over);
  useEffect(() => {
    if (!now) return;
    box.current!.animate([{ opacity: 0, translate: "calc(24px * var(--move)) 0" }, {}], { duration: ms(200), easing: "cubic-bezier(.2,.8,.2,1)" });
    box.current!.focus();
    remeasure();
  }, [now?.id]);
  if (!now) return null;
  const Body = now.body, edge = bare.value ? 0 : GAP;
  return (
    <aside key={now.id} class="w-panel" ref={ref} tabIndex={-1} aria-labelledby="w-panel" style={{ width: `${now.width ?? 340}px`, top: `${insets.value[1]}px`, right: `${edge}px`, bottom: `${edge}px` }}
      onKeyDown={(e) => e.key === "Escape" && !e.defaultPrevented && showPanel(null)}>
      <header><Icon name={now.icon} /><h2 id="w-panel">{now.title}</h2><IconKey icon="close" label="Close the panel" size="small" onClick={() => showPanel(null)} /></header>
      <div class="w-panel-body scroll"><Body /></div>
    </aside>
  );
}

// The bar: the V and its menu, going back and on, the address, the person's own keys, and Windows' three.
import { useEffect, useRef } from "preact/hooks";
import { AddressBar } from "../address";
import { call } from "../bridge";
import { command } from "../command/commands";
import { Icon, IconKey, menuProps, openMenu, tell } from "../controls";
import { Mark } from "../dial/Mark";
import { drag, maximizeButton, noDrag } from "../layout";
import { isDark } from "../look/theme";
import { theme } from "../look/look";
import { activeTab, isOwnPage, win } from "../state/store";
import { send } from "../tabs/act";
import { LiveDownloads, ToolsKey } from "../tools";
import { logo, menuItems } from "./commands";
import { atTop, bare, OPEN, RAIL, side, sideNow, sideWidth } from "./frame";
import { useRefs } from "./refs";
import { SpaceKey } from "./Spaces";
import { barMenu, Toolbar } from "./Toolbar";

function Logo() {
  const own = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    logo.open = () => own.current && openMenu(own.current, menuItems(), "VANTA", { keyboard: true });
    return () => void (logo.open = undefined);
  }, []);
  return <button type="button" class="w-logo" ref={useRefs<HTMLButtonElement>((e) => void (own.current = e), noDrag)} {...menuProps(menuItems, "VANTA")} aria-label="VANTA" data-tip="Menu" data-lamp="rim"><Mark size={18} onLight={!isDark(theme.value)} /></button>;
}

export function Captions() {
  const big = win.value?.maximized, to = (cmd: "minimize" | "toggleMaximize" | "close") => () => tell(call("window", { cmd }));
  return (
    <div class="w-captions" ref={noDrag}>
      <button type="button" aria-label="Minimize" onClick={to("minimize")}><Icon name="minimize" /></button>
      <button type="button" aria-label={big ? "Restore" : "Maximize"} ref={maximizeButton} onClick={to("toggleMaximize")}><Icon name={big ? "restore" : "maximize"} /></button>
      <button type="button" aria-label="Close" data-close onClick={to("close")}><Icon name="close" /></button>
    </div>
  );
}

const keysOf = (id: string) => command(id)?.keys[0];
function Ways() {
  const tab = activeTab.value, none = !tab || isOwnPage(tab.url);
  return (
    <div class="w-ways" ref={noDrag}>
      <IconKey icon="back" label="Back" keys={keysOf("page.back")} disabled={!tab?.canBack} onClick={() => send({ cmd: "back", tab: tab!.id })} />
      <IconKey icon="forward" label="Forward" keys={keysOf("page.forward")} disabled={!tab?.canForward} onClick={() => send({ cmd: "forward", tab: tab!.id })} />
      {tab?.loading ? <IconKey icon="stop" label="Stop loading" onClick={() => send({ cmd: "stop", tab: tab.id })} />
        : <IconKey icon="reload" label="Reload" keys={keysOf("page.reload")} disabled={none} onClick={(e) => send({ cmd: "reload", tab: tab!.id, hard: e.shiftKey })} />}
    </div>
  );
}

export function Bar() {
  const tab = activeTab.value, top = atTop.value;
  // The address begins where the page does.
  const lead = top || bare.value ? undefined : { wide: sideWidth.value, pinned: OPEN, narrow: RAIL, hidden: 0 }[sideNow.value];
  const blank = !tab || tab.url.startsWith("vanta://newtab");
  return (
    <header class="w-bar" ref={drag} onContextMenu={(e) => (e.target as Element).closest("input, .w-tool, .a-bar") || barMenu(e, "bar")}>
      <div class="w-lead" style={lead ? { width: `${lead}px` } : undefined} data-tight={lead === RAIL || undefined}>
        <Logo />
        {lead !== RAIL && <SpaceKey small={top || !lead} />}
        {!!lead && lead !== RAIL && <><span class="w-gap" /><IconKey icon="sidebar" label="Icons only" ref={noDrag} onClick={() => side.set(side.value === "wide" ? "narrow" : "wide")} /></>}
      </div>
      <Ways />
      <div class="w-address" ref={blank ? undefined : noDrag}>{tab && <AddressBar tab={tab} />}</div>
      <LiveDownloads />
      <Toolbar bar="bar" />
      <ToolsKey />
      {!top && <Captions />}
    </header>
  );
}

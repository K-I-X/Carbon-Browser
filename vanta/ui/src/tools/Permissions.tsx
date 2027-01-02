// What a website may do: below what the lock says about it, and as a tool of its own.
import { useEffect, useState } from "preact/hooks";
import type { Permission } from "../api/gen/Permission";
import type { PermissionKind } from "../api/gen/PermissionKind";
import type { PermissionState } from "../api/gen/PermissionState";
import type { Tab } from "../api/gen/Tab";
import { call } from "../bridge";
import { Icon, Key, Select, tell, type IconName } from "../controls";
import { activeTab } from "../state/store";
import { can } from "./can";
import { openSmall } from "./Menu";
import { siteOf } from "./words";

/** Name, icon, and what happens when nothing was chosen. */
const KINDS: Record<PermissionKind, [string, IconName, string]> = {
  camera: ["Camera", "video", "Ask"], microphone: ["Microphone", "mic", "Ask"], location: ["Your place", "place", "Ask"], notifications: ["Notifications", "bell", "Ask"],
  clipboard: ["Read what you copied", "paste", "Ask"], autoplay: ["Play sound by itself", "sound", "As the engine does"], downloads: ["Several downloads at once", "download", "Ask"],
  files: ["Change files you open", "edit", "Ask"], fonts: ["See your fonts", "text", "Ask"], sensors: ["Motion and light", "gauge", "As the engine does"], midi: ["Music devices", "music", "Ask"],
  windows: ["Place windows on your screens", "monitor", "Ask"], localNetwork: ["Devices in your network", "network", "Ask"],
};
/** Shown at first; the others when they were changed, or when asked for. */
const FIRST: PermissionKind[] = ["camera", "microphone", "location", "notifications"];

export function Permissions({ tab }: { tab: Tab }) {
  const [list, set] = useState<Permission[]>([]), [all, show] = useState(false);
  const load = () => call<Permission[], "tools">("tools", { cmd: "permissions", tab: tab.id }).then(set);
  useEffect(() => tell(load()), [tab.id, siteOf(tab.url)]);
  const change = (kind: PermissionKind, state: PermissionState) => tell(call("tools", { cmd: "setPermission", tab: tab.id, kind, state }).then(load).then(() => void 0));
  const rows = list.filter((p) => p.kind in KINDS && (all || FIRST.includes(p.kind) || p.state !== "usual"));
  if (!list.length) return null;
  return (
    <div class="g-may" role="group" aria-label="What this site may do">
      {rows.map(({ kind, state }) => {
        const [title, icon, usual] = KINDS[kind];
        return (
          <div key={kind}><Icon name={icon} /><span class="cut">{title}</span>
            <Select<PermissionState> label={title} value={state} width={108} onChange={(to) => change(kind, to)} options={[{ value: "usual", label: usual }, { value: "allow", label: "Allow" }, { value: "block", label: "Block" }]} />
          </div>
        );
      })}
      {rows.length < list.length && <Key look="quiet" onClick={() => show(true)}>Everything else</Key>}
      <p class="second">What the page is using already stays until you load it again.</p>
    </div>
  );
}
export const hasPermissions = (tab: Tab | null | undefined) => can("permissions") && !!tab && /^https?:/.test(tab.url);
export const openPermissions = () => {
  const tab = activeTab.value!;
  openSmall(`What ${siteOf(tab.url)} may do`, () => <Permissions tab={tab} />);
};
/** For the lock. */
export const SiteMay = ({ tab }: { tab: Tab }) => (hasPermissions(tab) ? <Permissions tab={tab} /> : null);

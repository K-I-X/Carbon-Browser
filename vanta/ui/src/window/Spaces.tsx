// Spaces: the key with the name of this one, the row of all of them, and making or changing one.
import { useSignal } from "@preact/signals";
import type { Space } from "../api/gen/Space";
import { call } from "../bridge";
import { line } from "../command/commands";
import { Answers, contextMenu, Field, Icon, isIcon, Key, menuProps, openDialog, Switch, tell, type Items } from "../controls";
import { noDrag } from "../layout";
import { target, useAttached, usePlate, useSort } from "../motion";
import { spaces, tabs, win } from "../state/store";
import * as act from "../tabs/act";
import { spaceTarget } from "../tabs/carry";
import { COLOURS } from "../tabs/colours";
import { Colours, Icons } from "../tabs/pick";
import { useRefs } from "./refs";

const iconOf = (space: Space) => (isIcon(space.icon) ? space.icon : "space");
const order = (list: readonly Space[]) => tell(call("spaces", { cmd: "order", spaces: list.map((s) => s.id) }));

function Edit({ space, close }: { space: Space | undefined; close: () => void }) {
  const now = useSignal<Space>(space ?? { id: "", name: "", icon: "space", color: Object.values(COLOURS)[spaces.peek().length % 7]!, values: {}, isolated: false }), set = (more: Partial<Space>) => void (now.value = { ...now.value, ...more });
  const save = async () => {
    const id = await call<string, "spaces">("spaces", { cmd: "save", space: { ...now.peek(), name: now.peek().name.trim() || "New Space" } });
    close();
    if (!space) act.switchSpace(id);
  };
  return (
    <form class="t-edit" onSubmit={(e) => (e.preventDefault(), tell(save()))}>
      <Field label="Name" placeholder="Work, home, a trip" value={now.value.name} autofocus maxLength={60} onInput={(name) => set({ name })} />
      <Colours own value={now.value.color} onPick={(color) => set({ color })} />
      <Icons value={now.value.icon} onPick={(icon) => set({ icon })} />
      <div class="t-apart">
        <span><b id="t-apart">Signed in separately</b><small>{space ? "Chosen when the Space is made, so it can’t change now." : "Its pages have cookies of their own, so you can use a second account. This can’t be changed later."}</small></span>
        <Switch aria-labelledby="t-apart" on={now.value.isolated} disabled={!!space} onChange={(isolated) => set({ isolated })} />
      </div>
      <Answers>
        <Key look="main" type="submit">{space ? "Save" : "Make the Space"}</Key>
        <Key look="quiet" onClick={close}>Cancel</Key>
      </Answers>
    </form>
  );
}
export const editSpace = (space?: Space) => void openDialog(space ? `Change “${space.name}”` : "New Space", (close) => <Edit space={space} close={close} />);

const aboutItems = (space: Space): Items => {
  const list = spaces.value, at = list.indexOf(space), to = (k: number) => order(list.toSpliced(at, 1).toSpliced(k, 0, space));
  return [
    { label: "Change name, colour, icon…", icon: "edit", run: () => editSpace(space) },
    at > 0 && { label: "Move back", icon: "left", run: () => to(at - 1) },
    at < list.length - 1 && { label: "Move on", icon: "right", run: () => to(at + 1) },
    "-",
    list.length > 1 && { label: `Remove “${space.name}” and its tabs`, icon: "trash", run: () => act.removeSpace(space.id) },
  ];
};
const spaceItems = (): Items => {
  const now = spaces.value.find((s) => s.id === tabs.value.space);
  return [
    ...spaces.value.map((s) => ({ label: s.name, icon: iconOf(s), color: s.color ?? undefined, one: true, on: s === now, note: act.count(tabs.value.tabs.filter((t) => t.space === s.id).length), run: () => s !== now && act.switchSpace(s.id) })),
    "-", ...(now ? aboutItems(now) : []), "-", line("spaces.new"),
  ];
};

/** The name of the Space that is showing. In a Ghost window it says so, and there is nothing to choose. */
export function SpaceKey({ small = false }: { small?: boolean }) {
  const now = spaces.value.find((s) => s.id === tabs.value.space);
  if (win.value?.ghost) return <span class="w-space" data-ghost><Icon name="ghost" />{!small && <span class="cut">Ghost</span>}</span>;
  if (!now) return null;
  return (
    <button type="button" class="w-space" ref={noDrag} {...menuProps(spaceItems, "Spaces")} aria-label={`Space: ${now.name}`} {...(small && { "data-tip": now.name })}>
      {small && <span style={{ color: now.color ?? undefined }}><Icon name={iconOf(now)} /></span>}
      {!small && <span class="cut" dir="auto">{now.name}</span>}
      <Icon name="down" size={12} />
    </button>
  );
}

function One({ space, on }: { space: Space; on: boolean }) {
  const drop = useAttached<HTMLButtonElement>((e) => target(e, spaceTarget(space.id, space.name)));
  return (
    <button type="button" class="w-one" ref={drop} data-id={space.id} aria-pressed={on} aria-label={space.name} data-tip={space.name} data-side="above"
      onClick={() => on || act.switchSpace(space.id)} onContextMenu={(e) => contextMenu(e, aboutItems(space), space.name)}>
      <span style={space.color && !on ? { color: space.color } : undefined}><Icon name={iconOf(space)} /></span>
    </button>
  );
}
/** Every Space as a key. Tabs can be dropped on one, and the row can be put in another order. */
export function SpaceRow() {
  const [sorts] = useSort<HTMLDivElement>({
    items: ".w-one", axis: "x", group: "spaces", id: (e) => e.dataset.id!, name: (e) => e.ariaLabel ?? "",
    drop: (id, before) => {
      const list = spaces.peek(), moved = list.find((s) => s.id === id)!, rest = list.filter((s) => s !== moved), at = rest.findIndex((s) => s.id === before);
      order(rest.toSpliced(at < 0 ? rest.length : at, 0, moved));
    },
  });
  const [plate] = usePlate<HTMLDivElement>({ items: ".w-one" });
  const ref = useRefs<HTMLDivElement>(sorts, plate);
  if (win.value?.ghost || spaces.value.length < 2) return null;
  return <div class="w-spaces" role="group" aria-label="Spaces" ref={ref}>{spaces.value.map((s) => <One key={s.id} space={s} on={s.id === tabs.value.space} />)}</div>;
}

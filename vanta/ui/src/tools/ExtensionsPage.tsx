// `vanta://extensions`: what the engine has in this profile. It takes extensions from a folder, not from a shop.
import { useEffect, useState } from "preact/hooks";
import type { Extension } from "../api/gen/Extension";
import { call } from "../bridge";
import { ask, Empty, Icon, Key, Switch, tell, toast } from "../controls";

export function ExtensionsPage() {
  const [list, set] = useState<Extension[] | null>(null);
  const load = () => call<Extension[], "tools">("tools", { cmd: "extensions" }).then(set);
  useEffect(() => tell(load()), []);
  const add = async () => {
    const made = await call<Extension | null, "tools">("tools", { cmd: "addExtension" });
    if (!made) return;
    toast({ text: "Extension added", note: made.name, icon: "extension" });
    await load();
  };
  const turn = (e: Extension, on: boolean) => tell(call("tools", { cmd: "setExtension", id: e.id, on }).then(load));
  const remove = async (e: Extension) => {
    if ((await ask({ title: "Remove this extension?", text: `“${e.name}” goes, with everything it has kept. Its folder stays where it is.`, yes: "Remove it", danger: true })).yes) await call("tools", { cmd: "removeExtension", id: e.id }).then(load);
  };
  return (
    <div class="k-page scroll">
      <div>
        <header class="l-head"><div><h2>Extensions</h2></div><Key icon="plus" onClick={() => tell(add())}>Add from a folder…</Key></header>
        {list?.length === 0 ? <Empty icon="extension" title="No extensions">Unpack an extension into a folder and choose that folder. An extension can see and change the pages you visit, so add only what you trust.</Empty> : (
          <ul class="k-list">{list?.map((e) => (
            <li key={e.id}><Icon name="extension" size={20} /><div><b class="cut" dir="auto">{e.name}</b><small class="cut" dir="ltr">{e.id}</small></div><Key look="quiet" onClick={() => tell(remove(e))}>Remove…</Key><Switch on={e.on} label={e.name} onChange={(on) => turn(e, on)} /></li>
          ))}</ul>
        )}
        <p class="second">The engine doesn't say what an extension may do, can't take one from a shop, doesn't update them, and runs none in Ghost windows. Load a page again after a change.</p>
      </div>
    </div>
  );
}

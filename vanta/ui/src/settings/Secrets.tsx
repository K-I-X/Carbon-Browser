// The person's own keys for outside services. A key goes from here to Windows' protected storage and never comes back: the page
// only knows who has one.
import { useState } from "preact/hooks";
import type { Choice } from "../api/gen/Choice";
import { call } from "../bridge";
import { Field, Key, tell, toast } from "../controls";

function Service({ of, has }: { of: Choice; has: boolean }) {
  const [key, type] = useState("");
  const send = (to: string, text: string) => tell(call("settings", { cmd: "setKey", service: of.value, key: to }).then(() => (type(""), void toast({ text, icon: "check", name: "key" }))));
  const save = () => key.trim() && send(key.trim(), `Windows keeps your key for ${of.label}`);
  return has
    ? <div class="s-item"><span class="cut">{of.label}</span><small>has your key</small><Key look="quiet" aria-label={`Remove the key for ${of.label}`} onClick={() => send("", `The key for ${of.label} is gone`)}>Remove</Key></div>
    : <div class="s-add"><Field label={`Your key for ${of.label}`} type="password" value={key} placeholder={`Key for ${of.label}`} onInput={type} onKeyDown={(e) => e.key === "Enter" && !e.isComposing && save()} /><Key onClick={save} disabled={!key.trim()}>Keep</Key></div>;
}
export const Secrets = ({ services, has }: { services: readonly Choice[]; has: readonly string[] }) => (
  <div class="s-lines" role="group" aria-label="Your own keys">{services.map((s) => <Service key={s.value} of={s} has={has.includes(s.value)} />)}</div>
);

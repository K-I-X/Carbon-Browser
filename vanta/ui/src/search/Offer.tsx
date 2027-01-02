// What something costs: only what a source really gave, and when it saw it.
import type { Offer } from "../api/gen/Offer";
import { say, writing } from "./state";

export function Price({ offer }: { offer: Offer }) {
  const words = say.value, w = writing.value;
  return (
    <p class="s-offer">
      <b dir="ltr">{w.money(offer.price, offer.currency)}</b>
      <span dir="auto">{offer.seller}</span>
      <small>{offer.at === null ? words.seenUnknown : words.seenAt(w.when(offer.at))}</small>
    </p>
  );
}

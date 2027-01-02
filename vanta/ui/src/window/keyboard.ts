// Who has the keyboard, and what is said when a page takes the whole window.
import { effect, untracked } from "@preact/signals";
import { call } from "../bridge";
import { tell, toast } from "../controls";
import { isModal } from "../layout";
import { activeTab, isOwnPage } from "../state/store";
import { picked } from "../tabs/act";
import { gone } from "./frame";

// After a click with the mouse on a tab or a key of the bar, typing and the arrows belong to the page again, as in every
// browser. Whoever comes by keyboard stays where they are.
addEventListener("click", (e) => {
  if (!e.detail) return;
  // A moment later: a menu gives the keyboard back to its key first, and a field may have opened.
  setTimeout(() => {
    const at = document.activeElement, tab = activeTab.peek();
    if (!tab || isOwnPage(tab.url) || isModal() || picked.peek().size || !at?.matches(":is(.w-top, .t-side, .w-stage) *") || at.matches("input, textarea")) return;
    tell(call("window", { cmd: "focusPage" }));
  }, 80);
});

// Whoever takes the whole window could draw a false one, so the person is told who it is.
let away: (() => void) | undefined;
effect(() => {
  const whole = gone.value;
  // The list of toasts is read and written here, and must not wake this up.
  untracked(() => {
    away?.();
    const tab = whole && activeTab.peek();
    away = tab ? toast({ text: `${URL.parse(tab.url)?.hostname ?? "This page"} has the whole screen.`, note: "Esc leaves it", name: "whole", icon: "monitor" }) : undefined;
  });
});

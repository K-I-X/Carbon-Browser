// What was blocked and where it is off: the shield in the address bar, a page of the settings, and a widget. The program blocks.
import { addPageAction } from "../address";
import { addWidget } from "../pages/newtab/widgets";
import { addSection, sectionOf } from "../settings/sections";
import "./blocking.css";
import { Lists } from "./Settings";
import { Shield } from "./Shield";
import { all, now, number } from "./state";

const Total = () => now.value && <div class="b-total"><b>{number(all(now.value.total))}</b><p>requests stopped in all, for ads, trackers and harmful sites</p></div>;

// A program that can't block answers nothing, and then none of this is there.
const stop = now.subscribe((state) => {
  if (!state) return;
  queueMicrotask(() => stop());
  addPageAction({ id: "blocking", draw: Shield });
  addSection({ ...sectionOf("blocking"), body: Lists });
  addWidget({ id: "blocking", name: "Stopped so far", about: "How many requests were stopped in all", icon: "shield", sizes: ["small"], body: Total });
});
export { Harmful } from "./Harmful";

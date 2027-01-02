import type { Found } from "../api/gen/Found";
import type { Items } from "../controls";
import { bookmark, choose, copy, hideSite, openBehind, openBeside, weigh } from "./do";
import { isChosen, say } from "./state";
import { openJudge, openWhy } from "./Why";

/** Everything one can do with a result. */
export function resultMenu(found: Found): Items {
  const words = say.value, site = found.shown.host, on = isChosen(found.url);
  return [
    { label: words.openBeside, icon: "split", keys: "B", run: () => openBeside(found) },
    { label: words.openBehind, icon: "tab", keys: "Ctrl+Enter", run: () => openBehind(found.url) },
    { label: on ? words.dropCompare : words.addCompare, icon: "select", keys: "X", run: () => choose(found) },
    "-",
    { label: words.bookmark, icon: "bookmark", run: () => bookmark(found) },
    { label: words.copyLink, icon: "link", run: () => void copy(found.url) },
    "-",
    { label: words.raise(site), icon: "up", run: () => weigh(site, 1) },
    { label: words.lower(site), icon: "down", run: () => weigh(site, -1) },
    { label: words.hide(site), icon: "eyeOff", keys: "H", run: () => hideSite(site) },
    "-",
    { label: words.why, icon: "gauge", keys: "W", run: () => openWhy(found) },
    { label: words.judge, icon: "edit", run: () => openJudge(found) },
  ];
}

// VANTA's own pages, each with its name. The window draws `<OwnPage tab={tab} />`; a feature adds a page with `addPage`.
import { addCommands } from "../command/commands";
import { call } from "../bridge";
import "../settings";
import { activeTab } from "../state/store";
import { changing } from "./newtab/Change";
import { NewTab } from "./newtab/NewTab";
import { addPage } from "./own";

addPage({ name: "newtab", title: "New tab", body: NewTab });
addCommands([{
  id: "newtab.change", title: "Change the new tab page", group: "VANTA", icon: "edit", words: "customize theme wallpaper layout widgets background look",
  run: async () => {
    if (!activeTab.value?.url.startsWith("vanta://newtab")) await call("tabs", { cmd: "open", url: null, background: false, place: null });
    changing.value = true;
  },
}]);
export { addPage, Frame, goTo, OwnPage, type OwnPageInfo } from "./own";

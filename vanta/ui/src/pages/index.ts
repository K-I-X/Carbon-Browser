// VANTA's own pages, each with its name. The window draws `<OwnPage tab={tab} />`; a feature adds a page with `addPage`.
import "../settings";
import { NewTab } from "./newtab/NewTab";
import { addPage } from "./own";

addPage({ name: "newtab", title: "New tab", body: NewTab });
export { addPage, Frame, goTo, OwnPage, type OwnPageInfo } from "./own";

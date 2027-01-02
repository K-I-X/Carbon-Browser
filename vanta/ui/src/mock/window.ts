import { answer, tell } from "./link";
import { lay } from "./pages";
import { world } from "./world";

answer("window", (c) => {
  const { window: win } = world;
  if (c.cmd === "ready") return world;
  if (c.cmd === "layout") return lay(c.report);
  if (c.cmd === "focusPage") return (document.activeElement as HTMLElement | null)?.blur();
  if (c.cmd === "toggleMaximize") win.maximized = !win.maximized;
  if (c.cmd === "toggleFullscreen") win.fullscreen = !win.fullscreen;
  tell("window.state", win);
});
// The settings' own stand-in answers instead as soon as it is there.
answer("settings", (c) => {
  if (c.cmd === "list") return [];
  if (c.cmd === "set") world.settings[c.key] = c.value;
  tell("settings.changed", world.settings);
});
/** For tests: what only Windows or a page does. */
Object.assign(globalThis, { stand: { world, tell, window: (to: Partial<typeof world.window>) => tell("window.state", Object.assign(world.window, to)) } });

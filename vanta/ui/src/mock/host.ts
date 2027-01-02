// A stand-in for the Rust program, for working on the interface in an ordinary browser. Development only: `main.tsx`
// loads it only under `npm run dev`, and the build leaves it out. One file for each area; add yours to the imports.
//
// What the window starts with can be said in the address: `?set=tabs.layout:vertical,appearance.rows:36` for settings,
// `?crowd=200` for that many tabs, `?few` for two, `?backdrop`, `?ghost`, `?first`.
import "./window";
import "./tabs";
import "./spaces";
import "./pages";
import "./library";
import "./tools";
import "./blocking";
// The files of the address bar and the settings, as soon as they are there.
import.meta.glob(["./address.ts", "./settings.ts", "./keys.ts"], { eager: true });

export { answer, mock, tell } from "./link";
export { find, makeTab, world } from "./world";

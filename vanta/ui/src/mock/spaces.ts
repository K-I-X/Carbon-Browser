import { answer, tell } from "./link";
import { all, removeSpace, switchTo } from "./tabs";
import { newId, world } from "./world";

answer("spaces", (c) => {
  const { spaces } = world;
  switch (c.cmd) {
    case "list": return spaces;
    case "save": {
      const space = { ...c.space, id: c.space.id || newId("s"), name: c.space.name.trim() || "New Space" }, at = spaces.findIndex((s) => s.id === space.id);
      if (at < 0) spaces.push(space);
      else spaces[at] = space;
      tell("spaces.changed", spaces);
      return space.id;
    }
    case "remove":
      if (spaces.length < 2) throw new Error("This is your only Space. Make another one first.");
      removeSpace(c.space);
      tell("spaces.changed", spaces);
      return all();
    case "order":
      spaces.sort((a, b) => c.spaces.indexOf(a.id) - c.spaces.indexOf(b.id));
      tell("spaces.changed", spaces);
      return all();
    case "switch": switchTo(c.space); return all();
  }
});

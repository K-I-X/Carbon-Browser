import assert from "node:assert/strict";
import { test } from "node:test";
import { call, connect, on, type Incoming } from "../src/bridge.ts";

test("replies find their question, errors reject, events reach every listener until it leaves", async () => {
  assert.rejects(call("window", { cmd: "minimize" }), /isn't connected/);
  const posted: { id: number; area: string; args: unknown }[] = [];
  let say: (message: Incoming) => void = () => {};
  connect({ post: (message) => void posted.push(message), listen: (hear) => void (say = hear) });

  const first = call<string, "tabs">("tabs", { cmd: "duplicate", tab: "a" });
  const second = call("tabs", { cmd: "stop", tab: "b" });
  say({ re: posted[1]!.id, err: "That tab is closed." });
  say({ re: posted[0]!.id, ok: "new" });
  assert.equal(await first, "new");
  await assert.rejects(second, /That tab is closed/);
  assert.deepEqual(posted[0]!.args, { cmd: "duplicate", tab: "a" });

  const heard: number[] = [];
  const leave = on<number>("x", (n) => heard.push(n));
  on<number>("x", (n) => heard.push(n * 10));
  say({ ev: "x", data: 1 });
  leave();
  say({ ev: "x", data: 2 });
  assert.deepEqual(heard, [1, 10, 20]);
});

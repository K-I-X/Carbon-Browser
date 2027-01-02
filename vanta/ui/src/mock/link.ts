// The stand-in's end of the link: who answers which area, and how events are sent.
import type { Areas, Host, Incoming } from "../bridge";

let hear: (message: Incoming) => void = () => {};
/** Sends an event, as the program does. */
export const tell = (ev: string, data: unknown) => hear({ ev, data: structuredClone(data) });

const handlers: { [Area in keyof Areas]?: (args: Areas[Area]) => unknown } = {};
/** A feature's own stand-in: `answer("history", (c) => …)`. What it returns is the reply; throwing is an error reply. */
export function answer<Area extends keyof Areas>(area: Area, handler: (args: Areas[Area]) => unknown) {
  handlers[area] = handler as never;
}

export const mock: Host = {
  listen: (to) => void (hear = to),
  post: ({ id, area, args }) =>
    setTimeout(async () => {
      try {
        const handler = handlers[area as keyof Areas] as ((args: unknown) => unknown) | undefined;
        if (!handler) throw new Error(`The stand-in has no "${area}".`);
        hear({ re: id, ok: structuredClone((await handler(args)) ?? null) });
      } catch (error) {
        hear({ re: id, err: (error as Error).message });
      }
    }),
};

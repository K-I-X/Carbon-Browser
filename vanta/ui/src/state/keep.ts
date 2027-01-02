// State of the interface that lasts: how wide the sidebar is, what is on the toolbar. It is kept in the program's settings
// when they have a place for it, and otherwise beside the interface, in this profile.
import { computed, signal } from "@preact/signals";
import { call } from "../bridge";
import { tell } from "../controls/say";
import { kept as saved, settings } from "./store";

export interface Kept<T> {
  readonly value: T;
  set(value: T): void;
}
/** `fits` checks what was stored: it may be from another version. */
export function keep<T>(name: string, otherwise: T, fits: (value: unknown) => boolean = (value) => typeof value === typeof otherwise): Kept<T> {
  const at = `vanta.${name}`;
  const read = () => {
    try {
      const value: unknown = JSON.parse(localStorage.getItem(at) ?? "null");
      return fits(value) ? (value as T) : otherwise;
    } catch {
      return otherwise;
    }
  };
  const own = signal(read());
  // Every window of the profile looks the same.
  addEventListener("storage", (e) => e.key === at && (own.value = read()));
  const now = computed(() => (name in settings.value && fits(settings.value[name]) ? (settings.value[name] as T) : own.value));
  return {
    get value() {
      return now.value;
    },
    set(value) {
      if (name in saved.peek()) return tell(call("settings", { cmd: "set", key: name, value: value as never }));
      own.value = value;
      localStorage.setItem(at, JSON.stringify(value));
    },
  };
}

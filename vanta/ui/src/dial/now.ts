// The time of day, changing once a minute and costing nothing in between or while the window is hidden.
import { useEffect, useState } from "preact/hooks";

export function useNow(): number {
  const [now, set] = useState(Date.now);
  useEffect(() => {
    let timer = 0;
    const tick = () => {
      clearTimeout(timer);
      if (document.hidden) return;
      set(Date.now());
      timer = window.setTimeout(tick, 60_000 - (Date.now() % 60_000) + 20);
    };
    tick();
    document.addEventListener("visibilitychange", tick);
    return () => (clearTimeout(timer), document.removeEventListener("visibilitychange", tick));
  }, []);
  return now;
}

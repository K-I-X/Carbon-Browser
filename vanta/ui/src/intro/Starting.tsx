// What a window shows while it waits for the program. Nothing at all for a quarter of a second, so an ordinary start never shows it.
import { SMALL } from "../dial/mark";
import "./intro.css";

export const Starting = () => (
  <div class="starting" role="status" aria-label="VANTA is starting">
    <svg viewBox="0 0 100 127" fill="currentColor" stroke="currentColor" aria-hidden="true">
      <path stroke="none" d={SMALL.lit} />
      <path stroke="none" opacity="0.5" d={SMALL.shade} />
      <path class="needle" stroke="none" opacity="0.85" d={SMALL.needle} />
      {Array.from({ length: 11 }, (_, i) => (
        <path key={i} class="waited" stroke-width="2.4" style={{ "--n": i + 1 }} d={`M${5 + i * 9} 112v${i % 5 ? 8 : 15}`} />
      ))}
    </svg>
  </div>
);

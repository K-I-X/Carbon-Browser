// The logo at any size. Metal from 49 pixels up, three flat planes below, or one colour.
import { forced } from "./canvas";
import { FLAT, FLAT_SMALL, metalSvg, SMALL } from "./mark";

// Two drawings at most, made when first shown. An image keeps the gradients' names out of the page.
const metal = new Map<boolean, string>();
const source = (onLight: boolean) => {
  let url = metal.get(onLight);
  if (!url) metal.set(onLight, (url = `data:image/svg+xml,${encodeURIComponent(metalSvg(onLight))}`));
  return url;
};

/** The mark's shape as a CSS picture, to cut light out with. */
export const SHAPE = `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><path d="${FLAT}"/></svg>`)}")`;

interface Props {
  size: number;
  /** One colour, the text's own. In high contrast it always is, unless this is false. */
  flat?: boolean;
  onLight?: boolean;
  class?: string;
}
/** It says nothing to screen readers: what it stands beside has the name. */
export function Mark({ size, flat = forced.value, onLight = false, class: name }: Props) {
  if (!flat && size > 48) return <img class={name} src={source(onLight)} width={size} height={size} alt="" draggable={false} />;
  const [lit, shade, needle] = flat ? [] : onLight ? ["#6B6E78", "#17181C", "#3A3C44"] : ["#F5F6F8", "#8C8F99", "#DCDEE3"];
  return (
    <svg class={name} viewBox="0 0 100 100" width={size} height={size} aria-hidden="true" fill="currentColor">
      {flat ? (
        <path d={size > 48 ? FLAT : FLAT_SMALL} />
      ) : (
        <>
          <path fill={lit} d={SMALL.lit} />
          <path fill={shade} d={SMALL.shade} />
          <path fill={needle} d={SMALL.needle} />
        </>
      )}
    </svg>
  );
}

import type { ComponentChildren } from "preact";
import { useState } from "preact/hooks";
import { Icon } from "../icons/Icon";
import type { IconName } from "../icons/icons";

/** Nothing here yet: why, and what to do about it. */
export const Empty = ({ icon, title, children, action }: { icon?: IconName; title: string; children?: ComponentChildren; action?: ComponentChildren }) => (
  <div class="v-empty">
    {icon && <Icon name={icon} size={24} />}
    <h3>{title}</h3>
    {children && <p>{children}</p>}
    {action}
  </div>
);

/** A site's icon, or a plain page when it has none or it can't be loaded. */
export function SiteIcon({ src, size = 16, name = "page" }: { src: string | null; size?: number; name?: IconName }) {
  const [broken, breaks] = useState<string | null>(null);
  return src && src !== broken ? <img class="v-site" src={src} width={size} height={size} alt="" draggable={false} onError={() => breaks(src)} /> : <Icon name={name} size={size} />;
}

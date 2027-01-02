// Buttons. VANTA calls them keys.
import type { ButtonHTMLAttributes, ComponentChildren, Ref } from "preact";
import { useCallback, useRef } from "preact/hooks";
import { Icon } from "../icons/Icon";
import type { IconName } from "../icons/icons";
import { isOpen } from "./layer";
import { menuProps, type Items, type MenuWish } from "./menu";
import { ariaKeys, keyWords } from "./words";

type Rest = Omit<ButtonHTMLAttributes<HTMLButtonElement>, "icon" | "label">;

interface KeyProps extends Rest {
  /** `main` is the one thing to do here, `quiet` the way out. */
  look?: "plain" | "main" | "quiet";
  icon?: IconName;
  danger?: boolean;
  children: ComponentChildren;
}
export const Key = ({ look = "plain", icon, danger, children, class: more = "", ...rest }: KeyProps) => (
  <button type="button" {...rest} class={`v-key ${more}`} data-look={look} data-lamp={look === "plain" ? "" : look === "main" ? "rim" : undefined} data-danger={danger}>
    {icon && <Icon name={icon} />}
    {children}
  </button>
);

interface IconKeyProps extends Rest {
  icon: IconName;
  /** Its name for screen readers, and its tooltip. */
  label: string;
  /** Its shortcut, shown in the tooltip. */
  keys?: string;
  /** It is a switch, and this is what it is now. */
  pressed?: boolean;
  size?: "small";
  children?: ComponentChildren;
}
export const IconKey = ({ icon, label, keys, pressed, size, children, class: more = "", ...rest }: IconKeyProps) => (
  <button
    type="button" aria-label={label} data-tip={label} data-keys={keys && keyWords(keys)} aria-keyshortcuts={keys && ariaKeys(keys)}
    aria-pressed={pressed} {...rest} class={`v-icon-key ${more}`} data-size={size}
  >
    <Icon name={icon} size={size === "small" ? 14 : 16} />
    {children}
  </button>
);

/** An icon key that opens a menu. It is a plate for as long as the menu is there. */
export function MenuKey({ items, wish, ref, ...rest }: Omit<IconKeyProps, "pressed"> & { items: () => Items; wish?: MenuWish }) {
  const own = useRef<HTMLButtonElement>(null);
  return <IconKey {...rest} ref={useBoth(own, ref)} {...menuProps(items, rest.label, wish)} aria-expanded={isOpen(own.current)} />;
}

/** One element, two refs: the component's own, and the one it was given (`noDrag`, say). */
function useBoth<T>(own: { current: T | null }, given?: Ref<T>) {
  return useCallback((element: T | null) => {
    own.current = element;
    if (typeof given === "function") return given(element);
    if (given) given.current = element;
  }, [given]);
}

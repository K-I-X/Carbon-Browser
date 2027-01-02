// Choosing a colour or an icon, for a folder, a tab or a Space.
import { Icon, isIcon, openDialog, Answers, Key, type IconName } from "../controls";
import { COLOURS, colourOf } from "./act";
import { COLOURS as HEX } from "./colours";

const ICONS: IconName[] = ["folder", "star", "flag", "bookmark", "work", "school", "research", "book", "note", "calendar", "clock", "send", "code", "bug", "calculator", "level", "image", "film", "music", "camera", "game", "globe", "plane", "place", "sun", "leaf", "cup", "cart", "card", "heart", "user", "key", "lock", "grid", "bolt"];

interface Colour {
  value: string | null;
  onPick: (colour: string) => void;
  /** Spaces keep a colour of their own, folders the name of one of the theme's. */
  own?: boolean;
}
export const Colours = ({ value, onPick, own }: Colour) => (
  <div class="t-colours" role="radiogroup" aria-label="Colour">
    {COLOURS.map(([id, name]) => {
      const colour = own ? HEX[id] : id;
      return <button key={id} type="button" role="radio" aria-checked={value === colour} aria-label={name} data-tip={name} style={{ "--c": colourOf(colour) }} onClick={() => onPick(colour)} />;
    })}
  </div>
);

export const Icons = ({ value, onPick }: { value: string | null; onPick: (icon: IconName) => void }) => (
  <div class="t-icons" role="radiogroup" aria-label="Icon">
    {ICONS.filter(isIcon).map((name) => (
      <button key={name} type="button" role="radio" aria-checked={value === name} aria-label={name} onClick={() => onPick(name)}><Icon name={name} /></button>
    ))}
  </div>
);

/** `none`: what the key says that takes the chosen icon away again. */
export function askIcon(title: string, value: string | null, none: string, done: (icon: string | null) => void) {
  openDialog(title, (close) => (
    <>
      <Icons value={value} onPick={(icon) => (done(icon), close())} />
      <Answers>
        {value && <Key onClick={() => (done(null), close())}>{none}</Key>}
        <Key look="quiet" onClick={close}>Cancel</Key>
      </Answers>
    </>
  ));
}

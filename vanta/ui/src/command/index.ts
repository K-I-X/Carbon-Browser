// Ctrl+K and the one list of commands. Importing this is enough: it also does what the program's shortcuts ask for.
import { addCommands } from "./commands";
import "./own";
import "./feed";
import { toast } from "../controls";
import { forget } from "./learn";
import { openPalette } from "./Palette";

addCommands([
  { id: "command.open", icon: "command", run: () => openPalette() },
  { id: "command.forget", title: "Forget what Ctrl+K learnt", icon: "trash", words: "reset clear history used often", run: () => (forget(), void toast({ text: "Ctrl+K starts afresh", note: "What you use often comes first again as you use it.", icon: "check" })) },
]);
export { addCommands, type Ask, type Command, command, commands, line, type NewCommand, run, shortcuts } from "./commands";
export { addSource, type Entry, type Source } from "./sources";
export { openSettings } from "./own";
export { openPalette };

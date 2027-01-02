// Ctrl+K and the one list of commands. Importing this is enough: it also does what the program's shortcuts ask for.
import { addCommands } from "./commands";
import "./own";
import "./feed";
import { openPalette } from "./Palette";

addCommands([{ id: "command.open", icon: "command", run: () => openPalette() }]);
export { addCommands, type Ask, type Command, command, commands, line, type NewCommand, run, shortcuts } from "./commands";
export { addSource, type Entry, type Source } from "./sources";
export { forget } from "./learn";
export { openSettings } from "./own";
export { openPalette };

# How Carbon turns into VANTA

**Nothing of this is published until the owner says so.** Until then Carbon, its code and its releases stay as they are.

Every installed Carbon 1.x updates itself into VANTA. This is what that depends on. Carbon's side is already on people's
computers and can't be changed (`carbon/MainWindow.Updates.cs`), so VANTA has to fit it exactly.

## What Carbon does

Every two hours it reads `releases/latest` of this repository. When the tag is a plain version (`v2.0.0`) above its own, it
downloads the asset named exactly `Carbon-Setup-x64.exe` (under 300 MB, with GitHub's SHA-256), and runs it, either when the
person clicks Update or when Carbon closes:

    setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER  &  start "" "%LOCALAPPDATA%\Programs\Carbon\Carbon.exe"

The second half runs only after a click on Update.

## The repository's name decides whether this works

Installed Carbons for Windows only accept a download whose address starts with `https://github.com/K-I-X/Carbon-Browser/releases/download/`
(`DownloadUpdate`). GitHub writes the repository's present name into that address. The repository has been called `Vanta-Browser`
since 2 January 2027, so at the moment **no installed Carbon can update itself**: it still finds a newer version through GitHub's
redirect, shows Update, and then silently refuses the file. Found by comparing the code with GitHub's answer for v1.1.0.

Before the VANTA release, `K-I-X/Carbon-Browser` must answer with the release again. Either the repository gets its old name back
until the Carbons have changed over, or a second repository of that name carries the same release and installer. The owner decides.
The proof below must use the real address, not a copy of it.

VANTA's own updater must not repeat this: it asks `api.github.com/repositories/1471503151`, which stays the same when the name
changes, and checks the file by its signature and SHA-256, not by the repository's name in an address.

## So a VANTA release

- is numbered from **2.0.0**, tagged `v2.0.0`, and is the repository's latest release. Anything unfinished is a prerelease,
  which Carbon never sees.
- carries `VANTA-Setup.exe`, and the same file again as `Carbon-Setup-x64.exe`. Every later release does too, for as long as
  a Carbon may still be out there.
- replaces Carbon's own release workflow, so no Carbon can be published over it.

## The installer

One installer for new people and for Carbon's. It has Carbon's `AppId`, so Windows sees one program that changed its name and
Apps lists it once. It installs into `%LOCALAPPDATA%\Programs\VANTA`, with `UsePreviousAppDir=no`. When Carbon is there it:

- removes Carbon's program files and shortcuts, and leaves one small `Carbon.exe` in the old folder that starts VANTA with
  whatever it was given (`--link <address>`, an address, nothing). Carbon's updater starts that path, and so do pinned taskbar
  icons. `CarbonOpen.exe` becomes the same program.
- points Carbon's link types (`CarbonURL`, `CarbonHTML`) at VANTA and names them VANTA. Windows remembers a default browser by
  that type, so someone who made Carbon their default has VANTA as their default without being asked again. New installs
  register `VantaURL` and `VantaHTML`.
- moves "open when Windows starts" over if it was on.
- never touches `%LOCALAPPDATA%\Carbon`.

It must work silently with no window, with Carbon just closed, and when run twice.

## The person's things

VANTA's first start finds `%LOCALAPPDATA%\Carbon` and brings everything over before the first window, showing what it is doing.
It copies and never moves, so a failure loses nothing and a second try starts clean. Carbon's folder stays until the person
deletes it in Settings, which says how big it is.

| From Carbon | In VANTA |
|---|---|
| `WebView` (the engine's folder: sign-ins, cookies, site data, permissions, extensions), without its caches | the same engine folder, which is why VANTA's ordinary browsing profile must be called `Default` |
| `state.json`: tabs of every window, groups, pinned tabs, workspaces | tabs, folders, pinned tabs, Spaces |
| `state.json`: history, bookmarks, saved pages | history, bookmarks, reading list |
| `state.json`: preferences that VANTA has too | the matching settings |
| `logins.dpapi` (same Windows user can read it) | VANTA's passwords |
| chats, their files, API keys | VANTA Intelligence's conversations and keys |
| `Profiles\<id>` | profiles, each the same way |

First launch then greets them as someone who had Carbon: it says what came over, skips the import step, and keeps the choices
that are already made. Anything that could not be brought over is named, not skipped in silence.

## Proof

On real Windows, in CI: install the published Carbon 1.1.0, give it tabs, a bookmark, a password, a signed-in cookie, an
extension and the default-browser registration; let Carbon's own updater command run the new installer; then check that VANTA
starts by itself with every one of them, that the old path and the old link type open VANTA, that Apps lists it once, and that
uninstalling leaves no registration behind.

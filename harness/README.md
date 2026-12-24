# Harness

Scripts to run the original WriteNow in an emulator and operate it from the host.

| Script | Purpose |
|---|---|
| `wn` | `start` boots a fresh copy of the golden disk image in Basilisk II on a private Xvfb display, opens WriteNow 4.0.2 from the Finder and waits until it is in front (about 20 s); `stop`, `stop-all`, `status`. |
| `m` | Mouse, keyboard and screenshots through xdotool. `alt` is the Command key, `super` the Option key. `m hold` keeps a menu open for a screenshot without choosing anything; `m dragshot`, `m dragback` and `m draghold` photograph a drag before its release; `m lead` presses keys while Tab is held. |
| `disk` | Makes a copy of the golden disk image with more documents in WriteNow's own folder, which is where merging looks for a data document: `disk OUT FOLDER...`, then `WRITETHEN_DISK=OUT wn start`. |
| `getfile` | Copies a file out of the running Mac: reads a snapshot of the emulator's disk image with machfs. Use it after saving a document onto Macintosh HD. |
| `ab` | Minimal client for AgentBridge, a helper application inside the Mac that executes commands it finds in a shared folder. |
| `textx` | Finds the text lines in a screenshot and prints their left edge, for measuring indents. |
| `savedoc` | Saves the front document under a name and file type through Save As and copies it out with `getfile`. |
| `opendoc` | Opens a document with File > Open by keyboard only: `opendoc Unix:F4:control` (volume, folders, name). The shared volume opens slowly; it waits on the dialog's folder pop-up. |
| `mkdisk` | Makes a small Macintosh disk with files on it, each with a name and file type: `mkdisk IMAGE FILE[+RSRC][=NAME[:TYPE[:CREATOR]]]...`, where RSRC holds its resource fork. With `WRITETHEN_SECOND_DISK=IMAGE`, `wn start` gives it to the Mac as a second disk, "Work". |
| `printps` | Prints the front document to a PostScript file with LaserWriter 8 (Destination: File) and copies it out: `printps NAME OUT`. |
| `look` | Waits until a screen region turns dark or light, or a line of the screen reaches a position; scripts wait on the screen with it instead of on fixed pauses. |
| `highlight` | Prints where a screenshot is black, row by row: `highlight V7-lines` gives y and the first and last pixel of each run, for measuring a selection's highlight. |
| `testpict` | Writes the project's own four test pictures (PICT files) into a folder of the shared volume. |
| `fontmetrics` | Reads the System's fonts from a disk image and writes their widths (bitmap fonts, TrueType advances and hdmx tables) to `$WRITETHEN_LAB/metrics.txt` for the layout tests: `fontmetrics images/golden.dsk metrics.txt`. Lab data, never in this repository. |
| `basilisk-prefs.in` | Basilisk II settings template. |

## Requirements (host)

Linux with `basilisk2` (provides `BasiliskII-nojit`), `xvfb`, `xdotool`, ImageMagick and Python 3 with Pillow and machfs. Set:

- `WRITETHEN_LAB`: the private lab directory (see below).
- `WRITETHEN_PYTHON`: a Python with Pillow and machfs, if `python3` lacks them.
- Optional: `WRITETHEN_DISPLAY` (default `:77`), `WRITETHEN_BASILISK` (default `BasiliskII-nojit`).

## The lab (private, never in this repository)

```
$WRITETHEN_LAB/
  rom/Quadra-650.rom        Macintosh Quadra 650 ROM
  images/golden.dsk         System 7.5.5 with WriteNow 4.0.2 installed (read-only)
  shared/                   the Mac's "Unix" volume (Basilisk II extfs)
    AgentBridge-Basilisk/   AgentBridge application with inbox/, outbox/, assets/
  run/                      runtime state: run.dsk, prefs, pids
  shots/                    screenshots
  logs/
  docs/<experiment>/        documents the experiments saved, read by the core's lab tests
  metrics.txt               font widths from fontmetrics
```

### Building the golden image

1. Start from a System 7.5.5 hard disk image and a second disk image holding the WriteNow 4.0 installer (both parts), the 4.0.1 → 4.0.2 updater and AgentBridge.
2. Run the installer onto Macintosh HD. The 4.0 disks used here install 4.0.1, so the "4.0 → 4.0.2" updater refuses it and the "4.01 to 4.02" updater is the one that works. Save the result as "WriteNow 4.0.2" in the WriteNow 4.0 Folder.
3. Put AgentBridge in `shared/AgentBridge-Basilisk/` (data fork empty, resource fork in `.rsrc/AgentBridge`, Finder info in `.finf/AgentBridge`: type `APPL`).
4. Put an alias of AgentBridge in System Folder:Startup Items, and nothing else there (System 7.5.5 ships Stickies as a startup item: remove it).
5. In the Chooser, select LaserWriter 8 and let it switch AppleTalk to active (it asks for a restart; no printer needs to be found). Without a chosen printer, Page Setup and Print only show "That operation can't be completed". The LaserWriter 300/LS, which works without AppleTalk, is not usable: with it chosen WriteNow quit with "error of type 4" at random moments, at launch and on File > New.
   Then set Background Printing to Off in the Chooser and, in the Extensions Manager control panel, turn off Desktop Printer Extension, Desktop Printer Spooler and Desktop PrintMonitor (restart once). Printing to a file still ends in an alert that the document "can not be printed at the current time" because no printer is on the network; its default button, Print Later, writes the file (`printps` presses it). The two changes before that were made while looking for a way past the alert; whether Print Later also writes the file without them has not been tried.
6. Close all Finder windows, empty the Trash and shut down from the Special menu. Copy the disk image to `images/golden.dsk`. `wn finder` boots a copy without opening WriteNow, for such maintenance: shut it down from the Special menu and copy `run/run.dsk`.

After a crash, WriteNow leaves files such as Untitled-1 and Clipboard-1 in the System Folder: never make a golden image from such a run without removing them.

WriteNow is not a startup item: `wn start` opens it from the Finder once AgentBridge reports the Mac is up (with the LaserWriter 300/LS chosen it quit at boot every time; the Finder route has stayed).

## Pitfalls

- Never use Basilisk II's JIT build (`BasiliskII-jit`). With it WriteNow 4.0.2 went wrong in tables, always in the same way: Add Rows with one row chosen added three or more, Cut lost a cell, and joining cells did nothing, damaged the table or crashed WriteNow. The same scripts on `BasiliskII-nojit` gave one row, a whole table and joined cells (T3c addrow, T4h click2add and pairadd, T5 cellcut, T10 and T13 pair, 2026-12-23). Table records got values that WriteNow never writes. Every experiment before that date ran with the JIT; all of them have been run again without it, and outside tables nothing had come out differently but for a few lost keys.
- System 7 menus open only while the button is held: use `m menu`, not `m click`.
- Pause between moving the pointer and pressing the button. A press that arrives before the move lands on the old position; this once dragged the Startup Items folder onto the desktop.
- `wn stop` waits until the emulator has exited. Otherwise the dying instance keeps writing AgentBridge's heartbeat and the next start believes WriteNow is already up.
- Without `DBUS_SESSION_BUS_ADDRESS=disabled:`, SDL starts a desktop portal process on the private display.
- WriteNow cannot save onto the shared "Unix" volume: it reports "A nonexistent file path was specified". Save onto Macintosh HD and copy the file out with `getfile`.
- For the same reason WriteNow cannot open a WriteNow 2.2 document from the shared volume: it writes the converted document beside it. Put such files on a disk made with `mkdisk`.
- Documents opened from the shared volume were gone from it after they were closed or saved elsewhere (T3e, P1). Until 24 December 2026 WriteThen marked its files as ones that nobody had saved, and WriteNow deletes those (spec/file-format.md, MG5). The experiments still copy a file in afresh before each run.
- `getfile --tree` reads the disk while the Mac has it open, and may list a file that has just been deleted. Whether a file is there, an Open dialog tells.
- At startup the Mac says now and then that the original of the alias of AgentBridge could not be found; `wn start` then opens AgentBridge itself after 40 seconds.
- After a document was opened from the shared volume, the Print dialog's file dialog starts there, and the PostScript file lands on the shared volume (`printps` looks there too).
- `m discard` (or `m closeany`) closes the window and presses Don't Save if WriteNow asks; it waits until it has seen the "Save changes?" dialog or the desktop, so that no click lands on the desktop and brings the Finder to the front.
- AgentBridge 1.0.1 does not implement `retrieve_file`, `open_document` or launching by creator, and `launch_app` with a path reports success but starts nothing here.
- In Standard File dialogs the file list has the keyboard focus after you change folders. `savedoc` clicks into the name field and erases it instead of pressing Tab, which raced with the focus change.
- Wait on the screen, not on fixed pauses. Typing right after File > New lost the first seven characters once (`m new` waits for the empty window); a menu released before WriteNow had drawn it chose nothing (`m menu` waits for the item's highlight); the first Save As after a boot is slow (`savedoc` waits for the dialog and each folder change).
- Each keyboard, mouse and editing experiment also writes `<variant>.log` next to the saved text: the actions `m` made, one per line (set `M_LOG`). The core's `session` tests replay those logs and compare with the text WriteNow saved. With `WRITETHEN_DRYRUN=1`, `m`, `wn` and `savedoc` do nothing but log, so an experiment's logs can be written again without the emulator (as long as it only uses `m` for input).
- Long typed texts sometimes lost a few keys in the middle (twice in about 150 runs); `m type` types in pieces of 16 characters with a short pause between them. It happened much more often with 16 emulators at once whose disk images were on the same busy disk (12 of 156 runs): keep `$WRITETHEN_LAB/run` in memory (/dev/shm) then. Check the saved text before trusting a variant that typed a lot.
- Basilisk II now and then dies early in the boot, once with two segfaults in a row; `wn start` tries up to three times.
- WriteNow keeps the clipboard to itself: AgentBridge's `get_clipboard` returns nothing, even after switching to the Finder.

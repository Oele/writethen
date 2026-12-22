# Harness

Scripts to run the original WriteNow in an emulator and operate it from the host.

| Script | Purpose |
|---|---|
| `wn` | `start` boots a fresh copy of the golden disk image in Basilisk II on a private Xvfb display, opens WriteNow 4.0.2 from the Finder and waits until it is in front (about 20 s); `stop`, `stop-all`, `status`. |
| `m` | Mouse, keyboard and screenshots through xdotool. `alt` is the Command key, `super` the Option key. `m hold` keeps a menu open for a screenshot without choosing anything. |
| `getfile` | Copies a file out of the running Mac: reads a snapshot of the emulator's disk image with machfs. Use it after saving a document onto Macintosh HD. |
| `ab` | Minimal client for AgentBridge, a helper application inside the Mac that executes commands it finds in a shared folder. |
| `textx` | Finds the text lines in a screenshot and prints their left edge, for measuring indents. |
| `basilisk-prefs.in` | Basilisk II settings template. |

## Requirements (host)

Linux with `basilisk2` (provides `BasiliskII-jit`), `xvfb`, `xdotool`, ImageMagick and Python 3 with Pillow and machfs. Set:

- `WRITETHEN_LAB`: the private lab directory (see below).
- `WRITETHEN_PYTHON`: a Python with Pillow and machfs, if `python3` lacks them.
- Optional: `WRITETHEN_DISPLAY` (default `:77`), `WRITETHEN_BASILISK` (default `BasiliskII-jit`).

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
```

### Building the golden image

1. Start from a System 7.5.5 hard disk image and a second disk image holding the WriteNow 4.0 installer (both parts), the 4.0.1 → 4.0.2 updater and AgentBridge.
2. Run the installer onto Macintosh HD. The 4.0 disks used here install 4.0.1, so the "4.0 → 4.0.2" updater refuses it and the "4.01 to 4.02" updater is the one that works. Save the result as "WriteNow 4.0.2" in the WriteNow 4.0 Folder.
3. Put AgentBridge in `shared/AgentBridge-Basilisk/` (data fork empty, resource fork in `.rsrc/AgentBridge`, Finder info in `.finf/AgentBridge`: type `APPL`).
4. Put an alias of AgentBridge in System Folder:Startup Items, and nothing else there (System 7.5.5 ships Stickies as a startup item: remove it).
5. In the Chooser, select the LaserWriter 300/LS on the printer port, with AppleTalk inactive. Without a chosen printer, Page Setup and Print only show "That operation can't be completed". LaserWriter 8 needs AppleTalk, which the lab does not have. Choosing the printer also puts a desktop printer icon on the desktop.
6. Close all Finder windows, empty the Trash and shut down from the Special menu. Copy the disk image to `images/golden.dsk`.

WriteNow is not a startup item: launched at boot next to the desktop printer, it quit with "error of type 4" every time. `wn start` opens it from the Finder instead, once AgentBridge reports the Mac is up.

## Pitfalls

- System 7 menus open only while the button is held: use `m menu`, not `m click`.
- Pause between moving the pointer and pressing the button. A press that arrives before the move lands on the old position; this once dragged the Startup Items folder onto the desktop.
- `wn stop` waits until the emulator has exited. Otherwise the dying instance keeps writing AgentBridge's heartbeat and the next start believes WriteNow is already up.
- Without `DBUS_SESSION_BUS_ADDRESS=disabled:`, SDL starts a desktop portal process on the private display.
- WriteNow cannot save onto the shared "Unix" volume: it reports "A nonexistent file path was specified". Save onto Macintosh HD and copy the file out with `getfile`.
- AgentBridge 1.0.1 does not implement `retrieve_file`, `open_document` or launching by creator, and `launch_app` with a path reports success but starts nothing here.
- In Standard File dialogs the file list has the keyboard focus after you change folders; press Tab before typing a file name.
- WriteNow keeps the clipboard to itself: AgentBridge's `get_clipboard` returns nothing, even after switching to the Finder.

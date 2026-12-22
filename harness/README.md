# Harness

Scripts to run the original WriteNow in an emulator and operate it from the host.

| Script | Purpose |
|---|---|
| `wn` | `start` boots a fresh copy of the golden disk image in Basilisk II on a private Xvfb display and waits until WriteNow is in front; `stop`, `stop-all`, `status`. |
| `m` | Mouse, keyboard and screenshots through xdotool. `alt` is the Command key. |
| `ab` | Minimal client for AgentBridge, a helper application inside the Mac that executes commands it finds in a shared folder. |
| `textx` | Finds the text lines in a screenshot and prints their left edge, for measuring indents. |
| `basilisk-prefs.in` | Basilisk II settings template. |

## Requirements (host)

Linux with `basilisk2` (provides `BasiliskII-jit`), `xvfb`, `xdotool`, ImageMagick and Python 3 with Pillow. Set:

- `WRITETHEN_LAB`: the private lab directory (see below).
- `WRITETHEN_PYTHON`: a Python with Pillow, if `python3` lacks it.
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
4. Put aliases of AgentBridge and WriteNow 4.0.2 in System Folder:Startup Items, close all Finder windows, and shut down from the Special menu. Copy the disk image to `images/golden.dsk`.

## Pitfalls

- System 7 menus open only while the button is held: use `m menu`, not `m click`.
- Pause between moving the pointer and pressing the button. A press that arrives before the move lands on the old position; this once dragged the Startup Items folder onto the desktop.
- `wn stop` waits until the emulator has exited. Otherwise the dying instance keeps writing AgentBridge's heartbeat and the next start believes WriteNow is already up.
- Without `DBUS_SESSION_BUS_ADDRESS=disabled:`, SDL starts a desktop portal process on the private display.
- WriteNow keeps the clipboard to itself: AgentBridge's `get_clipboard` returns nothing, even after switching to the Finder.

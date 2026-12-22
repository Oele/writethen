# Plan

The plan grows with the project. It starts small: one agent, one experiment at a time, more help only where it clearly saves time.

## Phase 0: foundation (in progress)

- [x] Repository, license (Apache-2.0), ground rules.
- [x] Private lab: Basilisk II with a Quadra 650 ROM, System 7.5.5 and WriteNow 4.0.2 (installed from the 4.0 disks plus the 4.0.1 → 4.0.2 updater), booting straight into an untitled document in about 10 seconds from a fresh copy of a golden disk image.
- [x] Host-side control: mouse, keyboard and screenshots through xdotool on a private Xvfb display; AgentBridge inside the Mac for launching and switching applications.
- [x] First verified behaviour: ruler drags with Shift and Command ([spec/ruler.md](../spec/ruler.md), experiment R1).
- [ ] Getting saved documents out of the Mac through the shared folder, to read text and formatting precisely instead of from pixels.

## Phase 1: inventory and specification

- Every menu, command, keyboard shortcut and dialog, with what it does.
- Behaviour per area: typing and selection, keyboard navigation, ruler and paragraph formatting, character formatting, styles, undo, find and replace, views (document, page, header, footer, footnote), pagination, columns, footnotes, headers and footers, tables, graphics, spelling, printing.
- The file format, from documents that differ in one property at a time, checked against libmwaw.
- Each statement in the spec links to an experiment that can be run again.

## Phase 2: core (Rust, no GUI)

- Document model, editing commands, selection, undo, our own layout engine (line breaking, pagination, columns, footnotes), reading and writing WriteNow files, RTF.
- A scenario format shared by both sides: a sequence of user actions and the expected observation. Scenarios run headless against the core and, through the harness, against the original.

## Phase 3: macOS application

- A native AppKit shell (Swift) around the Rust core: real Mac menu bar, document windows, open and save, printing. The document view and ruler are drawn by WriteThen itself.
- Milestone: write a letter, format it, save it as a WriteNow file and print it.

## Phase 4: fidelity, then other platforms

- Close the gaps until the scenarios pass.
- Web (WebAssembly) is cheap once the core exists; Linux next; Windows last. Whether a cross-platform toolkit fits better for those is decided when we get there.

## Open questions

- Fonts: WriteNow documents name classic Mac fonts (Geneva, New York, Times, ...). Comparing line breaks exactly needs their metrics; which free fonts to ship is open.
- Look: modern macOS, or a freshly drawn classic style. To be decided in phase 3.

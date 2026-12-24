# Plan

The plan grows with the project. It starts small: one agent, one experiment at a time, more help only where it clearly saves time.

## Phase 0: foundation (in progress)

- [x] Repository, license (Apache-2.0), ground rules.
- [x] Private lab: Basilisk II with a Quadra 650 ROM, System 7.5.5 and WriteNow 4.0.2 (installed from the 4.0 disks plus the 4.0.1 → 4.0.2 updater), booting straight into an untitled document in about 10 seconds from a fresh copy of a golden disk image.
- [x] Host-side control: mouse, keyboard and screenshots through xdotool on a private Xvfb display; AgentBridge inside the Mac for launching and switching applications.
- [x] First verified behaviour: ruler drags with Shift and Command ([spec/ruler.md](../spec/ruler.md), experiment R1).
- [x] Getting saved documents out of the Mac, to read text and formatting precisely instead of from pixels. WriteNow cannot save onto the shared folder, so `harness/getfile` reads them from a snapshot of the Mac's disk image; `harness/savedoc` saves in any of WriteNow's seven file types.
- [x] A printer in the golden image (LaserWriter 8), so Page Setup and Print work.

## Phase 1: inventory and specification (in progress)

- [x] Every menu, item and keyboard shortcut ([spec/menus.md](../spec/menus.md), experiment I1).
- [x] Every dialog and helper window, with its controls and defaults ([spec/dialogs.md](../spec/dialogs.md), experiment D1).
- [x] The file format's container, character and paragraph formatting, breaks, headers, footers, footnotes, fields and the default style sheet ([spec/file-format.md](../spec/file-format.md), experiments F1 to F3).
- [x] Moving and selecting with the keyboard ([spec/keyboard.md](../spec/keyboard.md), experiments K1 to K3). K6: Return, Tab and Delete with Shift or Option held.
- [x] Clicking, double and triple clicks, Shift-click and dragging ([spec/mouse.md](../spec/mouse.md), experiments M1 to M3).
- [x] Line breaking on screen ([spec/layout.md](../spec/layout.md), experiments L1 to L3, L7, L11 to L17): widths from bitmap and TrueType screen fonts, synthesized styles, soft hyphens, dashes, tabs of every kind, alignment. Tabs with a leader (LD1, LD2): typed, read and written, drawn and printed.
- [x] Line heights and baselines for flexible and fixed spacing and mixed fonts (L4 to L6), alignment, and centre, right and decimal tabs (L7).
- [x] Typing formats, paragraph splits and joins, Undo and Redo ([spec/editing.md](../spec/editing.md), E1 and E2; which commands are steps, what ends one, the clipboard after Undo Copy, US1 to US4: the session replays 142 logs).
- [x] Page Setup settings and the rest of the root block, what WriteNow checks when it opens a file (F4, F5).
- [x] Page Setup in the layout (P17, [spec/printing.md](../spec/printing.md)): paper, orientation, binding margins, columns, fixed header and footer heights, read, written, shown and printed. Fractional Widths lays text out with its own widths ([spec/layout.md](../spec/layout.md)).
- [x] Find/Replace and Find Again ([spec/find.md](../spec/find.md), S1, S2): the core's session replays all 45 logs, through tables' cells and footnotes too.
- [x] Printing to PostScript (P2, [spec/printing.md](../spec/printing.md)): lines on paper are the screen's lines; the core's layout matches all four printouts.
- [x] Pagination of plain text (P1, P3, [spec/printing.md](../spec/printing.md)): page breaks on a fixed 631-point grid, each page centred on the paper; the core's `paginate` reproduces all 31 printouts. P4: the grid is the paper less header, footer and 31 points, centred between header and footer (36 printouts). P5: mixed line heights fit; a page break restarts the grid (41 printouts). P6: headers, footers and page numbers on paper; the core's `print` module composes pages and matches P6 line by line. P7: footnotes take their height from the page and the grid after it; a note that does not fit goes to the next page; the core prints all 15 P6 and P7 printouts line by line. P8: other paper, 75 % and landscape follow the same rule in page units (47 printouts); `wt_print_json` gives shells the printed pages. P9: the 31 points are the Page Wrap Factor (24) and 7. P10: notes too long for their page split line by line. A new footer's record-less paragraphs follow Footer Style. P11: the factor is the root tail's 0x134.
- [x] Pages in the document window (V1, [spec/screen.md](../spec/screen.md)): pages as tall as the paper with a 10-pixel band between them, each page's window of the column shown from the header and the Page Wrap Factor below its top. The core's `screen` module gives the view its pages; the session maps clicks through it. P12, P13: columns, on paper and on screen; a page's shorter columns are spread to its tallest. V2–V2d: headers, footers and footnotes on the pages in the window, and the Header/Footer and Footnote views. V3, V4: editing in those views (Insert New Header, Footer and Footnote, arrows across stories, deleting markers, headers growing), replayed by the core. V5, V8, V9: Print Preview, its views, spreads, scrolling and three tools (`preview`). V6: headers and footers for odd or even pages, in the file, on paper and on the bar's check boxes. P14: Starting Page Number, the footnotes' Starting Number and Auto-Number Footnotes. ST1-ST3: paragraph styles (the style sheet in the model, read and written byte for byte; choosing a style; New…; the submenu's tree order; the style pop-ups). CS1: character styles. C1, C1b: clicks above the text. ES1-ES4: Edit/Delete Style… (deleting a style, editing one with the menus and the ruler, styles based on another following it, the Affects boxes and their mask bits; unused style numbers; 26 documents written back byte for byte). MK1: Show Markers (icons, 11 pixels each) and the Format menu's Page Break, Column Break, Insert Page #, Insert Soft Hyphen and Insert Date/Time… (with a clock the shell sets). MK2: breaks show no icon, a page number in Header/Footer View is always an icon, Keep on Same Page (paragraph flag, its own blocks in the file). MK3: Show Invisibles (spaces, tabs, paragraph ends, matched to the pixel) and the header on the page with markers shown; Home scrolls to the top. P15: kept runs start a new page when they do not fit (keeplong's last page open). P16: date and time fields print the time of printing. ST4 (with ST4a-c): Remove, Add to Style, ⌘ keys, Next paragraph use and Import Styles…, replayed and matched. ST5: new styles based on another. Tables: the core reads and writes them (byte for byte for simple tables), makes new ones as Insert Table does, and draws and prints them where WriteNow does; the session inserts them, types in cells, moves with Tab and ⇧Tab, chooses cells by clicks and drags (drawn inverted where WriteNow draws them), and runs the palette's tools: adding and removing rows and columns, cutting cells into two, fills, the alerts, the whole-table state of a table just inserted, and the Borders dialog with its line styles, on screen as WriteNow draws them; 88 logs replay to WriteNow's tables. WriteNow opens tables WriteThen made (T3e). Next: the macOS shell.
- [x] Counting words ([spec/count.md](../spec/count.md), N1: all 28 dialogs). Checking spelling ([spec/spelling.md](../spec/spelling.md), SP1 to SP3), with a free word list ([words/](../words/)).
- [x] Merging a letter with a data document, and Merge Helper ([spec/merge.md](../spec/merge.md), MG1 to MG4): the core makes the same letters as WriteNow in all of MG1 to MG3, and both shells have the dialogs.
- [x] The clipboard (E9, E10): words with their spaces, paragraphs with their rulers and styles, to other documents and programs as text and RTF. The session replays all 48 logs.
- [x] Font, Size and Style menus, Copy/Paste Ruler and Font-Size-Style, Change Case (E3, E4): the session replays all 32 logs. E6: a format given at an insertion point stays there, also in an empty line (23 logs).
- [x] Paragraph and character styles ([spec/editing.md](../spec/editing.md), [spec/dialogs.md](../spec/dialogs.md); ST1 to ST10, CS1, ES1 to ES4): applying, making, editing, deleting, importing, the Affects boxes, transparent character styles, the definition in words, the keys that work while a style's dialog is open (D2), the pop-ups at the bottom of the window (ST11). The session replays all their logs, and ST9's seven with a table.
- [x] Typing, cutting, pasting and Undo over text with footnotes and headers, footnotes in table cells (E5: the session replays all 12 logs).
- [x] Tables ([spec/tables.md](../spec/tables.md), T1 to T15, measured again without the emulator's JIT): the file format, new tables in the eight formats, cells on screen and on paper, choosing cells, all nine tools of the palette, the rows' heights, the Borders dialog and the line styles, Tab and arrows between cells, and every command on several cells: 239 of 239 logs replay to the tables WriteNow saved.
- [x] Pictures, horizontal lines, raised and lowered text, Keep on Same Page while typing ([spec/pictures.md](../spec/pictures.md), G1 to G3, H1, H2, L8 to L10, MK4 to MK6): inserting, choosing and resizing, on screen, on paper and in the file. The session replays all 96 logs; WriteNow opens and prints what WriteThen writes (F7). Still to do: other graphic formats.
- [x] Inserting documents and text files ([spec/editing.md](../spec/editing.md), I1): the session replays all 41 logs to the same text, formats, styles, notes and headers.
- [x] The ruler ([spec/ruler.md](../spec/ruler.md), R1, R2): markers, tabs, snapping, line spacing, Undo; all 22 logs of R2 replay. Several paragraphs with rulers of their own (R3), the spacing buttons held down (R4), centimetres and Ruler Reduction (D3).
- [x] Scrolling ([spec/screen.md](../spec/screen.md), [spec/keyboard.md](../spec/keyboard.md), K4, K5): how far keys, clicks and typing move the window, ⌘↑ and ⌘↓ in a long document, Go to Page… and Go to Selection. The session shows every line of the 283 pictures where WriteNow drew it.
- [x] Saving as text and RTF ([spec/export.md](../spec/export.md), X1, X2): the core gives the same text as WriteNow, and Save As… in both shells saves a copy, as WriteNow does.
- [x] Opening RTF ([spec/import.md](../spec/import.md), RT1 to RT3): the core reads (`core/src/rtf_read.rs`) all 61 files as WriteNow does, but for what WriteNow loses. Both shells open, insert and paste it. What WriteThen writes as RTF comes back the same: every document in the lab, and 25,000 made-up ones. 24,000 damaged files, no panic.
- [x] Opening MacWrite documents ([spec/macwrite.md](../spec/macwrite.md), MW2, MW3), from Apple's description of the format: the core reads (`core/src/macwrite.rs`) the files made by hand (43) as WriteNow does, but for what WriteNow loses, and 247 documents of the 1980s. What it reads comes back from a WriteNow document. 180,000 damaged files, no panic.
- [ ] Saving as MacWrite (MW1).
- [ ] Other word processors' own formats: see the list of types in [spec/import.md](../spec/import.md).
- [x] Documents of WriteNow 2.2 and older ([spec/file-format-2.md](../spec/file-format-2.md), O1 to O5): both shells open them and save as WriteNow 2.2. The core (`core/src/wn2.rs`) reads what WriteNow 4 made of 132 such files as WriteNow does, 18 of them written by WriteNow 1 or 2 themselves and 6 by WriteNow 3; 2.2 files it writes open in WriteNow with the same content.
- What each command does.
- Behaviour per area: typing and selection, keyboard navigation, ruler and paragraph formatting, character formatting, styles, undo, find and replace, views (document, page, header, footer, footnote), pagination, columns, footnotes, headers and footers, tables, graphics, spelling, printing.
- The file format, from documents that differ in one property at a time, checked against libmwaw.
- Each statement in the spec links to an experiment that can be run again.

## Phase 2: core (Rust, no GUI) (started alongside phase 1)

- [x] Workspace and `writethen-core` crate: lengths, character and paragraph formats with WriteNow's defaults, a paragraph-list document model with runs, and the ruler's three drag rules (R1).
- [x] Reading WriteNow files: the main text with character and paragraph formatting (`core/src/wn.rs`), tested against the F1 to F3 corpora in the lab and cross-checked with libmwaw. Writing RTF. Damaged files are refused or read as far as they go: 1.5 million documents with bytes changed or cut short (`core/examples/wndamage.rs`), no panic. Random editing sessions, saved, opened again, undone and redone as they go (`core/examples/wnmonkey.rs`): 3,200 of 300 steps without a difference.
- [x] Line breaking with screen font widths (`core/src/layout.rs`): the same lines as WriteNow in all 37 L1 to L3 documents, and the same places on paper for all 3395 printed lines of L17.
- [x] Keyboard movement, selection and deletion (`core/src/navigate.rs`): replaying the keys of all 46 K1 and K2 variants gives WriteNow's text.
- [x] Mouse selection (`core/src/navigate.rs`): replaying all 31 M1 variants gives WriteNow's text. Line heights match the heights recorded in all 37 L1 to L3 documents.

- Document model, editing commands, selection, undo, our own layout engine (line breaking, pagination, columns, footnotes), reading and writing WriteNow files, RTF.
- [x] A scenario format shared by both sides: the harness logs the actions of every keyboard, mouse and editing experiment, and the core's `Session` replays the logs and compares with the text WriteNow saved (122 logs of K1 to K3, M1 and M2 so far).
- [x] Alignment of lines (centred, right, justified), from F2's and L2's screenshots.
- [x] Writing WriteNow files (`core/src/wn_write.rs`), including page and column breaks, footnotes, headers and footers. WriteNow opens what it writes (F6) and saves it back unchanged; every lab document survives reading, writing and reading again.

- [x] What a shell draws (`core/src/view.rs`: lines, pieces of text, highlight, insertion point) and a C interface for the shells (`ffi/`, header in `ffi/include/writethen.h`): sessions on new or opened documents, typing, keys, clicks, the view as JSON, saving. The shell measures text with its own fonts through callbacks. Checked from C on Linux.

## Phase 3: macOS application

- A native AppKit shell (Swift) around the Rust core: real Mac menu bar, document windows, open and save, printing. The document view and ruler are drawn by WriteThen itself.
- [ ] The application in `mac/`: document windows, the ruler, WriteNow's menus and keys, opening, saving, printing. It is built on GitHub's Macs, where it tries itself out (`WriteThen --selftest`) and leaves pictures.
- Milestone: write a letter, format it, save it as a WriteNow file and print it.

## Phase 4: fidelity, then other platforms

- Close the gaps until the scenarios pass.
- [x] A document opens where its window was when it was saved, with what was selected and in the view it had, as in WriteNow ([spec/screen.md](../spec/screen.md), "Where a document opens"). The window's own size and place on the screen are the platform's.
- [ ] Web (WebAssembly), started early because it is a quick way to try the core with a real mouse and keyboard: `web/` builds the core and a page around it, with menus, styles, tables and their palette, pictures and horizontal lines, the ruler, opening and saving. Find/Replace, Page Setup, Print Preview, printing and the style dialogs work too. Insert Document/Graphic… and Open… take RTF and text files too, and a file can be dropped on the window. Checking spelling too.
- [x] The web page can be installed as an application and works without a network, which gives Linux and Windows a WriteThen now.
- [x] An application for Linux (`desktop/`): the web page in windows of its own, in Rust with GTK 3 and WebKitGTK, so that both stay equal. `web/page/host.js` is all the page knows of it. It tries itself out as the Mac application does (`writethen --selftest`), under X11 and Wayland, and is a package for Debian, Ubuntu and what is made from them.
- One file for other distributions; the program has to be seen working in it first.
- An application for Windows. The page and `host.js` can stay as they are, and so can the parts of `desktop/` that know no GTK: files, what is kept, and what the page may ask.

## Open questions

- Fonts: WriteNow documents name classic Mac fonts (Geneva, New York, Times, ...). Comparing line breaks exactly needs their metrics; which free fonts to ship is open.
- [x] Look: decided 2026-12-23. A setting *Appearance* offers *Modern*, the default, and *Classic*, freshly drawn, with letters of its own (`font/`). The web page has it in `web/page/classic.css`, the Mac application in `Look.swift` and `Classic.swift`.

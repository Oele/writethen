# Saving, going back, text and RTF

What WriteNow 4.0.2 writes when File ▸ Save As… is set to Text, Text with line breaks or RTF (Microsoft). WriteNow 2.2 and MacWrite have pages of their own ([file-format-2.md](file-format-2.md), [macwrite.md](macwrite.md)). Experiment X1 (ten documents, each once) made a document with a table, a date and a time, a horizontal line, a page number, page and column breaks, soft hyphens and typed quotation marks, and saved it in each format. The plain documents of E1 and F1 to F3 were saved as RTF before (spec/editing.md, spec/file-format.md).

## A copy

Experiment X2 (six variants, once each but for MacWrite) typed "Bold and plain" with a bold first word, saved it in one of the formats, typed " more" and pressed ⌘S.

- Saved as WriteNow, the window takes the file's name, Save in the File menu is off until something changes, and ⌘S writes the file without a question. Revert to Saved now reads Revert to Backup.
- Saved as Text, Text with line breaks, RTF or MacWrite (which was tried later, twice), only a copy is written. The window is still called Untitled-1, Save stays on, and ⌘S brings the Save As dialog with "Untitled-1" and WriteNow chosen. Nothing warned that the bold is lost in the text. WriteThen does not either; it tells when characters became question marks ([macwrite.md](macwrite.md), [file-format-2.md](file-format-2.md)), which happens in none of these but MacWrite: its text is UTF-8 and its RTF has every character by its number.
- Saving a document as Text under the name it already has is refused: *That document is currently in use. Save with a different name.*

## Revert to Saved and Revert to Backup

One item of the File menu. Experiment B1 (seventeen variants, once each) typed "One " in a new document, saved it, typed "Two ", pressed ⌘S, and so on.

- While the document has changes it reads *Revert to Saved* and goes back to the document as it was saved last (dirty). Without changes it reads *Revert to Backup* and goes back to the document as it was saved the time before: "One " after "One Two " was saved (twice), the empty document it began as after its first save (once). A document that was never saved goes back to the empty one it began as, and ⌘Z brings back what was typed; the item is off before anything is typed, and again after it was used (unsaved, never).
- WriteNow asks nothing. The insertion point comes back where it was when that document was saved, and the step is *Undo Revert*: ⌘Z brings back what was there, changes included, and ⌘Z again goes back once more (undobackup, undosaved). In Header/Footer View it stays in that view (header), and Page Setup goes back and forth with the text (undosetup).
- Revert to Backup is a save at once: the file on the disk holds the older document, Save is off, the item reads Revert to Saved and is off too, and closing the window asks nothing (twice, closed). Undo puts the newer one back in the file as well (undobackup). Saving something else after it makes the older document the backup (resave).
- There is one backup, not a row of them: after three saves the first is gone (thrice). It is no file of its own: the document's file holds it (spec/file-format.md, "The root"), so it is still there when the document is closed and opened again (opened), and after Save As under another name it is the document as it was saved last under the old one (saveas).

Experiment B2 used the item in documents that were made of something else and never saved: opened, "New " typed, the item, ⌘Z twice, the item again, ⌘Z; and with the item used at once, and with the window closed. Each variant ran twice, each time after a fresh boot, and both runs were the same.

- An RTF file, a MacWrite document and one of WriteNow 2.2 go back to the text as it was imported, not to an empty document, and WriteNow asks nothing (rtf, macwrite, old). ⌘Z brings back what was typed.
- There the item is on before anything is typed, as the document counts as changed. Once it was used, it reads *Revert to Backup*, and with that used too it is off (also rtf-early, macwrite-early, old-early). The text is the imported one each time, as WriteNow had written that beside the file, "source (WN4)". After the first of the two, closing the window asks nothing (rtf-close).
- The words of a text file, and the letters of a merge, are put in a new document as if they had been typed there; the text file's is called "source (WN4)" too. The item is on at once and goes back to the empty document; it is off then, and closing asks nothing, though it does before (text, merge, text-early, merge-early, text-close, merge-close). ⌘Z brings back all of the text, with what was typed in it.
- That empty document is a new one also after a merge: it has one column where the letter had two (mergecolumns).

WriteThen does the same with three differences. After Revert to Backup the document is a changed one, and the newer stays in the file until it is saved: Revert to Saved brings it back also when Undo no longer can. And WriteThen writes no backup in its files, as nobody who sends one would expect the text they took out to be still in it; it has one as long as the document is open, and it finds the backup in a file of WriteNow. As it writes nothing beside a file that it imports, a document made of one counts as changed until it is saved, and the item is off there while the text is as it was imported.

## Save As Default Document

Experiment DD1 (ten variants, once each) made a document, chose the command and then New.

- It asks *Replace existing WriteNow Default Document with "Untitled-1"?* with the buttons Cancel (Return) and Replace, also when there is none yet. After Cancel a new document is what it was before (cancel).
- After Replace a new document has everything the default one had: its text with its formats (text), its styles with their keys (styles), Page Setup (setup), and the selection, so that typing goes on where it stood (text, ruler) or replaces what was selected (where). It is called Untitled-1 and belongs to no file. The window WriteNow opens with has it too, also after the Mac was started again (restart).
- The document it was made of stays as it was: a saved one keeps its name, its changes stay unsaved, and Save stays on (saved).
- The default document is a WriteNow document of its own, *WriteNow Default Document* beside the preferences in the System Folder; that file was the only new one on the disk, apart from its alias in the Apple menu (text). The disk the experiments start from has none, so without it a new document is WriteNow's own. No command that brings that back was found: a default made of a document emptied by hand comes nearest (again).

WriteThen keeps it with its own files on the Mac and in the browser on the web. Its question has a third button once there is a default document, Restore Original, for new documents as WriteThen makes them.

## Text

- The text is in Mac OS Roman, paragraphs ended by a carriage return, with none after the last.
- An empty paragraph is an empty line; so is a horizontal line.
- Page and column breaks end the paragraph and leave nothing else.
- A table comes where it stands in the text: the cells of a row are separated by tabs, rows by a carriage return, and so are the paragraphs within a cell (`above`, `A1⇥B1`, `A2⇥B2`, `b2`, `below`).
- A date inserted as Fixed Text is text. A date or time that updates and a page number are left out: "On Wed, Dec 23, 2026 and ." and "Page ".
- Only the main text is written: footnotes, headers and footers are left out, and so are the footnotes' markers (`notes`, `header`). Saved while Footnote View shows a note, the file holds that note and nothing of the main text (`view`).
- A tab with a leader is left out, tab and all: "one……two" is "onetwo" (LD1 asText and asBreaks, once each; the clipboard's text was empty for such a tab alone). WriteThen writes a tab there.
- Soft hyphens are left out. Curly quotation marks, dashes and the non-breaking space are the characters they are.

## Text with line breaks

The same, with a carriage return after every line as well. A line keeps the space it was broken after. A line broken at a soft hyphen ends without the hyphen it shows ("supercali", "fragilistic").

## RTF

- The file is `\rtf0\mac`, with fonts, colours and the styles in a style sheet.
- A page break is `\page`, a column break `\column`, a soft hyphen `\-`, an updating time `\time`, a page number `\chpgn`.
- A table is not kept as one: its cells come as paragraphs of their own, with stray `\chdate`, `\time` and `\chpgn` codes before them.
- A horizontal line is a picture, `\pict\macpict`.
- A tab with a leader is a plain `\tab` (LD1 asRtf, once).
- `\deftab31680` says that there are no tab stops but the paragraph's own.

WriteThen writes the same text. The core gives it as Unicode with line feeds, for the shell to save as UTF-8, since nothing today expects Mac OS Roman.

Its RTF (`core/src/rtf.rs`) is written for the programs of today, and so that WriteThen reads back what it wrote ([import.md](import.md)). It differs on purpose where WriteNow loses something:

- Tables are RTF tables, with their place, widths, borders, merged cells and fills.
- Letters are `\ansi` with `\uN` for what that lacks.
- The space between paragraphs, which WriteNow does not have, is `\sb`, `\sa` and `\contextualspace`, in a document that has any. RTF has none for a table: that above and below it goes to the paragraphs beside it, if they do not have more.
- The styles are in the style sheet with their formats, what they are based on and which comes next, the character styles among them.
- A leader is in the tab stop that the tab goes to: RTF has it there, WriteNow in the tab.
- Text in Symbol and Zapf Dingbats is in fonts with `\fcharset2`, with the codes of Mac OS Roman, as Word writes such text. LibreOffice takes it for the same signs as Word's own way (compared once, both turned into its own format).
- The top and bottom margins say how high the header and the footer are.
- Headers and footers are a section's, and programs of today show on a page those of the section at its top. In a WriteNow document one is for the page its marker is on, wherever on it, and the pages after it. So a section starts with the paragraph at the top of that page, not at the marker, as it does in a Word document ([docs/docx.md](../docs/docx.md)): in LibreOffice 26.2 a header whose marker stood further down the page did not show. What the first page alone does not have, or has alone, comes with `\titlepg`. With left and right pages one for both comes as `\headerl` and `\headerr`, as the RTF specification wants it.
- A header starts at the paper's edge, `\headery0`, for its empty lines are what keeps the text from it, and `\footery` is where the footer's text ends.
- `\sect` ends the last paragraph too, without `\par` before it, as the specification says. Apple's reader, which TextEdit and Mail have, knows no sections, and joined the two paragraphs. So `{\nonshppict\par}` stands before it: Word and LibreOffice leave out what is in it, and Apple's reader takes the `\par` (each tried once, but for Word). Between a table and the text of the same paragraph a section has a paragraph of 1 point to end with.
- `{\*\generator WriteThen;}` tells the reader that the file is WriteThen's own.
- A picture comes twice, `{\*\shppict{\pict\pngblip …}}{\nonshppict{\pict\macpict …}}`: programs of today take the PNG file and leave out the QuickDraw picture. LibreOffice 26.2 shows one picture, the PNG file; with both and no words round them, or `\nonshppict` left out, it shows two (tried once each). WriteNow itself, which knows neither word, shows both, the PNG file as an empty picture ([import.md](import.md), RT4): for WriteNow a document is saved as WriteNow.
- The shell makes the PNG file, as only the shell can draw a picture's text: one pixel for a point, four if the picture has text, or as many as a photograph in it has. A picture WriteThen cannot draw comes as `\macpict` alone.

## The clipboard

Copy and Cut give other programs text and RTF. A picture that is copied alone is on the clipboard as a PNG file as well, as large as it shows, as much of it as shows, and in the file how many pixels an inch has. No text goes with it then, not even an empty one, for a program that finds text may look no further.

- **Mac:** TextEdit, and what else uses the system's text fields, takes formatted text before a picture, and leaves out every picture in RTF, as PNG or as QuickDraw's (tried on macOS with the system's own reader). So what has pictures in it is there as RTFD too: the same text, in which `{{\NeXTGraphic Picture 1.png \width… \height…}\'c2}` stands for each picture, and the pictures beside it as PNG files, as large as they show and as much of them as shows. The system's reader has the words in their fonts and every picture in its place then (tried on macOS, with a picture alone and with two among words). Text without pictures is there as RTF alone.
- **Linux:** as `image/png`.
- **Web:** what a page puts on the clipboard in answer to ⌘C can only be text; right after it the page puts the picture there by itself, which takes the place of all else. Browsers write such a PNG file anew, without what an inch has: beside it is a web page with the picture and its size. Pasted in WriteThen again, in any tab, it is known by its pixels, and comes back as the picture it was.

## Left out

- Whether a new document takes Show Invisibles from the default document: it showed them after a default document that did (DD1 view), but that may be a setting that lasts for every window. WriteThen's new documents do not show them, and one key does.

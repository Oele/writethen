# Features

What a user of WriteNow would look for, and whether WriteThen has it: one row for a command, a dialog, a tool or a behaviour, or for a few that belong together and stand alike. The list is there to be counted: `docs/count-features` (with `--nl` in Dutch) prints how much is done on each platform and what is still missing. What WriteNow does in each case is in [`spec/`](../spec/); what WriteThen does differently on purpose is in [deviations.md](deviations.md).

A status says what the code of that platform does today, not what is planned. The core may be ahead of it: a feature counts only when the application or the page gives the user a way to use it. The statuses come from reading the code; a `yes` is no proof that somebody has tried it.

- `yes`: it is there, connected to the core, and does what WriteNow does. It may look different.
- `part`: it can be used, but something is missing; the note says what.
- `no`: it is not there; the note says what is missing.
- `-`: it does not apply on that platform, for the reason in the note. It is not counted.

The application for Linux has no column of its own. It is the web page in windows of its own, so it has what the Web column has, and more where a note starts with "Web:" because of what a browser cannot do: documents open from the desktop, each in a window; Save writes into the file; GNOME and its relatives ask before they log out while something is not saved (Xfce does not); the merge finds the data document beside the letter; Paste in the menu keeps the formats of other programs too; the computer's fonts are there without a question; and it never needs a network. As a Flatpak it sees only the files that the user chooses, opens or drops: it asks for the data document of a merge, and a file dropped from a file manager that knows nothing of Flatpaks has to be opened with Open…. The application for Windows, which is not published yet, is the same; it prints in the printer's full sharpness.

Safari has no column of its own either: the Web column holds there too, as tried in Safari 27.2 (every change on macOS 15, twice on macOS 26), but for the keys that it keeps for itself (see the notes). Save puts the copy into the Downloads folder without a question. On Apple's processors Safari's own engine can crash, as it did soon after the opening in one of 1,112 pages; Safari then loads the page anew, and what was not saved comes back.

A `yes` counts as one and a `part` as a half in the percentage. Whoever changes a feature changes its row in the same commit. Every table has the same four columns, and every `part`, `no` and `-` has a note; a note about one platform starts with its name.

## File

| Feature | Mac | Web | Note |
|---|---|---|---|
| New | yes | yes | |
| Open… | yes | yes | |
| Opening a document from the Finder | yes | - | Web: a page cannot be the program a file belongs to. |
| Several documents open at once, with a list of them | yes | part | Web: one document in a browser tab; New and Open… replace it. |
| Insert Document/Graphic… with a document of WriteNow or MacWrite, an RTF or a text file | yes | yes | |
| Close, with a question to save the changes first | yes | yes | Web: New and Open… ask it; when the tab is closed the browser asks in its own words. |
| Save | yes | part | Web: every save downloads a copy, as a page cannot write over a file. |
| Save As… | yes | yes | |
| Revert to Saved | yes | yes | Undo takes it back, as in WriteNow. |
| Revert to Backup | yes | yes | To the document as it was saved the time before. WriteThen keeps that while the document is open, not in the file. |
| Merge… | yes | part | Web: a page cannot look for the data document, so it asks for each document that the letter names; the letters take the letter's place, as the page has one document. |
| Merge Helper | yes | yes | |
| Save As Default Document | yes | yes | With a button to go back to WriteThen's own, which WriteNow lacks. |
| WriteNow Preferences… | part | part | It has the quotation marks, the ruler's unit, the pointer, what happens to changes by hand, the fonts in the Font menu, and the appearance. The others have rows under their subjects, or are for an old Mac. |
| Opening a document from the desktop | yes | part | Web: when it is installed as an application, in Chrome or Edge. |
| Working without a network | yes | yes | Web: after the first visit. |
| Bringing back what was not saved, after a crash, a power cut or a kill | yes | yes | WriteNow lacks it. A document with changes that are not saved has a copy, made a few seconds after a change and every half minute at the latest; it goes when the document is saved, closed without saving, or again as it was saved. The next start opens each copy as a changed document with its name, says so in a sentence, and can throw it away. On the web page and on Linux it is the same when only the core stops, by a fault: the page then asks it nothing more, and the copy opens in a new page or window. The copies stay on the computer: Mac: in `Application Support/WriteThen/Unsaved` in the user's Library, which backups pass over; Linux: in `~/.local/state/writethen/unsaved`; both for the user alone; Web: in the browser's storage for the page (IndexedDB), of which a private window may have none. Mac and Linux: Save goes to the document's old file if nobody has changed that since, else it asks for a name. |
| About | yes | yes | Web: in the File menu, with the day and the commit it was made from. |
| A guide to the program, in the Help menu | yes | yes | WriteThen's own (`docs/guide`), with every command and key. It is part of each program and needs no network. |

## Edit

| Feature | Mac | Web | Note |
|---|---|---|---|
| Undo and Redo, with the name of the step | yes | yes | One step, as in WriteNow; Copy is one too, and Undo then gives back what was on the clipboard. |
| Cut, Copy and Paste | yes | yes | |
| Copying with formats to another WriteThen document | yes | yes | Web: between its tabs in one browser. |
| Copying with formats to other programs | yes | part | Web: RTF, as far as the browser passes it on. |
| Pasting text from other programs, with its formats | yes | part | Web: with ⌘V, as far as the browser passes RTF on; Paste in the menu gets the text alone. |
| Clear and Select All | yes | yes | |
| Show Clipboard | yes | yes | It stays in front of the document. Web: what another program copied shows when the browser lets the page look. |
| Count… and Count Selection… | yes | yes | |
| Change Case… | yes | yes | |

## Format

| Feature | Mac | Web | Note |
|---|---|---|---|
| Page Break and Column Break | yes | yes | |
| Keep on Same Page and Allow to Cross Page | yes | yes | |
| Insert Page # | yes | yes | |
| Insert Date/Time…, fixed or updating | yes | yes | |
| Insert Soft Hyphen | yes | yes | |

## Custom

The commands for styles are under Styles.

| Feature | Mac | Web | Note |
|---|---|---|---|
| Copy Ruler and Paste Ruler | yes | yes | |
| Copy and Paste Font-Size-Style | yes | yes | |

## Font, Size and Style

| Feature | Mac | Web | Note |
|---|---|---|---|
| Font menu with the fonts of WriteNow's time | yes | yes | |
| The computer's other fonts in the Font menu | yes | part | Web: in Chrome and Edge on a computer, once the user allows it. Other browsers do not tell a page which fonts there are. |
| The classic fonts themselves | part | part | The computer's own stand in for those it lacks, so lines can break elsewhere than in WriteNow: about one in four. |
| Sizes from 9 to 72 point, and Other… | yes | yes | |
| Smaller and Larger | yes | yes | |
| Plain Text, Bold and Italic | yes | yes | |
| Underline in seven kinds | yes | yes | |
| Outline and Shadow | yes | yes | |
| Condense and Extend | yes | yes | |
| Strike Thru | yes | yes | |
| Color, with WriteNow's 88 colours | yes | yes | |
| The current colour and its name in the palette | yes | yes | The names are WriteThen's own. |
| Superscript, Subscript and None in the menu | yes | yes | |
| Raising and lowering by a point with ⌘H and ⌘L | yes | part | Web: not in Safari, which keeps both keys. |
| Check marks for the selected text's format | yes | yes | |
| Fonts and styles in the menus shown as they look | yes | yes | A preference shows the fonts' names in the menu's own letters. |

## View

| Feature | Mac | Web | Note |
|---|---|---|---|
| Document View, with pages as on paper | yes | yes | |
| Header/Footer View and Footnote View | yes | yes | |
| Bring Ruler to Front | - | - | The ruler always shows and always works. |
| Show Markers | yes | yes | |
| Show Invisibles | yes | yes | |
| Hide Graphics | yes | yes | |
| Go to Page… and Go to Selection | yes | yes | |
| Scrolling along with the typing | yes | yes | |
| Clean Up Windows… | yes | - | Mac: in the Window menu. Web: a page has one document. |
| Send Window Behind | yes | - | Mac: in the Window menu. Web: a page has one document. |
| Save Window Locations (a preference) | yes | - | Mac: always, for the last hundred files. Web: the browser has the windows. |

## Typing and selecting

| Feature | Mac | Web | Note |
|---|---|---|---|
| Typing, with quotation marks made curly | yes | yes | |
| Straight quotation marks (a preference) | yes | yes | |
| Accented letters with dead keys | yes | yes | |
| Tab leaders, such as dots: a character typed before Tab is let go | yes | yes | |
| WriteNow's ⌘ keys for the menus' commands | yes | part | Web: browsers keep the keys of New, Plain Text, Insert New Footnote, Insert Table and Change Case. Safari leaves the page the last two, but keeps those of Open…, Merge Helper, Superscript, Subscript and the four that copy and paste a ruler or a font, size and style. |
| Arrow keys, also by word and to the edges | yes | yes | |
| Home, End, Page Up and Page Down scroll | yes | yes | |
| Selecting with Shift and the movement keys | yes | yes | |
| A click places the insertion point | yes | yes | |
| Double click for a word, triple for a paragraph | yes | yes | |
| Selecting with a drag or a Shift-click | yes | yes | |
| Deleting backward and forward | yes | yes | |
| Spaces round cut and pasted words put right | yes | yes | |

## Ruler

| Feature | Mac | Web | Note |
|---|---|---|---|
| A scale in inches with the margins and tabs | yes | yes | |
| Centimetres on the ruler (a preference) | yes | yes | |
| Ruler Reduction (in Page Setup), for the ruler and the lengths in the dialog | yes | yes | |
| Alignment left, centred, right and justified | yes | yes | Also ⇧⌘L, ⇧⌘C, ⇧⌘R and ⇧⌘J. |
| Left and right margins and first-line indent | yes | yes | |
| Left, centre, right and decimal tabs | yes | yes | |
| Snapping to sixteenths of an inch, free with Option | yes | yes | |
| Shift and ⌘ for several paragraphs with rulers of their own | yes | yes | |
| Line spacing in points, fixed or flexible | yes | yes | |
| Buttons for a point more or less line spacing | yes | yes | |
| Shift and ⌘ for the line spacing | yes | yes | |

## Tables

| Feature | Mac | Web | Note |
|---|---|---|---|
| Insert Table, in eight formats | yes | yes | |
| Text to Table and Table to Text | yes | yes | |
| A table's own margins and alignment, which stay when those of the text around it change | yes | yes | |
| Typing in cells, with rows that grow | yes | yes | |
| Tab and ⇧Tab between cells, a new row after the last | yes | yes | |
| Choosing several cells, and commands on all of them | yes | yes | |
| Adding and removing columns and rows | yes | yes | |
| Cutting cells in two and joining them | yes | yes | |
| A colour behind the cells | yes | yes | |
| Borders, in six line styles | yes | yes | A pop-up menu for each edge instead of a picture to click. |

## Pictures and lines

| Feature | Mac | Web | Note |
|---|---|---|---|
| Inserting a QuickDraw picture (PICT) | yes | yes | |
| Inserting a picture of today (PNG, JPEG and others) | yes | yes | |
| Everything in a QuickDraw picture drawn | part | part | Its text too, in today's fonts, and QuickTime's JPEG images. For other QuickTime images the words show that the picture has in their stead. |
| Pasting a picture from another program | yes | yes | |
| Copying a picture to another program | yes | part | A picture copied alone is a PNG file too, as sharp as it is; among text it is in the RTF, as PNG and as a QuickDraw picture, and on the Mac in RTFD, which TextEdit takes. Web: among text as far as the browser passes RTF on. |
| Choosing a picture and scaling it by its corner | yes | yes | |
| Cropping a picture, and moving it within its frame | yes | yes | |
| Insert Horizontal Line… | yes | yes | Without the ornaments among the fills, which are WriteNow's artwork. |

## Headers, footers and footnotes

| Feature | Mac | Web | Note |
|---|---|---|---|
| Insert New Header and Insert New Footer | yes | yes | |
| Insert New Footnote | yes | yes | |
| Headers and footers for even or odd pages | yes | yes | |
| Heights that follow the text or are set in Page Setup | yes | yes | |
| Numbering of footnotes, with a starting number, or none | yes | yes | |
| Long footnotes that go on on the next page | yes | yes | |
| A double click on the page opens the header, footer or note it hits | yes | yes | |
| A question before a marker is deleted | yes | yes | |
| Tables in headers, footers and notes | yes | yes | |
| Changing the look of several headers, footers or notes at once | yes | yes | ⌘A, a drag or a Shift-click selects them. |

## Styles

| Feature | Mac | Web | Note |
|---|---|---|---|
| Choosing a paragraph or character style | yes | yes | |
| New paragraph and character styles | yes | yes | |
| Defining a style with the menus and the ruler | yes | yes | |
| Affects boxes and the definition in words | yes | yes | |
| Opaque and Transparent character styles | yes | yes | |
| Styles based on another, and one for the next paragraph | yes | yes | |
| A key for a style | yes | yes | Web: the browser keeps some of ⌘5 to ⌘9 for itself, Safari all of them, and every function key no style has. |
| Edit/Delete Style… | yes | yes | |
| Add to Style, and Remove what was changed by hand | yes | yes | |
| Import Styles… | yes | yes | |
| The current styles at the bottom of the window | yes | yes | |
| Dropping changes by hand when a style is edited (a preference) | yes | yes | |

## Find/Replace

| Feature | Mac | Web | Note |
|---|---|---|---|
| Find and Find Again | yes | yes | |
| Find Backward and Wrap Around | yes | yes | |
| Whole Word and Match Case | yes | yes | |
| Replace, and Replace, then Find | yes | yes | |
| Replace All, with how many were replaced | yes | yes | |
| Searching in tables, notes and headers | yes | yes | |
| Finding returns and tabs, and putting them in (`^R`, `^T`) | yes | yes | |

## Spelling

| Feature | Mac | Web | Note |
|---|---|---|---|
| Check, through tables, notes and headers too | yes | yes | With a free list of English words, not WriteNow's dictionary. |
| Guesses to click, and Check after replace | yes | yes | |
| Ignore | yes | yes | |
| Learn and Forget, also for the next documents | yes | yes | |
| Load… another dictionary | part | part | A text with a word on each line, beside the English list and kept for the next time. Not the dictionaries made for WriteNow. |

## Printing and preview

| Feature | Mac | Web | Note |
|---|---|---|---|
| Print… | yes | yes | |
| Print in the printer's full sharpness | yes | part | Web: every page goes to the printer as a picture of 288 dots to the inch. |
| Odd or even pages only, and reverse order | yes | part | Web: as far as the browser's dialog has them. |
| Page Setup: paper, landscape, reduce or enlarge | yes | yes | |
| Page Setup: number of columns | yes | yes | |
| Page Setup: starting page number | yes | yes | |
| Page Setup: binding margins, alternating | yes | yes | |
| Page Setup: page wrap factor | yes | yes | |
| Page Setup: fractional widths | yes | yes | Off, as in a new document, the letters of the old Macs' eight text fonts stand a little further apart or closer together, and bold ones are a little wider, so that lines end near where they do in WriteNow; on, they are as wide as the font has them. |
| Print Preview, with Print and Done | yes | yes | |
| Preview: one page or two | yes | yes | |
| Preview: many pages | yes | yes | |
| Preview: page numbers under many pages | yes | yes | |
| Preview: Facing, spreads with the first page alone on the right | yes | yes | |
| Preview: opening at the insertion point's page, in the view it was left with | yes | yes | |
| Preview: scrolling to other pages, a row at a time | yes | yes | |
| Preview: the magnifier shows a page at full size, at the place clicked | yes | yes | |
| Preview: the hand | yes | yes | |
| Preview: the third tool, going to the page clicked in the document | yes | yes | |

## File formats

| Feature | Mac | Web | Note |
|---|---|---|---|
| Opening WriteNow 4 documents | yes | yes | |
| Saving WriteNow 4 documents | yes | yes | |
| A document opens where it was when it was saved: the place, the selection, the view | yes | yes | The window's size and its place on the screen are not taken from the file. |
| Characters that WriteNow has not (ł, →, Greek, emoji), kept in a saved document | yes | yes | WriteNow shows a question mark for each. What a reader sees as one character though it is several for Unicode, such as a flag, a family or a letter with an accent of its own, is one for the insertion point, Find and Count…, and takes the room it is drawn in; in WriteNow it is several question marks. |
| Opening text files, with or without line breaks | yes | yes | |
| Opening documents of WriteNow 1 to 3 | yes | yes | |
| Opening MacWrite documents | yes | yes | Those of the versions before MacWrite II. |
| Opening other word processors' documents | part | part | MacWrite, and RTF, which most others can save. Not MacWrite II, Word, Works and WordPerfect. |
| Saving as text, with or without line breaks | yes | yes | |
| Saving as RTF | yes | yes | |
| Saving as MacWrite | yes | yes | A copy, for MacWrite holds less: [macwrite.md](../spec/macwrite.md) has a table. |
| Saving as Microsoft Works | no | no | The type is not in Save As… |
| Saving as WriteNow 2.2 | yes | yes | |

## Accessibility

WriteNow has none of this but the keys of its commands.

| Feature | Mac | Web | Note |
|---|---|---|---|
| The text, the selection and the place for a screen reader | part | yes | Mac: how letters look is not said when a command changes it. Neither was tried with a screen reader: only what one asks the system for was looked at. |
| Menus without a mouse | yes | yes | Mac: macOS's own. Web: F10 and the arrows. |
| The ruler without a mouse | no | yes | Mac: its margins, tabs and buttons need the mouse. Web: F6, Tab and the arrows. |
| Dialogs, panels and buttons with names and states for a screen reader | part | yes | Mac: standard controls have them; the ruler and the table tools were not looked at. |
| Text in the window that stands out enough (4.5 to 1) in both looks | part | yes | Mac: not measured. |
| An insertion point that does not blink, for whoever asks for less motion | yes | yes | |

## Appearance

| Feature | Mac | Web | Note |
|---|---|---|---|
| The choice between a Modern and a Classic look | yes | yes | Mac: the menus, the panels to open, save and print, and a window's title, buttons and corners are macOS's in both. |
| A thick text cursor (a preference) | yes | yes | |

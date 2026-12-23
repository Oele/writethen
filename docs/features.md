# Features

What a user of WriteNow would look for, and whether WriteThen has it: one row for a command, a dialog, a tool or a behaviour, or for a few that belong together and stand alike. The list is there to be counted: `docs/count-features` (with `--nl` in Dutch) prints how much is done on each platform and what is still missing. What WriteNow does in each case is in [`spec/`](../spec/); what WriteThen does differently on purpose is in [deviations.md](deviations.md).

A status says what the code of that platform does today, not what is planned. The core may be ahead of it: a feature counts only when the application or the page gives the user a way to use it. The statuses come from reading the code; a `yes` is no proof that somebody has tried it.

- `yes`: it is there, connected to the core, and does what WriteNow does. It may look different.
- `part`: it can be used, but something is missing; the note says what.
- `no`: it is not there; the note says what is missing.
- `-`: it does not apply on that platform, for the reason in the note. It is not counted.

A `yes` counts as one and a `part` as a half in the percentage. Whoever changes a feature changes its row in the same commit. Every table has the same four columns, and every `part`, `no` and `-` has a note; a note about one platform starts with its name.

## File

| Feature | Mac | Web | Note |
|---|---|---|---|
| New | yes | yes | |
| Open… | yes | yes | |
| Opening a document from the Finder | yes | - | Web: a page cannot be the program a file belongs to. |
| Several documents open at once, with a list of them | yes | part | Web: one document in a browser tab; New and Open… replace it. |
| Insert Document/Graphic… with a document or a text file | yes | yes | |
| Close, with a question to save the changes first | yes | part | Web: the browser warns when the tab is closed; New and Open… drop the changes without a word. |
| Save | yes | part | Web: every save downloads a copy, a new document's as "Untitled" without asking for a name. |
| Save As… | yes | yes | |
| Revert to Saved | yes | no | Web: the command is not there. |
| Revert to Backup | no | no | No backup is kept; what WriteNow goes back to is not measured yet. |
| Merge… | no | no | No merging of a form letter with records. |
| Merge Helper | no | no | No window to insert merge commands and field names. |
| Save As Default Document | no | no | A new document always has WriteNow's own defaults. |
| WriteNow Preferences… | no | no | There is no dialog; the settings that still have a use are rows under their subjects. |
| About | yes | no | Web: nothing says what the page is or which version. |

## Edit

| Feature | Mac | Web | Note |
|---|---|---|---|
| Undo and Redo, with the name of the step | yes | yes | One step, as in WriteNow. |
| Cut, Copy and Paste | yes | yes | |
| Copying with formats to another WriteThen document | yes | part | Web: with the keys; Copy and Cut in the menu give the other document plain text. |
| Copying with formats to other programs | yes | part | Web: RTF with the keys, as far as the browser passes it on; the menu gives plain text. |
| Pasting text from other programs | yes | yes | |
| Clear and Select All | yes | yes | |
| Show Clipboard | no | no | No window that shows what was copied. |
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
| The computer's other fonts in the Font menu | yes | no | Web: only the nine classic fonts and the one the text has. |
| The classic fonts themselves | part | part | The computer's own stand in for those it lacks, so lines can break elsewhere than in WriteNow. |
| Sizes from 9 to 72 point, and Other… | yes | yes | |
| Smaller and Larger | yes | yes | |
| Plain Text, Bold and Italic | yes | yes | |
| Underline in seven kinds | yes | yes | |
| Outline and Shadow | yes | yes | |
| Condense and Extend | yes | yes | |
| Strike Thru | yes | yes | |
| Color, with WriteNow's 88 colours | yes | yes | |
| The current colour and its name in the palette | no | no | The palette shows only the colours to choose. |
| Superscript, Subscript and None in the menu | part | yes | Mac: selected text moves by one point, as with the keys, not by the menu's larger step. |
| Raising and lowering by a point with ⌘H and ⌘L | yes | yes | |
| Check marks for the selected text's format | part | yes | Mac: Superscript and Subscript are never checked. |
| Fonts and styles in the menus shown as they look | no | no | The menus show every name in the system's font. |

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
| Clean Up Windows… | no | - | Mac: no arrangements to choose from. Web: a page has one document. |
| Send Window Behind | no | - | Mac: the command and its key are not there. Web: a page has one document. |
| Save Window Locations (a preference) | part | - | Mac: remembers the last window's place and size, not each document's. Web: the browser has the windows. |

## Typing and selecting

| Feature | Mac | Web | Note |
|---|---|---|---|
| Typing, with quotation marks made curly | yes | yes | |
| Straight quotation marks (a preference) | no | no | Quotation marks always become curly. |
| Accented letters with dead keys | yes | yes | |
| WriteNow's ⌘ keys for the menus' commands | yes | part | Web: browsers keep the keys of New, Plain Text, Insert New Footnote, Insert Table and Change Case. |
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
| Centimetres on the ruler (a preference) | no | no | The scale is in inches only. |
| Ruler Reduction (in Page Setup) | no | no | The setting is not in the dialog; the scale is always at full size. |
| Alignment left, centred, right and justified | yes | yes | |
| Left and right margins and first-line indent | yes | yes | |
| Left, centre, right and decimal tabs | yes | yes | |
| Snapping to sixteenths of an inch, free with Option | yes | yes | |
| Shift and ⌘ for several paragraphs with rulers of their own | yes | yes | |
| Line spacing in points, fixed or flexible | yes | yes | |
| Buttons for a point more or less line spacing | no | yes | Mac: there is only the field to type in. |
| Shift and ⌘ for the line spacing | no | no | The spacing of all selected paragraphs becomes the same. |

## Tables

| Feature | Mac | Web | Note |
|---|---|---|---|
| Insert Table, in eight formats | yes | yes | |
| Text to Table and Table to Text | yes | yes | |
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
| Everything in a QuickDraw picture drawn | part | part | Text in a picture and QuickTime images are left out. |
| Pasting a picture from another program | yes | no | Web: Paste takes text only. |
| Copying a picture to another program | part | part | Only inside RTF, as a QuickDraw picture; on the web with the keys only. |
| Choosing a picture and scaling it by its corner | yes | yes | |
| Cropping a picture, and moving it within its frame | yes | yes | |
| Insert Horizontal Line… | yes | yes | Without the ornaments among the fills, which are WriteNow's artwork. |

## Headers, footers and footnotes

| Feature | Mac | Web | Note |
|---|---|---|---|
| Insert New Header and Insert New Footer | yes | yes | |
| Insert New Footnote | yes | yes | |
| Headers and footers for even or odd pages | part | part | The bar says which pages, but its two check boxes are not drawn; a click where they belong works. |
| Heights that follow the text or are set in Page Setup | yes | yes | |
| Numbering of footnotes, with a starting number, or none | yes | yes | |
| Long footnotes that go on on the next page | yes | yes | |
| A question before a marker is deleted | yes | yes | |

## Styles

| Feature | Mac | Web | Note |
|---|---|---|---|
| Choosing a paragraph or character style | yes | yes | |
| New paragraph and character styles | yes | yes | |
| Defining a style with the menus and the ruler | part | part | Smaller and Larger do nothing while the dialog is open; on the Mac nor do Superscript and Subscript. |
| Affects boxes and the definition in words | yes | yes | |
| Opaque and Transparent character styles | yes | yes | |
| Styles based on another, and one for the next paragraph | yes | yes | |
| A key for a style | part | part | F5 to F15 can be chosen but do nothing. |
| Edit/Delete Style… | yes | yes | |
| Add to Style, and Remove what was changed by hand | yes | yes | |
| Import Styles… | yes | yes | |
| The current styles at the bottom of the window | no | no | The two pop-up menus are not shown, though the core says what is in them. |
| Dropping changes by hand when a style is edited (a preference) | no | no | They are always kept, WriteNow's default. |

## Find/Replace

| Feature | Mac | Web | Note |
|---|---|---|---|
| Find and Find Again | yes | yes | |
| Find Backward and Wrap Around | yes | yes | |
| Whole Word and Match Case | yes | yes | |
| Replace, and Replace, then Find | yes | yes | |
| Replace All, with how many were replaced | yes | yes | |
| Searching in tables, notes and headers | yes | yes | |

## Spelling

| Feature | Mac | Web | Note |
|---|---|---|---|
| Check, through tables, notes and headers too | yes | yes | With a free list of English words, not WriteNow's dictionary. |
| Guesses to click, and Check after replace | yes | yes | |
| Ignore | yes | yes | |
| Learn and Forget, also for the next documents | yes | yes | |
| Load… another dictionary | no | no | The button is not there; there is only the English list. |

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
| Page Setup: fractional widths | part | part | The document keeps the setting, but the text is measured the same with it on or off. |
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
| Opening text files, with or without line breaks | part | part | On the Mac Save is then refused and only Save As… works; on the web Save gives a WriteNow document the text file's name. |
| Opening other word processors' and older WriteNow documents | no | no | Only WriteNow 4 documents and text files can be opened. |
| Saving as text, with or without line breaks | yes | yes | |
| Saving as RTF | yes | yes | |
| Saving as MacWrite or Microsoft Works | no | no | The types are not in Save As… |
| Saving as WriteNow 2.2 | no | no | The type is not in Save As… |

## Appearance

| Feature | Mac | Web | Note |
|---|---|---|---|
| The choice between a Modern and a Classic look | no | no | Decided on 2026-12-23, not built: there is only the look of today's systems. |
| A thick text cursor (a preference) | no | no | The pointer over the text is the system's thin one. |

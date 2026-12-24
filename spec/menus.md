# Menus

The menu bar of WriteNow 4.0.2 with one empty, untitled document open (experiment I1, run once). Items marked *(off)* are disabled in that state. ⌘ is Command, ⇧ is Shift. A ▸ opens a submenu.

Menu titles, left to right: Apple, File, Edit, Format, Custom, Font, Size, Style, View.

## Apple

The first item is "About WriteNow…". The rest is the system's Apple menu.

## File

| Item | Key |
|---|---|
| New | ⌘N |
| Open… | ⌘O |
| Insert Document/Graphic… | |
| — | |
| Close | ⌘W |
| Save | ⌘S |
| Save As… | |
| Revert to Saved *(off)*; Revert to Backup in a saved document without changes (spec/export.md) | |
| — | |
| Page Setup… | ⇧⌘U |
| Print Preview | ⇧⌘P |
| Print… | ⌘P |
| Merge… | |
| Merge Helper | ⌘M |
| — | |
| Save As Default Document (spec/export.md) | |
| WriteNow Preferences… | |
| — | |
| Quit | ⌘Q |

## Edit

| Item | Key |
|---|---|
| Can't Undo *(off)* | ⌘Z |
| — | |
| Cut *(off)* | ⌘X |
| Copy *(off)* | ⌘C |
| Paste | ⌘V |
| Clear *(off)* | |
| Select All | ⌘A |
| — | |
| Find/Replace… | ⌘F |
| Find Again | ⌘G |
| — | |
| Check Spelling… | ⌘E |
| Count…; Count Selection… with text selected (T9) | |
| Change Case… *(off)* | ⇧⌘W |
| — | |
| Show Clipboard *(Hide Clipboard while its window is in front)* | |

Find Again: [find.md](find.md).

The Undo item names what it would undo; "Can't Undo" is its text when there is nothing to undo.

## Format

| Item | Key |
|---|---|
| Insert New Header | ⇧⌘H |
| Insert New Footer | ⇧⌘F |
| Insert New Footnote | ⇧⌘N |
| — | |
| Insert Table; Text to Table with text selected; off in a table | ⇧⌘T |
| Table to Text *(off outside a table)* | |
| — | |
| Insert Page # | |
| Insert Date/Time… | |
| Insert Soft Hyphen | ⌘- |
| — | |
| Insert Horizontal Line… | |
| — | |
| Page Break | ⇧⌘B |
| Column Break | |
| Keep on Same Page | ⇧⌘K |
| Allow to Cross Page | ⇧⌘A |

## Custom

| Item | Key |
|---|---|
| Copy Ruler | ⌘1 |
| Paste Ruler *(off)* | ⌘2 |
| — | |
| Copy Font-Size-Style | ⌘3 |
| Paste Font-Size-Style *(off)* | ⌘4 |
| — | |
| Paragraph Styles ▸ | |
| Character Styles ▸ | |
| — | |
| Edit/Delete Style… | ⇧⌘E |
| Add (paragraph icon)/(character icon) to Style | ⇧⌘Z |
| Import Styles… | |

"Add … to Style" shows two small icons in its text, one for paragraph styles and one for character styles, instead of words; so does Remove in Paragraph Styles, while Remove in Character Styles shows the character icon only (ST4). A style with a ⌘ Key shows it after its name, "Paragraph Style-1 ⌘5" (ST4 cmdkey). While the ruler is active the Format, Custom, Font, Size and Style menus are disabled (R1, ST4b).

**Paragraph Styles ▸**

| Item | Key |
|---|---|
| New… | ⇧⌘Y |
| Remove (paragraph icon)/(character icon) | |
| — | |
| ✓ Body Style | |
| Footer Style | |
| Footnote Style | |
| Header Style | |
| Table Style | |

The check mark is on the style of the paragraph that holds the insertion point. A new document has these five paragraph styles. The list is a tree: the styles based on no style in alphabetical order, each followed by the styles based on it, indented, in alphabetical order too (ST1b: a new style Paragraph Style-1 came after Table Style, at the level of Body Style; ST2: one named Aardvark came first, above Body Style). The items start at y 171 on the 800 by 600 screen, 16 pixels apart.

**Character Styles ▸**

| Item | Key |
|---|---|
| New… | |
| Remove (character icon) | |
| — | |
| ✓ No Character Style | |

No Character Style is in italics. The document's own character styles follow it, the one of the first selected character checked (CS1: Character Style-1). The two footnote character styles are not listed. The submenu opens beside its item: New… at y 139, Remove at 155, No Character Style at 187 and the styles from 203, 16 apart, on the 800 by 600 screen.

## Font

The installed fonts, each name drawn in its own font, the current one checked. In the lab: Chicago, Courier, ✓ Geneva, Helvetica, Monaco, New York, Palatino, Symbol, Times. The default font of a new document is Geneva.

Symbol has a sign of its own for every code of a character, and the document keeps the character (SY1, two variants, twice each, and Geneva to compare):

- From ! to ~ and from 0xA1 to 0xFE the signs are those of the font's table at unicode.org (Apple's SYMBOL.TXT): *a* is α, *£* is ≤, 0xF0 the apple; *f* is the upright ϕ and *j* the round φ, which Unicode has the other way round since that table was made (symbol). The codes 0x80 to 0xA0 have an empty box.
- Quotation marks typed in Symbol become curly ones as in every font, and so are other signs: `"b"` shows as ®β©, `'c'` as ™χ∏. Made Geneva they are “b” and ‘c’ (typed).

Zapf Dingbats was not measured, as the lab's Mac does not have it. WriteThen takes its table from the same place.

## Size

| Item | Key |
|---|---|
| 9 Point | |
| 10 Point | |
| ✓ 12 Point | |
| 14 Point | |
| 18 Point | |
| 24 Point | |
| 36 Point | |
| 48 Point | |
| 60 Point | |
| 72 Point | |
| — | |
| Other… | ⇧⌘O |
| — | |
| Smaller | ⌘J |
| Larger | ⌘K |

The sizes are drawn outlined when the current font has a bitmap in that size (the usual Mac convention); here all ten are. The default size is 12 point.

## Style

| Item | Key |
|---|---|
| ✓ Plain Text | ⌘T |
| Bold | ⌘B |
| Italic | ⌘I |
| Underline ▸ | |
| Outline | |
| Shadow | |
| Condense | |
| Extend | |
| Strike Thru | |
| — | |
| Color ▸ | |
| — | |
| Superscript | ⌘H |
| ✓ None | |
| Subscript | ⌘L |

Each style item is drawn in its own style. While the Character Style dialog is open the menu starts with Opaque, Transparent and a line (ST6; [dialogs.md](dialogs.md)). Superscript, None and Subscript are a group of three of which one is checked. Superscript and Subscript add to how far the text is raised or lowered already; ⌘H and ⌘L move selected text by one point, unlike the menu items they stand beside ([pictures.md](pictures.md), "Raised and lowered text").

**Underline ▸**: Single (⌘U), Double, Thick, Gray, Charcoal, Dashed, Dotted, each drawn with its own kind of underline.

**Color ▸**: not a list but a palette of 8 columns by 11 rows of colour swatches. The first row holds black, white and six greys from dark to light; the next nine rows each hold one hue from dark to light (red, orange, yellow, green, teal, cyan, blue, violet, magenta); the last row holds browns and earth tones. A wide swatch below the grid shows the current colour, with its name below it.

What is current (PC1, each variant once): the colour text typed at the insertion point gets, so red after "bravo" typed in red and black between two black letters (caret); of a selection the first character's, whatever follows (mixed: "Alpha " black and "bravo" red gave black, the other way round red); in the Paragraph Style dialog the style's, also right after another was chosen there (style). Its swatch in the grid has a dotted black and white frame inside its lines (chosen). With the pointer on a swatch, that one has a frame too, a solid one, and the swatch below and the name are that one's; the current colour keeps its frame (over). A colour that is not one of the 88 is shown as black, with the first swatch framed: `12569a`, `aaaa00000100` in the file's 48 bits, one step from a swatch, and the classic cyan every document's colour table has (far, near, classic), also in a document of WriteNow's own where the colour table still had a name for it (farnamed). The palette of the table palette's tool 8 shows the fill of the cell the insertion point is in the same way: white, dark red after that was chosen, white in the next cell (cell); of several cells the core takes the first (not tried).

The colours, as WriteNow stores them in a document (experiment E3, run once: each of the 88 swatches given to one typed character), written here as 8-bit RGB; the file holds 16 bits per component, each byte twice (`aa` as 0xaaaa):

| Row | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| 1 | `000000` | `ffffff` | `222222` | `555555` | `888888` | `bbbbbb` | `dddddd` | `eeeeee` |
| 2 | `440000` | `770000` | `aa0000` | `ff0000` | `ff3333` | `ff6666` | `ff9999` | `ffcccc` |
| 3 | `663300` | `993300` | `cc3300` | `ff3300` | `ff6600` | `ff6633` | `ff9966` | `ffcc99` |
| 4 | `996600` | `cc9900` | `ffcc00` | `ffff00` | `ffff33` | `ffff66` | `ffff99` | `ffffcc` |
| 5 | `004400` | `006600` | `00bb00` | `00ff00` | `66ff66` | `99ff66` | `99ff99` | `ccffcc` |
| 6 | `003333` | `336666` | `006666` | `009999` | `00cccc` | `66cccc` | `66ffcc` | `99ffcc` |
| 7 | `0033ff` | `0066ff` | `00ccff` | `00ffff` | `33ffff` | `66ffff` | `99ffff` | `ccffff` |
| 8 | `000055` | `000077` | `0000aa` | `0000ff` | `3366ff` | `3399ff` | `66ccff` | `99ccff` |
| 9 | `330066` | `660099` | `663399` | `9900cc` | `9933ff` | `9966ff` | `9999ff` | `ccccff` |
| 10 | `660066` | `990066` | `cc0099` | `ff00ff` | `ff33cc` | `ff66ff` | `ff99ff` | `ffccff` |
| 11 | `550000` | `990000` | `663333` | `666633` | `996633` | `cc9933` | `ff9900` | `cc9966` |

## View

| Item | Key |
|---|---|
| ✓ Document View | ⌘D |
| Header/Footer View *(off)* | |
| Footnote View *(off)* | |
| — | |
| Bring Ruler to Front | ⌘R |
| — | |
| Show Markers *(Hide Markers while shown)* | ⌘Y |
| Show Invisibles *(Hide Invisibles while shown)* | ⌘; |
| Hide Graphics *(Show Graphics while hidden)* | |
| — | |
| Go to Selection | |
| Go to Page… | ⇧⌘G |
| — | |
| Clean Up Windows… | |
| Send Window Behind *(off with one window)* | ⌘= |
| — | |
| ✓ Untitled-1 | |

The last group lists the open document windows, the front one checked.

## Dimmed items

Experiment M5 opened the eight menus in 23 states of a document, each state once from a fresh boot, and photographed them. With an insertion point in the main text of an untitled document, "one two" typed, these are off: Cut, Copy, Clear, Change Case…, Table to Text, Paste Ruler, Paste Font-Size-Style, Header/Footer View, Footnote View and Send Window Behind. What differs elsewhere:

| State | Off besides | On instead |
|---|---|---|
| Text selected | | Cut, Copy, Clear, Change Case… |
| Header/Footer View and Footnote View | in the File menu Page Setup…, Print Preview, Merge…, Merge Helper and Save As Default Document; Insert New Header, Footer and Footnote; Page Break, Column Break, Keep on Same Page and Allow to Cross Page; Go to Page… | |
| All of several notes selected (⌘A) | Cut, Clear, Paste and Insert Table, though Copy and Change Case… are on | |
| In a table's cell, in the text or in a header | Insert Table; Page Break, Column Break, Keep on Same Page and Allow to Cross Page | Table to Text |
| A header or footer, a note in the document | | Header/Footer View, Footnote View |
| After Copy Ruler, Copy Font-Size-Style | | Paste Ruler, Paste Font-Size-Style |
| Saved, without a change since | Undo, Save; Revert to Saved reads Revert to Backup | |
| Two documents open | | Send Window Behind |
| The ruler active (⌘R) | Undo and Paste, Insert Document/Graphic…, and all of Format, Custom, Font, Size and Style | |
| Find/Replace… in front, with text selected | Insert Document/Graphic…, all of Format, Custom, Font, Size and Style, Cut, Copy and Clear, and in the View menu all but Document View, Bring Ruler to Front, Go to Selection, Go to Page… and Send Window Behind | |
| Check Spelling… in front | the same, and Paste | |
| The Clipboard in front | the same as Check Spelling…; Save and what follows it down to Save As Default Document; Document View and Go to Selection | |
| No document open | all but New, Open…, WriteNow Preferences… and Quit | |

- A dimmed item's key does nothing either: ⇧⌘P in the views (V10).
- A command goes for the window in front, so with Find/Replace there Find/Replace… reads *Find Next*, and ⌘F finds the next one; with Check Spelling there Check Spelling… reads *Check Next* (find, spelling).
- With text selected Count… reads Count Selection…, and Insert Table Text to Table. The ticks in Font, Size and Style are those of the first selected character, whatever follows it (mixed, mixedback); of several notes that is the first one's number, 9 points and raised (notesall). The kind of underline is ticked in its submenu only.
- The View menu ticks the view and the window in front.

WriteThen follows the table, in the core's `Session::dimmed`, but for the panels: they lie over the document and leave the menus to it. ⌘F and ⌘E go on finding and checking there too. Its ruler is always there and never takes the menus away.

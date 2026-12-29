# Dialogs and helper windows

What each menu command that asks for something shows, opened from a one-line document (experiment D1, run once as a whole; most dialogs were also opened once or twice by hand while building it). Labels are given as WriteNow shows them, because a re-creation needs the same controls; the layout is described, not copied.

Modal dialogs close with Command-period (Cancel). Find/Replace, Check Spelling, Merge Helper and Clipboard are windows, not dialogs: they stay open next to the document and close with Close (⌘W).

## File

**Open…** The system's standard open dialog (folder pop-up, file list, Eject, Desktop, Cancel, Open), extended with a list *Type of document to open:* with All Types, WriteNow, Text, Text with line breaks and thirteen types of other programs, listed in [import.md](import.md) (RT1). It first shows the folder WriteNow itself is in.

**Insert Document/Graphic…** The same dialog headed *Insert document or graphic:*, with the list *Type of document to insert:*, which holds the same types. For a text file both ask *Does the text file “…” have line breaks inserted?* with Cancel, Yes and No (default); what each does is in [editing.md](editing.md) (I1).

**Save As…** The standard save dialog with a list *Save as type:* holding, in this order: WriteNow, Text, Text with line breaks, MacWrite, Microsoft Works (WP), WriteNow 2.2, RTF (Microsoft Word). WriteNow is selected. After you change folders the file list has the keyboard focus, not the name field. What each type saves, and that all but WriteNow save a copy, is in [export.md](export.md).

**Closing a changed document** asks *Save changes to the WriteNow document "Untitled-1" before closing?* with a check box **Compact** and the buttons Don't Save, Cancel and Save (default).

**Page Setup…** The printer driver's dialog with WriteNow's own settings below a dotted line:

| Setting | Default |
|---|---|
| Starting Page Number | 1 |
| Auto-Number Footnotes, Starting Number | on, 1 |
| Set Header/Footer Height, Header … in., Footer … in. | off; the two fields are dimmed while it is off and show 0.9 in. (once 0.81 in.) |
| Number of Columns | 1 |
| Binding Margins: Alternate, Left … in., Right … in. | off, 0, 0 |
| Fractional Widths | off |
| Page Wrap Factor … pts. | 24 |
| Ruler Reduction … % | 100 |

While Page Setup is open the whole text of the document is shown selected (seen twice); after Cancel the insertion point is back where it was. This fits the ruler, which also selects what a change would affect.

OK with a changed Page Wrap Factor asks *Are you sure you want to change the page wrap factor?* with Cancel and OK (default); Command-period cancels it back to Page Setup. The field takes 6 to 64; with 0 to 5 or 66 and more OK leaves the dialog open with the field selected (P9, by hand, once each). A click in a number field puts the insertion point between its digits; a double-click selects the number.

OK after choosing narrower paper (A4, B5) is followed by an alert: *The column width is narrower than it used to be. You may want to reduce your left and right ruler margins.* with OK (P8).

The Ruler Reduction takes 25 to 400 (D3 clean1 to clean3, 18 values once each: 25, 30, 40, 49, 50, 75, 81, 95, 99, 255, 299, 301 and 400 were taken as they are). With less, OK puts the number the document had back and leaves the dialog open (24, 20 and 10 with 25 before, 0 with 400). With more it takes away the digits before the insertion point until the number fits, selects it and leaves the dialog open: 999 became 99, and with the 0 of the old 100 still behind what was typed 950 became 90, 1010 became 100 and 2550 became 250 (D3 values, bounds). What the setting does is in [ruler.md](ruler.md).

The lengths, header, footer and binding margins, are in the ruler's unit. With centimetres chosen in WriteNow Preferences… the header is 2.29 cm instead of 0.9 in. (D3 cmsetup, once). With a Ruler Reduction the inch is as long as the ruler's: the same header showed as 0.45 in. at 50 % and as 2.71 in. at 300 % (limits), and a left binding margin of 1 in., typed at 50 %, was saved as 144 points (binding; once each).

**Print Preview** is not a dialog but a mode: the window shows whole pages; a panel on the right has *Views:* (one page, two pages, many pages), a check box *Facing*, *Tools:* (three icons: a magnifier, a hand, and one that goes to the page clicked in the document), and the buttons Print and Done. Return is Done, and Command-period leaves it too. What each does is in [screen.md](screen.md) (V5, V8, V9).

**Print…** The printer driver's dialog. Below a dotted line: *Direction:* Forward / Reverse, and *Pages:* Odd and Even / Odd Only / Even Only.

**Merge…** *Range of records to merge:* All / From … To …; *Send merged documents to:* the buttons New Document and Printer (default), and Cancel. What merging does is in [merge.md](merge.md).

**Merge Helper** first asks for a data document, unless the letter names one that is found, with an open dialog headed *Select the Data Document:*. After that (even after Cancel) a small window *Merge Helper* appears at the bottom of the screen with two pop-up menus, Insert Command and Insert Fieldname ([merge.md](merge.md)).

**WriteNow Preferences…**

| Setting | Choices (default first) |
|---|---|
| Quotation Marks | curly “ ” / straight " " |
| Ruler Increments | Inches / Centimeters |
| Scrolling Speed | Normal / Fast / Fastest |
| Actual Fonts in Font Menu | on |
| Preserve (paragraph)/(character) after Editing Custom Style, the two in small pictures | on |
| Save Window Locations | on |
| Optimize for PowerBook | off |
| Text Cursor | thin I-beam / thick I-beam |

Straight quotation marks, once chosen, are what is typed from then on, also in a new document; the curly ones already in the text stay (D3 straight, once: "a" 'b' typed before and "c" 'd' after). What centimetres change is in [ruler.md](ruler.md) and under Page Setup… above, and what Preserve … does in [editing.md](editing.md) (PR1). Not measured: Scrolling Speed, Actual Fonts in Font Menu, Save Window Locations, Optimize for PowerBook and Text Cursor.

## Edit

**Find/Replace…** A window at the bottom of the screen: fields *Find text:* and *Replace with:*; buttons Find (default), Replace, Replace, then Find, Replace All; check boxes Find Backward, Wrap Around, Whole Word, Match Case, all off. While it is in front, the Format, Custom, Font, Size and Style menus are disabled.

**Check Spelling…** A window at the top of the screen: buttons Check, Ignore, Learn, Forget, Load…; a check box *Check after replace* (on); below them room for the word and the suggestions.

**Count…** A dialog with only OK, titled *Counting words in entire document…*: Words, Characters, Paragraphs, Characters per word, Words per paragraph. For the 26 typed characters "The quick brown fox jumps." it said: 5 words, 27 characters, 1 paragraph, 4.2 characters per word, 5 words per paragraph. What it counts: [count.md](count.md).

**Change Case…** (needs a selection) *Change case of selected text to:* with the buttons Capitalize Words, Lowercase, Uppercase (default) and Cancel.

**Show Clipboard** opens a window *Clipboard* at the bottom left of the screen, with scroll bars, a zoom box and a close box (CB1, seven variants, once each).

- It shows what was copied or cut last with its formats, laid out as on a page: a centred paragraph stands where it stands in the document (ruler). It opens scrolled past the page's margins, 14 points before the text's left margin. With nothing copied it is empty (empty).
- It follows: while it lies beside the document, the next copy or cut shows in it at once (live).
- It is an ordinary window: a click in the document puts that in front of it (text). While it is in front the item reads *Hide Clipboard*, the Format, Custom, Font, Size and Style menus are off, and so are Cut, Copy, Paste and Clear.
- Nothing in it can be selected: a double click does nothing, and Select All selects the document's text. Typing brings *Click in the current document before typing.* (select). ⌘W closes it (empty).

WriteThen's stays in front of the document and leaves the document the keyboard, so nothing has to be clicked before typing.

## Format

**Insert Table** *Insert Table:* eight table formats to choose from (pictures of grids with different lines and shading, two rows of four), a preview, *Columns:* (5) and *Rows:* (3), Cancel and OK. The first format is selected.

**Insert Date/Time…** *Insert:* Date / Time; *As:* Fixed Text / Updating Marker; Cancel and OK. A new session opens it with Date and Fixed Text; it keeps the last choices (MK1: after a date was inserted as Updating Marker it opened with Updating Marker chosen). On the 800 by 600 screen the radio buttons lie at x 363 and y 186 (Date), 203 (Time), 227 (Fixed Text) and 244 (Updating Marker); Cancel at 390,278 and OK at 465,278.

**Insert Horizontal Line…** *Line:* and *Fill:* pop-up menus with a preview of the line below them; Cancel and OK. Return is OK and ⌘. Cancel (H1). It opens with the second Line, 1 point, and black, and later with the last choices. Each pop-up opens with the current item under the mouse, 16 pixels an item (H2). On the 800 by 600 screen the pop-ups lie at x 393, y 207 (Line) and 234 (Fill), OK at 481,294. What the items are: [pictures.md](pictures.md).

## Custom

**Paragraph Styles ▸ New…** A movable dialog *Paragraph Style*: *Name:* (Paragraph Style-1), *⌘ Key:* pop-up (None), *Next paragraph use:* pop-up (This Style), *Base this style on:* pop-up (None), and on the right a scrolling *definition* of the style in words. While it is open the ruler is active and the Font, Size and Style menus work, so the style is defined by using them. The File, Format, Custom and View menus are dimmed, and in the Edit menu only Cut, Copy, Paste and Clear work. It opens with the name selected and with the ruler of the paragraph that holds the insertion point and the format typing would get there (ST1b; ST7 tpitalic: at the end of a paragraph whose last word was bold, bold); OK (Return) makes the style (spec/editing.md, "Paragraph styles").

The keys of the Size and Style menus work in both dialogs too (ST5, ST7, D2): ⌘K and ⌘J make the size a point larger or smaller, and ⌘H and ⌘L raise or lower the text by one point, as they do with selected text, not by the menu's three eighths of the font (D2, once in each dialog: ⌘K twice, ⌘J, ⌘H twice and ⌘L gave 13 points and "1 pt." in the definition).

Its pop-ups (ST4a, once, held open): *⌘ Key:* lists None, a line, then ⌘5 to ⌘9, ⌘0, ⇧⌘M, ⇧⌘Q, ⇧⌘S, ⇧⌘V and F5 to F15; a key another style has is grey and cannot be chosen (ST12 twokeys); on the 800 by 600 screen the pop-up is at 265,229 and opens with None at y 228, ⌘5 at 260 and 16 pixels between items. *Next paragraph use:* (at 383,251) lists This Style, a line, then the paragraph styles as the submenu does, indented below Body Style (Body 282, Footer 298, Footnote 314, Header 330, Table 346). *Base this style on:* (at 383,272) lists None, a line, then the same styles (Body Style at 304). Choosing a base in a new style's dialog (ST5, each variant once) makes the dialog show the Affects boxes, as for Header Style in ES3, checked for what the definition so far has otherwise than the base, and the definition starts "Based on: …"; the definition itself stays. A paragraph in Body Style based on Body Style: no box checked, and Size ▸ 18 then changed nothing; based on Header Style: Alignment checked, "with the following changes: Alignment = Left". With no box checked, the Font, Size and Style menus and the ruler were dimmed. For a style that is there already the pop-up works the same way (ST13, below). In the Character Style dialog (Base at 347,251: None, a line, the document's character styles), a plain 12-point word's style based on a bold 18-point one had Size and Style checked, and ⌘I then made it italic.

**Character Styles ▸ New…** A movable dialog *Character Style*: *Name:* (Character Style-1), *⌘ Key:* (None, at 265,229 as in the Paragraph Style dialog), *Base this style on:* (None, at 347,251), *Affects:* Font, Size, Style, Color, Super/Sub (all on), and the definition on the right; Cancel at 520,352 and OK at 592,352 (ST4a). Font, Size and Style menus work while it is open; the ruler does not.

- The Affects boxes are there without a base too (at x 238, y 276 to 340; ST8, each variant once). What a cleared box stands for is left out of the definition, and the style leaves it as it is in the text it is given to (spec/editing.md, "Character styles"). With the Size box cleared, Size ▸ 18 did nothing (cleared).
- The Style menu starts with two items more, *Opaque* (checked) and *Transparent*, and a line; the others are 48 pixels lower (ST6 transparent, and by hand). They say what the style does with the styles it does not have itself: an opaque bold style makes italic text bold, a transparent one bold italic (ST7). Plain Text and the styles leave the choice as it is.

**Edit/Delete Style…** *Custom Style:* a list of all styles with Cancel, Delete and Edit… (default), and the *Definition:* of the selected style. Paragraph styles come first, those based on another style indented below it; a dotted line; then the character styles. A new document has Body Style with Footer, Footnote, Header and Table Style below it, and the character styles Footnote Number Style and Footnote Reference Style. Edit… opens the same dialog as New…. The names of WriteNow's own styles are fixed there; that of another style stands in the field, selected, and can be changed (ST13 own, rename).

Experiment ST13 (two runs, seventeen variants) changed the bases and names of styles that were there. One was based on Body Style, Two on One and Tre on Two, where nothing else is said:

- *Base this style on:* leaves out the style itself and the styles that are based on it, directly or not: One's has None, a line, Body, Footer, Footnote, Header and Table Style; Two's has One too (pops). So no style can come to be based on itself. *Next paragraph use:* has them all, the style itself in grey (pops). Header Style's has None and every other style, one of the document's own too; Body Style's stays dimmed, also when the document has a style that is based on none (own).
- Another base leaves the definition as it is and checks the boxes for what differs: One moved to Header Style had Alignment checked ("Alignment = Left"), and Two and Tre came along (moved); Kid, of 18 points and based on Zig, another 18-point style, had Size checked with the 14-point Zma as its base (otherbase); a style based on none got the boxes, none checked, with Body Style (nobase). None takes the boxes away and leaves the whole definition (tonone). In a character style's dialog None checks all its boxes (chars).
- OK with a name that another style of the same kind has brings the alert "A paragraph style with that name already exists. Please choose a different name."; its OK goes back to the dialog, the insertion point behind the name (renametaken, newtaken). A character style can have the name of a paragraph style (otherkind). Without a name OK is dimmed (noname).
- The lists sort names whatever their case, and a name comes after those that begin with it: Aaa, Aab, Aa, and Zoom, Zoo, Zo (prefixes).

With a character style of the document's own, the list puts it between two dotted lines, above the footnote styles (ES2). On the 800 by 600 screen the rows are 16 pixels apart from Body Style's at y 173, a dotted line taking a row; Cancel is at 223,352, Delete at 324,352 and Edit… at 396,352. The dialog opens with the style of the paragraph holding the insertion point selected (ES1, ES2: Body Style, also with a word in a character style selected); Delete is dimmed for Body Style. Delete deletes the selected style at once, without asking, and closes the dialog (ES1, ES2). OK in the dialog Edit… opens closes both dialogs; Cancel there closes both too, changing nothing (ES2 cancel).

The dialog of a style based on another (Header Style, Table Style) is larger (ES3): *Base this style on:* shows the base (Body Style), the definition starts "Based on: Body Style with the following changes:" and lists only those, and *Affects:* has check boxes for Font, Size, Style, Color and Super/Sub on the left and Left Margin, First Line Indent, Right Margin, Alignment, Line Spacing and Tabs on the right; Header Style has only Alignment checked. The Font, Size and Style menus and the ruler change only what is checked: Size ▸ 18 left Header Style and Table Style at 12 points, while the ruler's right-alignment button made Header Style right-aligned (ES3). The check boxes lie at x 238 (left column) and 334 (right column), from y 298, 16 apart; OK at 592,374 and Cancel at 520,374. A click checks or clears a box (ES4, each box once), and the Size box checked, Size ▸ 18 then made Header Style 18 point (size18). Which mask bit each box stands for is in spec/file-format.md. The dialog of Body Style, based on no style, has no check boxes and its *Base this style on:* is dimmed (ES1).

The two footnote styles have a smaller dialog, *Marker Style* (ST8 footnumber, footsize): the name, the Affects boxes (x 238, y 233 to 298; Size and Super/Sub checked) and the definition, without key and base.

### The definition in words

Experiment ST6 (six variants, each once) photographed the definition while the menus, the ruler and the boxes changed the style. Body Style's:

```
Font = Geneva
Size = 12 pt.
Style = Plain
Color = Black
Super/Subscript = None
................................
Left margin = 1 in.
First line indent = 1 in.
Right margin = 1 in.
Alignment = Left
Line spacing = 16 pt. Flexible
Tabs = 1.5 in. Left
       2 in. Left
       6 in. Left
```

- A dotted line stands between the character and the paragraph attributes, when there are both. Only the attributes the Affects boxes check are listed.
- A style based on another starts with "Based on: Body Style"; if a box is checked, "with the following changes:" follows, indented, then a dotted line and the list.
- Font: its name. Size: "12 pt.". Super/Subscript: "None", or how far in points, negative for subscript ("4 pt.", "-3 pt.").
- Style: "Plain", or Bold, Italic, Underline with its kind ("Underline (Single)", "(Double)", "(Thick)", "(Gray)", "(Charcoal)", "(Dashed)", "(Dotted)"), Outline, Shadow, Condense, Extend, Strike Thru, in this order, each on a line of its own below the first. A transparent character style has "Plain (transparent)", or "(other styles transparent)", indented, on the line after its styles.
- Color: a name. WriteNow has one for each of the palette's 88 colours; the greys' are percentages (85%, 65%, 45%, 25%, 15%, 5%). WriteThen has its own for the other colours, after the palette's rows and columns: Red, Light Red, Darkest Blue.
- Margins, indent and tabs: inches, rounded to hundredths, half up (1.125 is "1.13 in.", 4 points "0.06 in."), without zeros at the end. With centimetres chosen in WriteNow Preferences… they are centimetres: "2.54 cm", and tabs "3.81 cm Left" (ST14, twice, each time after a fresh boot, with the same pictures). A centimetre is a true one here, not the ruler's (ruler.md): a margin dragged to the ruler's 4 cm, at 113 points, is "3.99 cm". They are measured with the reduced ruler, by its inch in whole points: at Ruler Reductions of 80 and 70 %, where an inch is 90 and 102 points, a new style still said "2.54 cm", and "1 in." once inches were chosen again. The first-line indent is given as a position from the paper edge, like the left margin, not as an offset from it.
- Alignment: Left, Center, Right or Justified. Line spacing: "16 pt. Flexible" or "17 pt. Fixed".
- Tabs: "None", or each tab stop with its kind (Left, Center, Right, Decimal), the second and later ones on lines of their own.

**Import Styles…** An open dialog headed *Import styles from:* (ST4a, once): the file list, Eject, Desktop, Cancel and Open, and below it *Type of document to insert:* with All Types, WriteNow, Text, Text with line breaks and more, as the Insert dialog has. It opened in the WriteNow 4.0 Folder; ⌘. closes it. A document of WriteNow 2.2 is in the list too and gives the styles that every document starts with: a Body Style of 18 points has 12 again (MG6 importold, twice).

## Size and View

**Size ▸ Other…** *Font size:* with the current size (12) selected; Cancel and OK.

**Go to Page…** *Go to page:* with an empty field; Cancel and OK. In a 100-line document opened at its start the field held 2, selected (once); OK then scrolled the window to the second page's top.

**Clean Up Windows…** A row of five pictures of window arrangements to click, and Cancel. What they do is in [screen.md](screen.md) (CW1).

## Apple

**About WriteNow…** In the lab this opens a new, empty untitled document and shows nothing else (seen twice, with and without other documents open). While the LaserWriter 300/LS was the chosen printer it quit WriteNow with "error of type 4" instead, as File > New sometimes did; with LaserWriter 8 neither happens. Not yet understood.

## Left out

- Where the 0.81 in. and 0.9 in. header/footer heights come from: the values are known, and nothing else goes by them.
- Why About WriteNow… opens a new document: WriteThen has an About of its own.
- The full lists of document types for Open and Insert: they are of programs of the time.

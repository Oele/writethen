# Pictures and horizontal lines

What WriteNow 4.0.2 does with pictures in the text (File ▸ Insert Document/Graphic…) and with the lines of Format ▸ Insert Horizontal Line…, which are pictures too. The experiments are G1 (6 variants), G2 (15), G3 (14), G5 (15), H1 (9) and H2 (11), each variant run once from a fresh boot; the pictures inserted are the project's own (`harness/testpict`): "box", 100 by 60 points, and "wide", 600 by 40. The core's `lab_replay_graphics` test replays their logs to the same text, records and line heights, and `lab_pictures_printed` finds every picture at the same place on all 62 printouts. How the file holds pictures is in [file-format.md](file-format.md).

## A picture is a character

- An inserted picture takes the place of the selection and stands on the baseline like a letter, as wide as it is. The insertion point is after it. The Edit menu says "Undo Insert".
- It takes the font size chosen for typing, but not Superscript or Subscript (H2 size24, L8 picture). Made Superscript afterwards, with the text around it, it moves up as text does (G2 sup).
- Its paragraph gets Keep on Same Page (G1, G2; the file's index), as a run of its own unless it is in one already (P21, MK7 picture), and Allow to Cross Page does not take it away, unless the picture is no higher than a line of text (P21 loose, loosebox, loosethin). A horizontal line does not do that. How pictures come on pages is in [printing.md](printing.md).
- The arrow keys step over it, Backspace deletes it ("Undo Typing"), Shift-Left selects it (it shows inverted), and Cut, Copy and Paste work as with text (G1 back, G2 arrows, copy, cut). Centred and justified lines treat it as a word (G2 center, justify).
- A picture that no longer fits on the line goes to the next one (G2 break). One wider than the column gets a line of its own, with the spaces after it hanging there, and runs on over the right margin (G1 wide). The marker of a header or a footer before it is no text: it stays on the picture's line, also while it shows. A space before it, or a footnote's number, has a line of its own above the picture (G5, each of its 15 variants once: headwide, footwide, bothwide, headend, headshown, bothshown, spacewide, notewide).
- In a table's cell the cell is left chosen after the insertion, so that what is typed next replaces the picture (G2 cell). In a header it works as in the main text (G2 header).
- A click on it puts the insertion point beside it (G1 click).

## Line heights

With flexible spacing of S points, the picture's height is centred in S by itself, as the first character's font is ([layout.md](layout.md)), with nothing below the baseline: it reaches ⌊(S + height) / 2⌋ above the baseline, or its whole height if that is more. The line holds that and its text's part together. In a line of 16 points the picture of 60 gives 60 above the baseline and the text's 4 below it; a horizontal line of 9 points high gives lines of 16.

A line that holds nothing but a picture still has the part of its paragraph's mark, if it is the paragraph's last (G1 own). In the line of a picture that is wider than the column it has none: that is as high as the picture (G5 wide, wideend). Nor has a header's marker, in any line, however large its letters would be (G5 bigmark, bigbox: 24 points beside text and a picture in 12). A picture raised with Superscript takes that room above.

With fixed spacing the line keeps its height, and only the part of the picture inside the line shows, on screen and on paper (G2 fixed).

## Choosing and resizing

A double click on a picture chooses it (G2 dclick, G3). A dotted frame, every other pixel, then lies just inside its edges, and three handles inside the frame: a black square of 8 by 8 pixels in the lower right corner, a box of 8 wide and 9 high with an arrow at the middle of the right side, and one of 9 wide and 8 high at the middle of the bottom. A horizontal line 9 points high has no handle on its right side. Typing replaces the picture (G2 dclick); Backspace also takes the space before it, as for a word (G3 delete).

A picture has two rectangles: where it is drawn, scaled to fit, and its frame, which is the part that shows and takes room on the line. The handles change them:

| Handle | Drag | Result |
|---|---|---|
| right | 40 right; 40 left | the frame 140 or 60 wide, the picture as it was: white is added or its right side cut off |
| bottom | 30 down; 30 up | the frame 90 or 30 high, the picture staying at the frame's top |
| corner | 40 right and 30 down | frame and picture 140 by 84 |
| corner | 40 left and 30 up | both 50 by 30 |
| corner | 40 right only | nothing |
| corner of a line of 468 by 9 | 100 left | 364 by 7 |
| the picture itself | 20 left and 20 up | the picture moves within its frame, which stays as it was |

The corner scales by the smaller of the two directions' factors; the new height is a whole number, rounded down, and the width follows from it. In a frame that shows only a part, the picture goes along: its edges, counted from the frame's top left corner, are multiplied by the new frame's height and width over the old one's, without the fractions (G3 during). The picture stays chosen after a drag, and the Edit menu says "Undo Scaling" after one of the corner, "Undo Cropping" after one of the right or bottom handle and "Undo Picture Positioning" after one of the picture itself (G3 undo, names).

With ⌥ or ⌘ held a drag does what it does without. With ⇧ it does nothing: the picture stays as it is, and chosen (G4, 13 variants, each once). The frame's own pixels count for the handles and the picture; a press one pixel outside them, at the right, below, at the corner or at the left, is a press in the text: it puts the insertion point there, and a drag selects (G4 nearright, nearbottom, nearcorner, nearleft, six presses each).

During a drag of a handle only the dotted frame changes, to the size the picture will get; the handles are gone and the picture and the text stay as they were. During a drag of the picture itself the mouse pointer is a hand and the picture moves along within the frame (G3 during).

## Hide Graphics

View ▸ Hide Graphics shows every picture as an even grey box of the same size; the menu then says Show Graphics (G2 hide). Printing still draws the pictures. A document keeps that they are hidden (MK9, below Show Markers in [screen.md](screen.md)).

## Horizontal lines

Format ▸ Insert Horizontal Line… asks for a Line and a Fill ([dialogs.md](dialogs.md)) and then inserts, in the selection's place, a Return, the line and another Return, all undone as one step, "Undo Insert" (H1 undo). In an empty paragraph too the first Return leaves that paragraph above the line.

- The line is as wide as from the first-line indent to the right margin (468 points in a new document, 396 with the indent at 2 inches; H2 indent1).
- In a table's cell it is 9 points narrower than the cell, 5 wider than the text: 225 in a cell of 234, and 147 in each of three cells of 156 (H2 cell, cells). On paper it ends 3 points before the cell's edge.
- It can be chosen, resized, copied and deleted as any picture.

The Line pop-up has 24 items: a hairline (a quarter of a point on paper, drawn as a line, whatever the Fill), one line of 1, 2, 3, 4, 8, 10, 12 or 14 points, seven kinds of two lines and seven of three, with several thicknesses and distances. Every item leaves 4 white rows above and below, so the pictures are 9 to 22 points high. The core's `graphic.rs` lists the rows of each. The dialog starts with the line of 1 point and keeps the last choice; the Fill is black at first; after it come QuickDraw patterns of 8 by 8 pixels, laid from the picture's top, and from the 22nd item on ornaments (more than 41 fills in all). The ornaments are artwork of WriteNow's; WriteThen offers the 21 patterns before them.

## What a picture holds

A QuickDraw picture (PICT) is a list of operations. Apple published all of them, for version 1 with one byte for an operation and version 2 with two, in *Inside Macintosh: Imaging With QuickDraw*, appendix A, and the two of QuickTime in *Inside Macintosh: QuickTime*. Which of them pictures of the time use was counted in two sets, neither of them in the repository: the 335 different pictures in WriteNow and MacWrite documents of the time (314 of version 1), and 887 picture files of CD-ROMs of the time, most of version 2. A picture counts once in the first number; the second is how often the operation comes.

| Operations | In documents | On CD-ROMs | WriteThen |
|---|---|---|---|
| Clip | 335 / 558 | 883 / 3915 | drawn by it, whatever its shape |
| Bitmaps and pixel maps, packed (PackBitsRect, PackBitsRgn) | 304 / 704 | 580 / 1211 | drawn, in 1, 2, 4 and 8 bits |
| Not packed (BitsRect, BitsRgn) | 22 / 60 | 33 / 161 | drawn |
| Without a colour table (DirectBitsRect, DirectBitsRgn) | none | 80 / 82 | drawn, in 16 and 32 bits |
| Lines | 10 / 348 | 189 / 50 247 | drawn |
| Rectangles | 15 / 284 | 135 / 3154 | drawn |
| Rounded rectangles; ovals; arcs | 7 / 116; 8 / 105; 1 / 29 | 19 / 89; 35 / 767; 18 / 178 | drawn |
| Polygons; regions | none; 3 / 15 | 112 / 5618; 32 / 865 | drawn |
| Text (LongText, DHText, DVText, DHDVText) | 16 / 299 | 194 / 5083 | drawn, see below |
| Its font; the font's name | 9 / 10; none | 207 / 348; 100 / 140 | taken |
| Its size; its face | 16 / 42; 6 / 27 | 207 / 817; 173 / 610 | taken |
| Its ratio (TxRatio) | 8 / 8 | 52 / 118 | taken; it is nearly always one to one |
| Its mode (1, 2 or 3) and the space of its spaces (SpExtra) | none | 5 / 29 | taken |
| The space of its characters (ChExtra, lineJustify) | none | none | taken |
| Fractional widths and the like (glyphState) | none | 89 / 89 | passed over |
| Pen and patterns of 8 by 8 | 15 / 75 | 284 / 13 129 | taken |
| Patterns of more colours | none | none | drawn with the two-colour pattern that each has for old Macs |
| Origin | none | 10 / 793 | taken |
| Colours: the eight old ones; any other | none; 1 / 4 | 12 / 243; 155 / 4222 | taken |
| Highlight colour and the like | 11 / 11 | 304 / 333 | passed over |
| Comments | 154 / 2087 | 338 / 39 962 | passed over: they are for printers |
| QuickTime's compressed images | none | 64 / 72 | JPEG drawn, see below |
| QuickTime's uncompressed images | none | none | passed over |

The texts hold 503 carriage returns, 13 tabs and hardly another control character.

## Text in a picture

Experiment PT1 inserted 15 pictures made for it, four of them with the corner dragged as well, each variant twice from a fresh boot with the same photographs. What is said here is what WriteNow showed, and WriteThen does the same unless it says otherwise.

**Where it stands.** LongText names the baseline's start. The three short operations move on from where the last text *began*, not from where it ended, and a line or a change of the origin between them does not matter (PT1 moves).

**Its font.** Without a font it is Chicago, and size 0 is 12 points. A number that no font has shows Geneva. The operation fontName gives a number a name, also a number that the system uses for another font; it does not choose the font, and a name nobody has shows Geneva as well (PT1 fonts, names). WriteThen knows the numbers of WriteNow's own list; a named font that a computer lacks is replaced as in the text of a document.

**Its room.** SpExtra widens the spaces only. ChExtra widens all other characters by its number times the font's size, and so does the first number of lineJustify; its second, the total, does nothing on the screen (PT1 extra, extra2). TxRatio stretches the text both ways from its start (PT1 ratio).

**Characters.** A Return shows nothing and takes no room, a tab and a zero are like a space. Delete and 1, 2, 3 and 31 show a box (PT1 signs), which WriteThen leaves out.

**Modes** (PT1 modes, modes2), with a text in a foreground and a background colour, over white and over something dark:

| Mode | The letters | The box around them |
|---|---|---|
| 0 srcCopy | the foreground | the background |
| 1 srcOr, and 9 | the foreground | as it was |
| 2 srcXor | turned into the opposite of what was there | as it was |
| 3 srcBic | the background | as it was |
| 4 notSrcCopy | the background | the foreground |
| 5 notSrcOr | as it was | the foreground |
| 6 notSrcXor | as it was | turned into the opposite |
| 7 notSrcBic | as it was | the background |
| 33 | black | black |
| 36 transparent | the foreground, but black where the background is not white | as it was; the background's colour white, in the same case |
| 49 grayishTextOr | half way between the two colours | as it was |

WriteThen draws 5 as 4 and 7 as 0, for its letters are not holes; and 6 as 2, 33 and 36 as 1. None of the real pictures has any of these.

**Order and clip.** Text lies over what was drawn before it and under what comes after (PT1 order). The clip cuts it by the pixel, whatever its shape (PT1 clipped); WriteThen cuts text by the rectangle around the clip.

**Scaled.** With the corner dragged, letters, spaces and places all scale with the picture (PT1 fonts, ratio and extra, smaller and larger).

**Other fonts than the Mac's.** The picture says where each text starts, so where today's fonts are wider or narrower, nothing is off but the text itself. A text that would run into the next one on its baseline, or out of the part that shows, is made narrower by WriteThen, to seven tenths of its width at most, and only if it is over by more than 2 points. With the Mac's own widths 169 of the 5119 texts in the real pictures are made narrower, most of them in a font that the Mac of the experiments lacks too.

### Photographs

QuickDraw draws a picture in points, and leaves out pixels of a photograph that has more of them; on a printer it has room for all. WriteThen's pictures are layers of pixels and of text. A layer has a pixel for each point, but a photograph in colour that has more keeps its own, for screens and printers of today and for other programs, where it is copied as it is and nothing of it is hidden: no mask, and a clip that is a rectangle around it. A photograph as it is put in here, from a PNG or JPEG file, is one of these. A bitmap in black and white is drawn point by point, as QuickDraw does on the screen.

### QuickTime's images

The Mac of the experiments has QuickTime, and shows a JPEG image where its matrix puts it (PT1 jpeg, twice). After the image comes what stands in for it on a Mac without QuickTime, words like "QuickTime and a decompressor are needed", and with the image drawn these are not shown. The real pictures have two forms, and WriteThen passes over both when it could draw the image: the operation PnSize with 174 as its height, whose width then is the number of bytes to pass over (all 41 that have it end right behind the words), or a bitmap of 1 bit on the same place, 69 by 44 points large and reading "QuickTime" (31).

Of the images in the CD-ROM's pictures 59 are JPEG, all of them baseline, 13 are "smc ", 5 "rpza" and one "8BPS". WriteThen draws JPEG; of the others the words show. JPEG is the public standard ITU T.81; WriteThen's decoder is its own, and 26 of the photographs were compared with another decoder's: no more than 3 of 255 levels off.

### Left open

- PT1 off: a picture whose frame begins at 107, 57 and that has no Clip operation showed nothing in WriteNow, twice, but for the frame's right edge at times. All real ones but the broken ones have a Clip. WriteThen draws it.
- What the modes from 32 on do on a Mac with fewer colours.

## Raised and lowered text

Style ▸ Superscript and Subscript are here because pictures follow the same rule. Experiments L8 (9 variants), L9 (9) and L10 (6), each variant once:

- The document holds a distance in points with each stretch of text, up or down.
- The menu's Superscript adds 3/8 of the font's ascent, rounded down, to that distance, and Subscript takes as much away: 4 for Geneva 12, 8 for Geneva 24, 27 for Geneva 72. So Superscript twice gives 8 for Geneva 12, and Superscript and then Subscript gives 0. Each stretch of the selection moves from where it was.
- None sets the distance to 0.
- ⌘H and ⌘L move selected text up or down by a single point each time. At an insertion point they do what the menu does.
- A line grows with what its text reaches, its paragraph's mark included. The unmoved ascent and descent of the first character only centre the line in its spacing: text in Subscript in lines of 10 points gives lines of 16.

## Left out

- Times 12 has an ascent of 9, so 3 points; it got 4 instead when Superscript came right after choosing the font, and in an empty line after a letter had been typed first. In other places it got 3 (L8 times, L10 times12 and times12b). It is one pixel, by what was done before.
- Geneva 36 gave 12 points in one run and 13 in the next (3/8 of 36 is 13.5), with the line 54 and 58 points high. That is a pixel too.
- Which graphic formats Insert Document/Graphic… reads (for documents, see [editing.md](editing.md)): WriteThen reads today's.

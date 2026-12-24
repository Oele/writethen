# Pictures and horizontal lines

What WriteNow 4.0.2 does with pictures in the text (File ▸ Insert Document/Graphic…) and with the lines of Format ▸ Insert Horizontal Line…, which are pictures too. The experiments are G1 (6 variants), G2 (15), G3 (14), H1 (9) and H2 (11), each variant run once from a fresh boot; the pictures inserted are the project's own (`harness/testpict`): "box", 100 by 60 points, and "wide", 600 by 40. The core's `lab_replay_graphics` test replays their logs to the same text, records and line heights, and `lab_pictures_printed` finds every picture at the same place on all 62 printouts. How the file holds pictures is in [file-format.md](file-format.md).

## A picture is a character

- An inserted picture takes the place of the selection and stands on the baseline like a letter, as wide as it is. The insertion point is after it. The Edit menu says "Undo Insert".
- It takes the font size chosen for typing, but not Superscript or Subscript (H2 size24, L8 picture). Made Superscript afterwards, with the text around it, it moves up as text does (G2 sup).
- Its paragraph gets Keep on Same Page (G1, G2; the file's index). A horizontal line does not do that.
- The arrow keys step over it, Backspace deletes it ("Undo Typing"), Shift-Left selects it (it shows inverted), and Cut, Copy and Paste work as with text (G1 back, G2 arrows, copy, cut). Centred and justified lines treat it as a word (G2 center, justify).
- A picture that no longer fits on the line goes to the next one (G2 break). One wider than the column gets a line of its own, with the spaces after it hanging there, and runs on over the right margin (G1 wide).
- In a table's cell the cell is left chosen after the insertion, so that what is typed next replaces the picture (G2 cell). In a header it works as in the main text (G2 header).
- A click on it puts the insertion point beside it (G1 click).

## Line heights

With flexible spacing of S points, the picture's height is centred in S by itself, as the first character's font is ([layout.md](layout.md)), with nothing below the baseline: it reaches ⌊(S + height) / 2⌋ above the baseline, or its whole height if that is more. The line holds that and its text's part together. In a line of 16 points the picture of 60 gives 60 above the baseline and the text's 4 below it; a horizontal line of 9 points high gives lines of 16.

A line that holds nothing but a picture still has the part of its paragraph's mark, if it is the paragraph's last (G1 own). A picture raised with Superscript takes that room above.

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

View ▸ Hide Graphics shows every picture as an even grey box of the same size; the menu then says Show Graphics (G2 hide). Printing still draws the pictures.

## Horizontal lines

Format ▸ Insert Horizontal Line… asks for a Line and a Fill ([dialogs.md](dialogs.md)) and then inserts, in the selection's place, a Return, the line and another Return, all undone as one step, "Undo Insert" (H1 undo). In an empty paragraph too the first Return leaves that paragraph above the line.

- The line is as wide as from the first-line indent to the right margin (468 points in a new document, 396 with the indent at 2 inches; H2 indent1).
- In a table's cell it is 9 points narrower than the cell, 5 wider than the text: 225 in a cell of 234, and 147 in each of three cells of 156 (H2 cell, cells). On paper it ends 3 points before the cell's edge.
- It can be chosen, resized, copied and deleted as any picture.

The Line pop-up has 24 items: a hairline (a quarter of a point on paper, drawn as a line, whatever the Fill), one line of 1, 2, 3, 4, 8, 10, 12 or 14 points, seven kinds of two lines and seven of three, with several thicknesses and distances. Every item leaves 4 white rows above and below, so the pictures are 9 to 22 points high. The core's `graphic.rs` lists the rows of each. The dialog starts with the line of 1 point and keeps the last choice; the Fill is black at first; after it come QuickDraw patterns of 8 by 8 pixels, laid from the picture's top, and from the 22nd item on ornaments (more than 41 fills in all). The ornaments are artwork of WriteNow's; WriteThen offers the 21 patterns before them.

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

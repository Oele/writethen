# Ruler

Observed in WriteNow 4.0.2 on System 7.5.5, untitled document, default settings. Positions are in inches on the ruler (0 = left edge of the page; the default left page margin puts the text at 1"). On screen, 72 pixels are one inch.

## Layout

- The ruler sits above the document window. Inactive, it shows only the scale and the markers: the left-margin marker and first-line-indent marker together at 1", left tabs at 1.5", 2" and 6", and the right-margin marker at 7.5".
- The left-margin marker is an upward triangle; the first-line-indent marker is a small mark directly below it. (R1)

## Activation

- The first click on the ruler does not change anything: it activates the ruler and selects the paragraphs a ruler change would affect (with a caret in a paragraph: that paragraph). The ruler then grows a second row with the alignment buttons, the four tab wells, the line-spacing buttons, the line-spacing value and the Fixed/Flexible switch, and the Format, Custom, Font, Size and Style menus are disabled. (R1)
- A drag only changes the ruler once it is active. (R1)
- Inactive, the ruler is only its scale: a click at y 53, where the active ruler has its alignment buttons, falls on the window's title bar and does nothing (ST4 addruler, twice). The core takes clicks from y 41 down as the title bar's.
- A selection that ends at a paragraph's start, as a triple-click's does, does not bring that paragraph under the ruler: after a triple-click in the first of two paragraphs, the right-alignment button changed only the first (ST4b addruler).

- A click in the text makes the ruler inactive and puts the insertion point at the start of the first of its paragraphs. When the ruler is activated with the text's first paragraph under it, the window scrolls to the top of the page (US5 keymid, clickmid and keysel, whose pictures show it before the click; E1, E4, R1); with a later one it stays (R2 paste), and so it does with one in a cell below a line of text (T25 rulercell). Of a double click the first makes the ruler inactive and the second puts the insertion point where it was clicked: no word is selected (T25 rulerword, rulercell, each once). Typing does the same and goes in there; the paragraph shown as selected is not replaced (R2 typing).
- Select All while the ruler is active selects everything, and the ruler then applies to it (R2 tabsetall).

## Markers and tabs

What follows was measured in R2 (22 variants, once each: a new document of three paragraphs, the ruler active on the last), and the core replays all 22 to the same rulers.

- Dragging the first-line-indent marker moves only that marker; it may go left of the left margin. (R1, R2 firstleft)
- Dragging the left-margin marker moves the first-line-indent marker along with it. (R1)
- What is dragged moves as far as the pointer, and lands on the nearest sixteenth of an inch, rounded down to a whole point: 111 points became 112, 182 became 180 and 39 became 40 (snap, tabmove, rightpast). With Option held it stays where it is let go, to the point (snapoption, tabmoveoption).
- A margin dragged past the other one changes places with it: the left one let go at 558 points, past the right one at 540, left the margins at 540 and 558, the first line at 558, where the marker had taken it; the right one let go at 40, past the left one at 72, left them at 40 and 72, the first line still at 72 (leftpast, rightpast). The left margin can go to 0, the paper's edge (leftzero). In a table's cell the right edge is the cell's right line (T21 drag, [tables.md](tables.md), "Margins in a cell").
- A tab is dragged out of its well onto the scale, along it, or off it. Dropped on another tab it does not replace it: both stay, at the same place (tabonto, tabnewonto). It may stand right of the right margin (tabpast).

## Centimetres and Ruler Reduction

D3, each variant once.

- With centimetres chosen in WriteNow Preferences… the ruler has a number every centimetre and a tick every 2 millimetres, without a longer one halfway. What is dragged lands on the nearest millimetre, rounded down to a whole point. A millimetre is 2.8366 to 2.8367 points here, a hair more than the true 2.8346: 24 tabs let go at the paper's left half and the ticks up to the right edge all fit that (cm, cmgrid, cmgrid2).
- Page Setup's Ruler Reduction makes the ruler's inch longer, by as much as a page printed at that size shrinks: 72 points divided by 0.8 is 90 points at 80 %, 102.857 at 70 %. Ticks and the grid for what is dragged stay eighths and sixteenths of that inch, rounded down to whole points: at 70 % the fourteenth tick stands at 179 (ruler80, ruler70). A centimetre becomes longer in the same way (cm70). The text keeps its size.
- All rulers go along, in the text, headers, footers and in every style, so that a margin at 1 inch stays at 1 inch of the ruler: at 80 % the margins went from 72 to 90 points and the tabs from 108 to 135 (again). They stay whole points: at 70 % 171 became 242, 189 became 268 and 234 became 332, which is times 102 (102.857 rounded down) divided by 72, to the nearest point (mixed). From 70 % back to 100 % they were what they had been, and from there to 110 % they went by 65/72 (mixed). A new document's margins and tabs followed that rule through 13 values from 25 to 400, one after the other (clean1 to clean3).
- Reduce or Enlarge alone leaves the ruler as it is and makes the page wider or narrower (reduce).

## Line spacing

- The two buttons with lines take a point off the line spacing or add one (R2 lessspace, morespace: three clicks each). Held down, a button goes on after about half a second, five points a second: from 16 the spacing was 21 after 1.2 seconds, 23 after 1.6 and 24 when the button was let go (R4 hold, once each).
- The spacing stays between 1 and 127 points (R4 limits, once). OK in the dialog with 0 or with 128, 255 and more puts 1 or 127 in the field and leaves the dialog open. The button for less held down from 3 stopped at 1.
- A click on the value, 16 at first, opens a dialog, "Line spacing:" with the value selected, Cancel and OK (value; a double-click does the same). The Fixed/Flexible switch: F2.

## Undo

All changes made while the ruler is active are one step, "Undo Ruler Change": after an alignment and a line spacing, ⌘Z took back both (R2 undotwo), and made the ruler inactive. A tab and a margin are taken back alike (undotab, undoleft), and "Redo Ruler Change" puts them back (undo).

The alignment has keys, which the menus do not show and WriteNow's help does: ⇧⌘L left, ⇧⌘C centred, ⇧⌘R right and ⇧⌘J justified. They work without the ruler, on the paragraphs the selection touches, in a table's cell and a header too, and select them, with their marks: "x" typed next replaced the paragraph (US4 alignleft to alignhead, seven variants, each once; the core replays them). It is "Undo Ruler Change" too, one step for several of these keys in a row (US1 ncenter, ncenterright).

## Changing several paragraphs at once

With several paragraphs selected, the ruler shows the settings of the first one. Experiment R1 selects three paragraphs with left indents A = 0", B = 1", C = 0" (relative to the page margin) and drags the left-margin marker from 0" to 0.5":

| Modifier held during the drag | A | B | C |
|---|---:|---:|---:|
| none | 0.5" | 0.5" | 0.5" |
| Shift | 0.5" | 1" | 0.5" |
| Command | 0.5" | 1.5" | 0.5" |

- **No modifier:** the new value is applied to every selected paragraph.
- **Shift:** only paragraphs whose ruler is identical to the first paragraph's change.
- **Command:** every selected paragraph moves by the same distance, keeping their relative indents.

Run five times (three times on the first lab image, twice after its printer changed), identical results.

R3 (35 variants, once each) typed three paragraphs, gave the second a ruler of its own, selected everything and changed something. All of it follows from one rule: the change is made to the ruler shown, the first paragraph's, and the others follow it.

- **No modifier:** each paragraph gets the first one's new value of what was changed, and keeps the rest.
  - The left margin brings the first line along: a paragraph with a first line of its own loses it (plainfirst).
  - A tab moved, added or dragged off gives every paragraph all the first one's tabs (plaintab, plainnew, plainoff).
  - The spacing's buttons and its dialog set the value and leave each paragraph Fixed or Flexible (plainspace, plainmore, plainvalue). The switch sets the kind to the first one's new one and leaves each its value (plainfixed, plainflip).
  - Margins that change places do so for all: the right margin is then set too (plainpast).
  - Choosing what the first one has already still sets the others: left alignment (plainsame), a margin let go where it was (plainstay).
- **Shift** compares the whole ruler: a paragraph with one tab more, another alignment, spacing, spacing kind, first line or right margin stays as it is (shtab, shalign, shspace, shfixed, shfirst, shright; shsame changes all three). It works for tabs and buttons too (shtabdrag, shbutton).
- **Command** adds the first one's difference to the margins and the first line (cmdfirst, cmdright) and to the line spacing (cmdspace). They stop at the paper's edges, 0 and its width, each on its own (cmdoff, cmdswap, cmdhang), but not at each other: a left margin came to stand right of the right one (cmdpast). When the first one's margins change places, the others get the differences that makes (cmdswap). Tabs, alignment and Fixed/Flexible go as without a modifier (cmdtab, cmdalign, cmdfixed).
- **Shift and Command** together go as Shift alone (both).
- A spacing button held down goes on: five points in the time a drag of the harness takes, with Command or without (hold, cmdspace).
- ⌘Z takes a change of several paragraphs back in one step, together with what else was changed while the ruler was active (undo).

The core implements this in `core/src/ruler.rs` and replays R3's documents.

## Experiments

- R1: [experiments/R1-ruler-modifiers.sh](../experiments/R1-ruler-modifiers.sh)
- R2: [experiments/R2-ruler-more.sh](../experiments/R2-ruler-more.sh)
- R3: [experiments/R3-ruler-several.sh](../experiments/R3-ruler-several.sh)
- R4: [experiments/R4-spacing-buttons.sh](../experiments/R4-spacing-buttons.sh)
- D3: [experiments/D3-preferences.sh](../experiments/D3-preferences.sh)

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

- A click in the text makes the ruler inactive and puts the insertion point at the start of the first of its paragraphs. When that is the start of the text, the window scrolls to the top of the page (E1, E4); at the third paragraph it stayed (R2 paste). Typing does the same and goes in there; the paragraph shown as selected is not replaced (R2 typing).
- Select All while the ruler is active selects everything, and the ruler then applies to it (R2 tabsetall).

## Markers and tabs

What follows was measured in R2 (22 variants, once each: a new document of three paragraphs, the ruler active on the last), and the core replays all 22 to the same rulers.

- Dragging the first-line-indent marker moves only that marker; it may go left of the left margin. (R1, R2 firstleft)
- Dragging the left-margin marker moves the first-line-indent marker along with it. (R1)
- What is dragged moves as far as the pointer, and lands on the nearest sixteenth of an inch, rounded down to a whole point: 111 points became 112, 182 became 180 and 39 became 40 (snap, tabmove, rightpast). With Option held it stays where it is let go, to the point (snapoption, tabmoveoption).
- A margin dragged past the other one changes places with it: the left one let go at 558 points, past the right one at 540, left the margins at 540 and 558, the first line at 558, where the marker had taken it; the right one let go at 40, past the left one at 72, left them at 40 and 72, the first line still at 72 (leftpast, rightpast). The left margin can go to 0, the paper's edge (leftzero).
- A tab is dragged out of its well onto the scale, along it, or off it. Dropped on another tab it does not replace it: both stay, at the same place (tabonto, tabnewonto). It may stand right of the right margin (tabpast).

## Line spacing

- The two buttons with lines take a point off the line spacing or add one (R2 lessspace, morespace: three clicks each). Held down, a button goes on after about half a second, five points a second: from 16 the spacing was 21 after 1.2 seconds, 23 after 1.6 and 24 when the button was let go (R4 hold, once each).
- The spacing stays between 1 and 127 points (R4 limits, once). OK in the dialog with 0 or with 128, 255 and more puts 1 or 127 in the field and leaves the dialog open. The button for less held down from 3 stopped at 1.
- A click on the value, 16 at first, opens a dialog, "Line spacing:" with the value selected, Cancel and OK (value; a double-click does the same). The Fixed/Flexible switch: F2.

## Undo

All changes made while the ruler is active are one step, "Undo Ruler Change": after an alignment and a line spacing, ⌘Z took back both (R2 undotwo), and made the ruler inactive. A tab and a margin are taken back alike (undotab, undoleft), and "Redo Ruler Change" puts them back (undo).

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

## Open questions

- After the change in R1 the text is drawn about 80 px lower in the window than before. Why?

## Experiments

- R1: [experiments/R1-ruler-modifiers.sh](../experiments/R1-ruler-modifiers.sh)
- R2: [experiments/R2-ruler-more.sh](../experiments/R2-ruler-more.sh)
- R3: [experiments/R3-ruler-several.sh](../experiments/R3-ruler-several.sh)
- R4: [experiments/R4-spacing-buttons.sh](../experiments/R4-spacing-buttons.sh)

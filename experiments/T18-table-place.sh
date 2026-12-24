#!/bin/bash
# T18: what moves a table across the page. T7 showed that a table keeps its place when the margins of
# the paragraph above or below it change: the file gives it a ruler of its own. Each variant once
# after a fresh boot: "Alpha", a table of 3 columns and 2 rows after it with "x" in A1, "Bravo" after
# that; logged (docs/T18/<v>.log), photographed (T18-<v>-<step>, T18-<v>) and saved (<v>.wn).
#   center right justify   Alpha centred, right-aligned, justified before the table is made, and then its
#              first column removed, so that it has room to stand elsewhere
#   allright allcenter     the same with a left-aligned Alpha; everything selected, then the alignment
#   tobravo    selected from Alpha to right before Bravo, then right-aligned
#   allmargin allfirst     everything selected, the left margin's marker dragged to 2", the first line's
#   wideright widecenter   everything selected, the left margin at 2", so that the table is wider than its
#              room, then right-aligned, centred
#   allpaste   Alpha's margin at 2", Copy Ruler, everything selected, Paste Ruler
#   allstyle   everything selected, Header Style (centred)
#   copyall    a table at 2", everything copied and pasted after a line at 1"
#   cells cellsfirst       two cells copied, pasted in Bravo with its margin, or only its first line, at 2"
#   cellsmoved two cells of a table at 2" pasted in Bravo at 1"
#   cellsbody  Body Style's margin made 2" in its dialog, the last paragraph's put back at 1", and two cells
#              pasted there
#   totext     a table at 2" between lines at 1", Table to Text
#   convert convertfirst   two lines with their margin, or their first line, at 2", Text to Table
#   styleedit  Body Style's left margin made 2" in its dialog
#   reduction  a table at 2", Ruler Reduction 50% in Page Setup
#   backspace  a table at 2" and Bravo at 1": Backspace at Bravo's start
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T18
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; (unset M_LOG; m shot "T18-$name$1" > /dev/null); }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.6; done
  unset M_LOG
  step ''
  "$H/savedoc" "T18 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
# The first click on the ruler only activates it; leaving it scrolls the window to the top of the
# page, where the first line is at y 149 to 164 and a table after it from 165.
RULER='m click 300 30; sleep 0.8'
MARGIN="$RULER; m drag 73 36 145 36; sleep 0.8"
BACK="$RULER; m drag 145 36 73 36; sleep 0.8"
FIRST="$RULER; m drag 73 41 145 41; sleep 0.8"
LEAVE='m click 300 300; sleep 0.8; m key alt+Down; sleep 0.8'
MAKE='m key alt+shift+t; sleep 1.5; m dclick 368 331; m type 3; m key Tab; m type 2; m key Return; sleep 1'
TABLE="$MAKE; m type x; m click 300 560; sleep 0.8; m type Bravo; step -made"
NARROW='m click 120 91; sleep 0.6; m click 471 142; sleep 1; step -narrow; m click 300 560; sleep 0.8'
ALL='m key alt+a; sleep 0.8'
variant center 'm type Alpha; m key alt+shift+c; sleep 0.8' 'm key alt+Down' "$TABLE" "$NARROW"
variant right 'm type Alpha; m key alt+shift+r; sleep 0.8' 'm key alt+Down' "$TABLE" "$NARROW"
variant justify 'm type Alpha; m key alt+shift+j; sleep 0.8' 'm key alt+Down' "$TABLE" "$NARROW"
variant allright 'm type Alpha' "$TABLE" "$NARROW" "$ALL" 'm key alt+shift+r; sleep 0.8'
variant allcenter 'm type Alpha' "$TABLE" "$NARROW" "$ALL" 'm key alt+shift+c; sleep 0.8'
variant tobravo 'm type Alpha' "$TABLE" "$NARROW" 'm click 74 72; sleep 0.8; m sclick 70 130; sleep 0.5' 'm key alt+shift+r; sleep 0.8'
variant allmargin 'm type Alpha' "$TABLE" "$ALL" "$MARGIN" "$LEAVE"
variant allfirst 'm type Alpha' "$TABLE" "$ALL" "$FIRST" "$LEAVE"
variant wideright 'm type Alpha' "$TABLE" "$ALL" "$MARGIN" 'm key alt+shift+r; sleep 0.8' "$LEAVE"
variant widecenter 'm type Alpha' "$TABLE" "$ALL" "$MARGIN" 'm key alt+shift+c; sleep 0.8' "$LEAVE"
variant allpaste 'm type Alpha' "$TABLE" 'm click 300 72' "$MARGIN" 'm click 300 300; sleep 0.8' 'm click 300 157; sleep 0.8' 'm key alt+1; sleep 0.8' "$ALL" 'm key alt+2; sleep 0.8'
variant allstyle 'm type Alpha' "$TABLE" "$NARROW" "$ALL" 'm submenu 200 9 240 123 410 219; sleep 1'
variant copyall 'm type Alpha' "$MARGIN" "$LEAVE" "$TABLE" "$ALL" 'm key alt+c; sleep 1' 'm click 300 560' 'm key Return; m type Own' "$BACK" "$LEAVE" 'step -copied' 'm key alt+v; sleep 1.5'
variant cells 'm type Alpha' "$TABLE" "$MARGIN" 'm click 300 300; sleep 0.8' 'm drag 120 87 260 87; sleep 0.5; step -chosen' 'm key alt+c; sleep 1' 'm click 300 560' 'm key alt+v; sleep 1.5'
variant cellsfirst 'm type Alpha' "$TABLE" "$FIRST" 'm click 300 300; sleep 0.8' 'm drag 120 87 260 87; sleep 0.5; step -chosen' 'm key alt+c; sleep 1' 'm click 300 560' 'm key alt+v; sleep 1.5'
variant cellsmoved 'm type Alpha' "$MARGIN" "$LEAVE" "$TABLE" "$BACK" 'm click 300 300; sleep 0.8' 'm drag 180 87 300 87; sleep 0.5; step -chosen' 'm key alt+c; sleep 1' 'm click 300 560' 'm key alt+v; sleep 1.5'
variant cellsbody 'm type Alpha' "$TABLE" 'm key shift+alt+e; sleep 2; m click 260 173; m click 396 352; sleep 2' 'm drag 73 36 145 36; sleep 0.8' 'm key Return; sleep 1.5' 'm click 300 560; sleep 0.5; m click 300 30; sleep 0.8; m drag 145 36 73 36; sleep 0.8' 'm click 300 300; sleep 0.8; step -apart' 'm drag 180 87 300 87; sleep 0.5; step -chosen' 'm key alt+c; sleep 1' 'm click 300 560' 'm key alt+v; sleep 1.5'
variant totext 'm type Alpha' "$MARGIN" "$LEAVE" "$TABLE" "$BACK" 'm click 300 300; sleep 0.8' 'm click 300 157; sleep 0.8' "$BACK" 'm click 300 300; sleep 0.8' 'm click 200 87; sleep 0.5; step -apart' 'm menu 135 9 180 107; sleep 1.5'
variant convert 'm type Alpha; m key Tab; m type one; m key Return; m type Bravo; m key Tab; m type two; m key alt+a' "$MARGIN" "$LEAVE" "$ALL" 'm key alt+shift+t; sleep 1.5; m key Return; sleep 1.5'
variant convertfirst 'm type Alpha; m key Tab; m type one; m key Return; m type Bravo; m key Tab; m type two; m key alt+a' "$FIRST" "$LEAVE" "$ALL" 'm key alt+shift+t; sleep 1.5; m key Return; sleep 1.5'
variant styleedit 'm type Alpha' "$TABLE" 'm key shift+alt+e; sleep 2; m click 260 173; m click 396 352; sleep 2' 'm drag 73 36 145 36; sleep 0.8; step -dialog' 'm key Return; sleep 1; m key Return; sleep 1.5'
variant reduction 'm type Alpha' "$MARGIN" "$LEAVE" "$TABLE" 'm key alt+shift+u; sleep 3' 'm click 528 310; sleep 0.3; for i in 1 2 3 4; do m key BackSpace; done; m type 50; step -setup; m click 603 44; sleep 3; m key Return; sleep 1'
variant backspace 'm type Alpha' "$MARGIN" "$LEAVE" "$TABLE" "$BACK" "$LEAVE" 'm key alt+Left' 'm key BackSpace; sleep 1'
"$H/wn" stop > /dev/null

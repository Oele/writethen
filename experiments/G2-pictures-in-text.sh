#!/bin/bash
# G2: pictures among text. The pictures are G1's own: "box", 100 by 60 points, and "wide", 600
# by 40. Each variant after a fresh boot, logged (docs/G2/<v>.log), photographed (G2-<v>, and
# steps), saved (<v>.wn) and printed (<v>.ps):
#   two        "Alpha ", box, box, " bravo", wide: three pictures in one text
#   pages      "Alpha ", box, a page break, "bravo ", box
#   copy       "Alpha ", box; the box selected with Shift-Left (photographed), copied, pasted
#              twice at the end
#   cut        "Alpha ", box, "x"; the box selected, cut, and pasted before "Alpha"
#   center     "Alpha ", box, " bravo", then centred
#   justify    a paragraph of three lines with the box in the first, then justified
#   sup        "Alpha ", box, " bravo", all selected and Superscript
#   size24     "Alpha ", box, " bravo", all selected and 24 points
#   fixed      "Alpha ", box, Return, "bravo", the first line's spacing made fixed
#   hide       "Alpha ", box, " bravo", View > Hide Graphics (photographed), the View menu
#   cell       a table of 2 by 1, the box in its first cell, "x"
#   header     the box in a header
#   break      a line of text full but for 60 points, then the box: goes it to the next line?
#   arrows     "ab", box, "cd"; Left three times, "1"; Up, "2"; Down, "3"
#   dclick     "Alpha ", box, " bravo", a double click on the picture; x typed
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/G2
SHARED=$LAB/shared/G1
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "G2-$name-$1" > /dev/null; }
ONLY=" $* "
mkdir -p "$OUT"
"$PY" "$H/testpict" "$SHARED"
insert() { # insert NAME: the picture from the shared volume, in the Insert dialog
  (unset M_LOG; OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Unix:G1:$1" > /dev/null)
  printf 'insert\t%s\n' "$1" >> "$M_LOG"; sleep 2; step inserted
}
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "G2-$name" > /dev/null
  "$H/savedoc" "G2 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  "$H/printps" "G2 $name.ps" "$OUT/$name.ps" > /dev/null || echo "$name: not printed"
  echo "$name done"
}
RULER='m click 73 36; sleep 0.8'
ALL='m key alt+a'
START='m type "Alpha "; insert box; m type " bravo"'
variant two 'm type "Alpha "' 'insert box' 'insert box' 'm type " bravo"' 'insert wide' 'm type x'
variant pages 'm type "Alpha "' 'insert box' 'm key shift+alt+b' 'm type "bravo "' 'insert box' 'm type x'
variant copy 'm type "Alpha "' 'insert box' 'm key shift+Left' 'step selected' 'm key alt+c' 'm key Right' \
  'm key alt+v; sleep 1' 'm key alt+v; sleep 1'
variant cut 'm type "Alpha "' 'insert box' 'm type x' 'm key Left' 'm key shift+Left' 'm key alt+x; sleep 1' 'step gone' \
  'm key alt+Left' 'm key alt+v; sleep 1'
variant center "$START" "$RULER" 'm click 139 53; sleep 0.8' 'm click 300 300' 'm key alt+Down'
variant justify 'm type "Alpha bravo charlie "' 'insert box' \
  'm type " delta echo foxtrot golf hotel india juliett kilo lima mike november oscar papa quebec romeo sierra tango uniform victor whiskey xray yankee zulu alpha bravo charlie delta echo"' \
  "$RULER" 'm click 110 53; sleep 0.8' 'm click 300 300' 'm key alt+Down'
variant sup "$START" "$ALL" 'm key alt+h' 'm key Right'
variant size24 "$START" "$ALL" 'm menu 293 9 320 107' 'm key Right'
variant fixed 'm type "Alpha "' 'insert box' "$RULER" 'm click 442 53; sleep 0.8' 'step ruler' 'm click 300 300' 'm key alt+Down' 'm key Return' 'm type bravo'
variant hide "$START" 'm menu 382 9 400 155; sleep 1' 'step hidden' 'm hold 382 9 G2-hide-menu > /dev/null'
variant cell 'm key shift+alt+t; sleep 2; m type 2; m key Tab; m type 1; m key Return; sleep 2' 'insert box' 'm type x'
variant header 'm key alt+shift+h; sleep 2' 'insert box' 'm type x' 'step header' 'm key alt+d; sleep 1' 'm type Body'
variant break 'm type "Alpha bravo charlie delta echo foxtrot golf hotel india juliett kilo "' 'insert box' 'm type " lima"'
variant dclick "$START" 'm dclick 150 90; sleep 1' 'step chosen' 'm type x'
variant arrows 'm type ab' 'insert box' 'm type cd' 'm key Left' 'm key Left' 'm key Left' 'm type 1' 'step one' 'm key Up' 'm type 2' 'm key Down' 'm type 3'
"$H/wn" stop > /dev/null

#!/bin/bash
# T4h: when the choice of cells makes the table palette act on the whole table. In T4b to T4g
# every drag that went from one cell to its last choice in one change (pair, column, inner)
# let the Borders dialog change the lines round the chosen cells, and every one that passed
# another choice on the way (three, down, six, corner, row, fournone, nine) the table's own.
# Does a second change of the choice, then, do what an edit does? In a 3 by 3 table that
# WriteThen makes and WriteNow opens (as T4); after a fresh boot; each variant logged
# (docs/T4h/<v>.log), photographed before the last tool (T4h-<v>-chosen) and at the end
# (T4h-<v>), and saved (<v>.wn). "None": tool 9, None on the outer edges, OK.
#   jump       a press in A1, the mouse moved to C2 at once, a release; None. T4g six, a drag
#              over the same cells with stops, changed the table's edges
#   back       a drag from A1 to C1 and back to B1 in one press; None. The choice is T4d pair's
#   click2     a click in A1, a click in B2; None
#   click3     a click in A1, one in C3, one in B2; None
#   clickdrag  a click in C3, a drag from A1 to B1; None
#   sclick     a click in A1, a Shift-click in B2; None
#   pairadd    a drag from A1 to A2 (one change), tool 2: two rows, or as many as the table has?
#   threeadd   a drag from A1 to A3 (two changes), tool 2
#   rowadd     a drag from A2 to C2 (two changes), tool 2: one row or three?
#   pairdel    a drag from A1 to B1, tool 3 (T3e: a column for each chosen), or the alert that
#              the whole table goes? Cancel
#   keys       a click in A1, Tab, Tab (to C1); None
#   twice      a click in B2 and, two seconds later, another; None
#   outside    a click in A1, one below the table, one in B2; None
#   arrow      a click in B2, Left; None
#   textdrag   a drag over B2's own text; None
#   shiftin    a click in B2, a Shift-click in B2's text; None
#   click2add  a click in A1, a click in B2, tool 2: one row or three?
#   pairsplit  a drag from A1 to B1, tool 5: the two cells cut, or the table record?
#   arrow2     a click in B2, Left, Left; None
#   arrowadd   a click in B2, Left; tool 2
#   typed      a click in B2, "x" typed; None
#   shiftleft  a click in B2, Shift-Left; None
#   bold       a click in B2, Bold; None
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T4h
SHARED=$LAB/shared/T4h
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T4h-$name-$1" > /dev/null; }
style() { m pick 483 229 530 $((222 + 16 * ($1 - 1))); sleep 1; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
  cp "$LAB/sources/T4c/table3" "$SHARED/table"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table"; head -c 22 /dev/zero >> "$SHARED/.finf/table"
  "$H/opendoc" "Unix:T4h:table" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  m click 300 560; sleep 0.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T4h-$name" > /dev/null
  "$H/savedoc" "T4h $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf"
NONE='step chosen; m click 471 297; sleep 1.5; style 1; m click 468 322; sleep 1'
ADD='step chosen; m click 471 115; sleep 1'
variant jump 'm jump 120 91 420 112' "$NONE"
variant back 'm drag2 120 91 420 91 300 91' "$NONE"
variant click2 'm click 120 91' 'm click 300 112' "$NONE"
variant click3 'm click 120 91' 'm click 420 133' 'm click 300 112' "$NONE"
variant clickdrag 'm click 420 133' 'm drag 120 91 300 91' "$NONE"
variant sclick 'm click 120 91' 'm sclick 300 112' "$NONE"
variant pairadd 'm drag 120 91 120 112' "$ADD"
variant threeadd 'm drag 120 91 120 133' "$ADD"
variant rowadd 'm drag 120 112 420 112' "$ADD"
variant pairdel 'm drag 120 91 300 91' 'step chosen; m click 471 141; sleep 1.5; step deleted; m key alt+period; sleep 1'
variant keys 'm click 120 91' 'm key Tab' 'm key Tab' "$NONE"
variant twice 'm click 300 112' 'sleep 2; m click 300 112' "$NONE"
variant outside 'm click 120 91' 'm click 300 560' 'm click 300 112' "$NONE"
variant arrow 'm click 300 112' 'm key Left' "$NONE"
variant textdrag 'm drag 236 112 250 112' "$NONE"
variant shiftin 'm click 300 112' 'm sclick 237 112' "$NONE"
variant click2add 'm click 120 91' 'm click 300 112' "$ADD"
variant pairsplit 'm drag 120 91 300 91' 'step chosen; m click 471 193; sleep 1'
variant arrow2 'm click 300 112' 'm key Left' 'm key Left' "$NONE"
variant arrowadd 'm click 300 112' 'm key Left' "$ADD"
variant typed 'm click 300 112' 'm type x' "$NONE"
variant shiftleft 'm click 300 112' 'm key shift+Left' "$NONE"
variant bold 'm click 300 112' 'm key alt+b' "$NONE"
"$H/wn" stop > /dev/null

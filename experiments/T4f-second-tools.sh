#!/bin/bash
# T4f: what makes the table palette act on the whole table. In a table just inserted its
# tools did (T3c, T3f), in one WriteNow had opened they acted on the chosen cells (T3e); but
# after one use of the Borders dialog in an opened table, the next one with a single cell
# chosen was about the whole table (T4c again, neighbour). Here a first edit of B2 in the
# opened table, then a click in B2 and tool 2 (471,115): one row more if the tool goes by the
# chosen cell, three if by the table. Also what the Borders dialog keeps (T4c mixed: the top
# mark was still hollow the next time). In a 3 by 3 table that WriteThen makes and WriteNow
# opens (as T4), after a fresh boot; each variant logged (docs/T4f/<v>.log), photographed
# after some steps (T4f-<v>-<step>) and at the end (T4f-<v>), and saved (<v>.wn).
#   type2      "x" typed in B2, then tool 2
#   fill2      tool 8's dark red, then tool 2
#   add2       tool 2, then tool 2
#   border2    tool 9, the thick line, OK, then tool 2
#   ok2        tool 9, OK without a style, then tool 2
#   undo2      tool 9, the thick line, OK, Undo, then tool 2
#   corner     tool 9, the thick line, OK; a click in A1, tool 9, the double line, OK
#   marks      tool 9, a click on the top edge, Cancel; tool 9 again, Cancel
#   typeover   tool 9, the thick line, OK, "z" typed
#   filltype   tool 8's dark red, "z" typed
#   outside2   "x" typed in the paragraph below the table, then B2 and tool 2
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T4f
SHARED=$LAB/shared/T4f
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T4f-$name-$1" > /dev/null; }
style() { m pick 483 229 530 $((222 + 16 * ($1 - 1))); sleep 1; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
  cp "$LAB/sources/T4c/table3" "$SHARED/table3"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
  "$H/opendoc" "Unix:T4f:table3" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m click 300 560; sleep 0.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T4f-$name" > /dev/null
  "$H/savedoc" "T4f $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf"
B2='m click 300 112'
ROWS='m click 471 115; sleep 1'
RED='m pick 471 271 489 278; sleep 1'
BORDERS='m click 471 297; sleep 1.5'
OK='m click 468 322; sleep 1'
CANCEL='m click 396 322; sleep 1'
variant type2 "$B2" 'm type x' "$B2" "$ROWS" 'step rows'
variant fill2 "$B2" "$RED" "$B2" "$ROWS" 'step rows'
variant add2 "$B2" "$ROWS" "$B2" "$ROWS" 'step rows'
variant border2 "$B2" "$BORDERS" 'style 4' "$OK" "$B2" "$ROWS" 'step rows'
variant ok2 "$B2" "$BORDERS" "$OK" "$B2" "$ROWS" 'step rows'
variant undo2 "$B2" "$BORDERS" 'style 4' "$OK" 'm key alt+z' 'sleep 1' "$B2" "$ROWS" 'step rows'
variant corner "$B2" "$BORDERS" 'style 4' "$OK" 'm click 120 91' "$BORDERS" 'step dialog' 'style 5' "$OK"
variant marks "$B2" "$BORDERS" 'm click 381 195' "$CANCEL" "$BORDERS" 'step dialog' "$CANCEL"
variant typeover "$B2" "$BORDERS" 'style 4' "$OK" 'm type z' 'step typed'
variant filltype "$B2" "$RED" 'step filled' 'm type z' 'step typed'
variant outside2 'm click 300 560' 'm type x' "$B2" "$ROWS" 'step rows'
"$H/wn" stop > /dev/null

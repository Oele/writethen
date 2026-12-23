#!/bin/bash
# T3b: T3 again with a single cell chosen first. After Insert Table every cell stays selected
# for the palette's tools even while typing in the first (T3: adding columns was refused as
# too wide, removing one would delete the table, adding rows added two). Here a click in a
# cell comes first. Each variant after a fresh boot in a new document with a 2 by 2 table in
# the first format, logged (docs/T3b/<v>.log), photographed after each step and at the end
# after a click far below the text (T3b-<v>), and saved (<v>.wn).
#   tabend    a click in the last cell (B2, at 420,112), "B2", Tab, "Z"
#   add1 … add2    a click in A1 (100,91), "A1", then tool 1 (add a column, 471,89) or 2
#                  (add a row, 471,115)
#   del3 del4      the same with tool 3 (remove a column, 471,141) or 4 (a row, 471,167)
#   cut5 tool6     the same with tool 5 (scissors, 471,193) or 6 (471,219)
#   lines9         the same, then tool 9 (471,297) pressed, photographed and released
#   fill8          the same, then tool 8's palette (471,271), and the swatch at 489,278 chosen
#                  (the first of its second row, a dark red if it is laid out as the Color
#                  palette)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T3b
m() { "$H/m" "$@"; }
table() {
  m key alt+shift+t; sleep 1.5
  m dclick 368 331; sleep 0.3; m type 2; m key Tab; m type 2; sleep 0.3
  m key Return; sleep 2
}
step() { m move 790 590; sleep 0.5; m shot "T3b-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m click 300 560; sleep 0.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T3b-$name" > /dev/null
  "$H/savedoc" "T3b $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
A1='m click 100 91'
variant tabend table 'm click 420 112' 'm type B2' 'step typed' 'm key Tab' 'step tab' 'm type Z' 'step z'
variant add1 table "$A1" 'm type A1' 'step typed' 'm click 471 89' 'sleep 1' 'step clicked'
variant add2 table "$A1" 'm type A1' 'step typed' 'm click 471 115' 'sleep 1' 'step clicked'
variant del3 table "$A1" 'm type A1' 'step typed' 'm click 471 141' 'sleep 1' 'step clicked'
variant del4 table "$A1" 'm type A1' 'step typed' 'm click 471 167' 'sleep 1' 'step clicked'
variant cut5 table "$A1" 'm type A1' 'step typed' 'm click 471 193' 'sleep 1' 'step clicked'
variant tool6 table "$A1" 'm type A1' 'step typed' 'm click 471 219' 'sleep 1' 'step clicked'
variant lines9 table "$A1" 'm type A1' 'step typed' 'm popup 471 297 T3b-lines9-held' 'step clicked'
variant fill8 table "$A1" 'm type A1' 'step typed' 'm pick 471 271 489 278' 'sleep 1' 'step clicked'
"$H/wn" stop > /dev/null

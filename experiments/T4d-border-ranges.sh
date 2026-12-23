#!/bin/bash
# T4d: the Borders dialog (T4 to T4c) with several cells chosen, how near an edge a click must
# be, and the lines on paper. T4b fournone: None on the four outer edges of A1 to B2 took away
# only the top and left lines, though with one cell (B2) all four went; which lines of a range
# change? In a 3 by 3 table that WriteThen makes and WriteNow opens (as T4); after a fresh
# boot; each variant logged (docs/T4d/<v>.log), photographed after each step
# (T4d-<v>-<step>) and at the end (T4d-<v>), and saved (<v>.wn). Cell middles: A 120, B 300,
# C 420 across, rows 91, 112, 133 down. Styles as in T4b (1 None, 4 thick).
#   corner     a drag from B2 to C3, tool 9, None, OK
#   pair       a drag from A1 to B1, tool 9, None, OK
#   column     a drag from B1 to B2, tool 9, None, OK
#   fourthick  a drag from A1 to B2, tool 9, the thick line, OK
#   reach      B2, tool 9, clicks at growing distances from the top edge (y 195) and the left
#              one (x 321), photographed after each; Cancel
#   reach2     the same with the distances reach left open, 6 to 8 pixels from the picture's lines
#              (y 196, x 322)
#   print-<s>  T4b's saved table with style s (s2 hairline, s4 thick, s5 double, s6 dotted),
#              opened and printed (<v>.ps), not saved
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T4d
SHARED=$LAB/shared/T4d
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T4d-$name-$1" > /dev/null; }
style() { m pick 483 229 530 $((222 + 16 * ($1 - 1))); sleep 1; }
at() { m click "$1" "$2"; sleep 0.3; step "$1-$2"; }
ONLY=" $* "
wanted() { [ "$ONLY" = "  " ] || [[ "$ONLY" == *" $name "* ]]; }
open() {   # FILE: open a copy of it in a freshly started WriteNow
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$1" "$SHARED/table"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table"; head -c 22 /dev/zero >> "$SHARED/.finf/table"
  "$H/opendoc" "Unix:T4d:table" > /dev/null; sleep 2
}
variant() {
  local c; name=$1; shift
  wanted || return 0
  open "$LAB/sources/T4c/table3"
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m click 300 560; sleep 0.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T4d-$name" > /dev/null
  "$H/savedoc" "T4d $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
printed() {
  name=print-$1
  wanted || return 0
  open "$LAB/docs/T4b/$1.wn"
  "$H/printps" "T4d $1.ps" "$OUT/$name.ps" > /dev/null || echo "$name: no PostScript"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf"
TOOL='m click 471 297; sleep 1.5'
OK='m click 468 322; sleep 1'
variant corner 'm drag 300 112 420 133' "$TOOL" 'style 1' 'step styled' "$OK"
variant pair 'm drag 120 91 300 91' "$TOOL" 'style 1' 'step styled' "$OK"
variant column 'm drag 300 91 300 112' "$TOOL" 'style 1' 'step styled' "$OK"
variant fourthick 'm drag 120 91 300 112' "$TOOL" 'style 4' 'step styled' "$OK"
variant reach 'm click 300 112' "$TOOL" \
  'for d in 3 6 10 15 20; do at 381 $((195 + d)); done' 'for d in 4 8 12; do at 381 $((195 - d)); done' \
  'for d in 3 6 10 15 20; do at $((321 + d)) 238; done' 'for d in 4 8 12; do at $((321 - d)) 238; done' \
  'at 323 197' 'm click 396 322' 'sleep 1'
variant reach2 'm click 300 112' "$TOOL" \
  'for d in 6 7 8; do at 381 $((196 + d)); done' 'for d in 6 7 8; do at 381 $((196 - d)); done' \
  'for d in 6 7 8; do at $((322 + d)) 238; done' 'for d in 6 7 8; do at $((322 - d)) 238; done' \
  'm click 396 322' 'sleep 1'
for s in s2 s4 s5 s6; do printed "$s"; done
"$H/wn" stop > /dev/null

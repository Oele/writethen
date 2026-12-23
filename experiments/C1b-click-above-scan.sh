#!/bin/bash
# C1b: where a click above the main text starts to count (C1: at y 70 and 117 it did nothing,
# at 137 it put the insertion point at the start of the text). Each variant once, in a new
# document: "Alpha bravo.", the ruler on and off (the window then shows the top of the page,
# the first line's top at y 149), a click after "Alpha ", a click at x (125, or the first
# argument's X with X=…) and y = the variant's number, "X", saved. Logged
# (docs/C1b/y<n>.log, x<X>y<n>.log for another x). First run: y 62 to 112; second run: y 120
# to 146, and x 300 at y 137.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/C1b
m() { "$H/m" "$@"; }
X=125
if [[ "${1:-}" == X=* ]]; then X=${1#X=}; shift; fi
YS=${*:-62 66 74 80 88 96 104 112}
TAG=; [ "$X" = 125 ] || TAG=x$X
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
for y in $YS; do
  m new
  export M_LOG=$OUT/${TAG}y$y.log; : > "$M_LOG"
  m type 'Alpha bravo.'; sleep 0.5
  m click 73 36; sleep 0.8; m click 400 300; sleep 0.8
  m click 113 157; sleep 1
  m click "$X" "$y"; sleep 0.5
  m type X
  unset M_LOG
  "$H/savedoc" "C1b ${TAG}y$y" "$OUT/${TAG}y$y.wn" > /dev/null
  m close
  echo "${TAG}y$y saved"
done
"$H/wn" stop > /dev/null

#!/bin/bash
# T3d: the table palette's tools dragged into the table. Clicked (T3, T3b, T3c) they acted on
# the whole table whatever cells were chosen, and the scissors cut the table's rectangle at
# its middle: perhaps they are meant to be dragged to a place. Each variant after a fresh
# boot in a new document with a 3 by 3 table in the first format (as T3c: cell middles A 120,
# B 300, C 420 across, rows 91, 112, 133 down; tools at x 471, y 89 + 26 per tool), logged
# (docs/T3d/<v>.log), photographed before the release (T3d-<v>-over) and after it
# (T3d-<v>-tool), and at the end after a click far below the text (T3d-<v>), and saved
# (<v>.wn). An alert is left up (then nothing is saved).
#   addrow     tool 2 dragged to B2        delrow     tool 4 dragged to B2
#   addcol     tool 1 dragged to B2        delcol     tool 3 dragged to B2
#   cuth       tool 5 dragged to B2        cutv       tool 6 dragged to B2
#   cutline    tool 5 dragged to the line between rows 2 and 3 in B (300,122)
#   selrow     a drag from A2 to C2, then tool 4 dragged to B2
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T3d
m() { "$H/m" "$@"; }
table() {
  m key alt+shift+t; sleep 1.5
  m dclick 368 331; sleep 0.3; m type 3; m key Tab; m type 3; sleep 0.3
  m key Return; sleep 2
  m click 120 91; m type A1; m key Tab; m type B1; m key Tab; m type C1; m key Tab
  m type A2; m key Tab; m type B2; m key Tab; m type C2; m key Tab
  m type A3; m key Tab; m type B3; m key Tab; m type C3; sleep 0.5
}
step() { m move 790 590; sleep 0.5; m shot "T3d-$name-$1" > /dev/null; }
drag() { m dragshot 471 $((89 + 26 * ($1 - 1))) "$2" "$3" "T3d-$name-over" > /dev/null; sleep 1; }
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
  m move 790 590; sleep 0.5; m shot "T3d-$name" > /dev/null
  "$H/savedoc" "T3d $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
variant addrow table 'step table' 'drag 2 300 112' 'step tool'
variant delrow table 'drag 4 300 112' 'step tool'
variant addcol table 'drag 1 300 112' 'step tool'
variant delcol table 'drag 3 300 112' 'step tool'
variant cuth table 'drag 5 300 112' 'step tool'
variant cutv table 'drag 6 300 112' 'step tool'
variant cutline table 'drag 5 300 122' 'step tool'
variant selrow table 'm drag 120 112 420 112' 'step selected' 'drag 4 300 112' 'step tool'
"$H/wn" stop > /dev/null

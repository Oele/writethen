#!/bin/bash
# T3c: which cells the table palette's tools act on. T3 and T3b used a 2 by 2 table, where
# adding rows added two whatever was clicked, so this uses 3 by 3: columns at x 73, 228 and
# 383, rows at y 80, 101 and 122 (cell middles A 120, B 300, C 420 across, rows 91, 112, 133
# down; C is clicked left of the palette). Each variant after a fresh boot in a new document
# with that table in the first format, logged (docs/T3c/<v>.log), photographed after each
# step (T3c-<v>-<step>) and at the end after a click far below the text (T3c-<v>), and saved
# (<v>.wn). Tools at x 471, y 89 + 26 per tool.
#   click      a click in B2
#   drag       a drag from A1 to B2
#   out        a click below the table, then one in B2, then tool 2 (add rows)
#   addrow     a click in B2, then tool 2
#   dragrow    a drag from A2 to C2, then tool 2
#   delrow     a click in B2, tool 4 (remove rows), then Return for any alert
#   delcol     the same with tool 3 (remove columns)
#   addcol     a click in B2, tool 3, Return, then tool 1 (add columns)
#   split      a click in B2, then tool 5
#   merge      a drag from A1 to B1, then tool 6
#   tab        a click in C3, then Tab
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T3c
m() { "$H/m" "$@"; }
table() {
  m key alt+shift+t; sleep 1.5
  m dclick 368 331; sleep 0.3; m type 3; m key Tab; m type 3; sleep 0.3
  m key Return; sleep 2
}
step() { m move 790 590; sleep 0.5; m shot "T3c-$name-$1" > /dev/null; }
tool() { m click 471 $((89 + 26 * ($1 - 1))); sleep 1; }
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
  m move 790 590; sleep 0.5; m shot "T3c-$name" > /dev/null
  "$H/savedoc" "T3c $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
B2='m click 300 112'
variant click table 'step table' "$B2" 'step clicked'
variant drag table 'm drag 120 91 300 112' 'step dragged'
variant out table 'm click 300 300' 'step out' "$B2" 'step clicked' 'tool 2' 'step tool'
variant addrow table "$B2" 'tool 2' 'step tool'
variant dragrow table 'm drag 120 112 420 112' 'step dragged' 'tool 2' 'step tool'
variant delrow table "$B2" 'tool 4' 'step tool' 'm key Return' 'sleep 1' 'step ok'
variant delcol table "$B2" 'tool 3' 'step tool' 'm key Return' 'sleep 1' 'step ok'
variant addcol table "$B2" 'tool 3' 'm key Return' 'sleep 1' 'step removed' 'tool 1' 'step tool'
variant split table "$B2" 'tool 5' 'step tool'
variant merge table 'm drag 120 91 300 91' 'step dragged' 'tool 6' 'step tool'
variant tab table 'm click 420 133' 'm key Tab' 'step tab'
"$H/wn" stop > /dev/null

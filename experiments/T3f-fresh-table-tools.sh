#!/bin/bash
# T3f: what ends the state Insert Table leaves, in which the table palette's tools act on the
# whole table rather than on the chosen cells (T3c; in a table WriteNow opened from a file
# they act on the chosen cells, T3e). Each variant after a fresh boot in a new document with a
# 3 by 3 table in the first format (cell middles as in T3c: A 120, B 300, C 420 across, rows
# 91, 112, 133 down; tools at x 471, y 89 + 26 per tool), logged (docs/T3f/<v>.log),
# photographed after each step (T3f-<v>-<step>) and at the end after a click far below the
# text (T3f-<v>), and saved (<v>.wn). Tool 2 (add rows) after a click in B2 tells: one row
# below the second if the chosen cell counts, three below the table if the table does.
#   saved      the document saved first (Save As onto Macintosh HD), then B2, tool 2
#   window     a second new document opened and closed first, then B2, tool 2
#   twice      tool 2 first, then B2, tool 2 again
#   control    B2, tool 2, as T3c addrow
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T3f
m() { "$H/m" "$@"; }
table() {
  m key alt+shift+t; sleep 1.5
  m dclick 368 331; sleep 0.3; m type 3; m key Tab; m type 3; sleep 0.3
  m key Return; sleep 2
}
step() { m move 790 590; sleep 0.5; m shot "T3f-$name-$1" > /dev/null; }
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
  m move 790 590; sleep 0.5; m shot "T3f-$name" > /dev/null
  "$H/savedoc" "T3f $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
B2='m click 300 112'
variant control table "$B2" 'tool 2' 'step tool'
variant saved table '"$H/savedoc" "T3f first" "$OUT/saved-first.wn" > /dev/null' 'step saved' "$B2" 'tool 2' 'step tool'
variant window table 'm key alt+n' 'sleep 2' 'step second' 'm key alt+w' 'sleep 2' 'step back' "$B2" 'tool 2' 'step tool'
variant twice table 'tool 2' 'step first' "$B2" 'tool 2' 'step tool'
"$H/wn" stop > /dev/null

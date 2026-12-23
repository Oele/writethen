#!/bin/bash
# T1c: table geometry. Each variant after a fresh boot in a new document: Insert Table (⇧⌘T)
# with the given columns and rows (typed in the dialog's fields) and format (a click on its
# picture; none keeps the first, preselected), OK, then a click far below the text so that
# nothing in the table is selected. Logged (docs/T1c/<v>.log), photographed (T1c-<v>) and saved
# (<v>.wn); the 2 by 2 tables are also printed to PostScript (<v>.ps).
#   cols3 cols4 cols6 cols7 cols8    1 row of 3, 4, 6, 7, 8 columns, format 1
#   g1 … g8                          2 by 2 in format 1 to 8 (g1 without a click on format 1)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T1c
m() { "$H/m" "$@"; }
table() {
  m key alt+shift+t; sleep 1.5
  if [ -n "$1" ]; then m click "$1" "$2"; sleep 0.5; fi
  m dclick 368 331; sleep 0.3; m type "$3"; m key Tab; m type "$4"; sleep 0.3
  m key Return; sleep 1.5
}
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T1c-$name" > /dev/null
  if [[ "$name" == g* ]]; then
    "$H/printps" "T1c $name.ps" "$OUT/$name.ps" > /dev/null || echo "$name: no PostScript"
  fi
  "$H/savedoc" "T1c $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
for n in 3 4 6 7 8; do variant "cols$n" "table '' '' $n 1" 'm click 300 300'; done
variant g1 "table '' '' 2 2" 'm click 300 300'
for i in 1 2 3 4 5 6 7; do
  variant "g$((i + 1))" "table $((315 + 60 * (i % 4))) $((175 + 28 * (i / 4))) 2 2" 'm click 300 300'
done
"$H/wn" stop > /dev/null

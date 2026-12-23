#!/bin/bash
# T2: text in table cells, on screen and on paper. Each variant after a fresh boot in a new
# document: Insert Table (⇧⌘T) with columns and rows typed in the dialog and a format (a click on
# its picture; none keeps the first), OK, the steps, then a click far below the text so that
# nothing in the table is selected. Logged (docs/T2/<v>.log), photographed (T2-<v>), printed to
# PostScript (<v>.ps) and saved (<v>.wn).
#   text      2 by 2; "A1", Tab, "B1 holds a longer text that has to wrap in its cell, on and
#             on and on", Tab, "A2", Tab, "B2"
#   long      2 by 60; "first", then the click (does a table break across pages?)
#   heading   2 by 2 in format 6 (black first row); "Head", Tab, "x", Tab, "y"
#   tabend    2 by 2; "A1", Tab four times, "Z" (Tab past the last cell)
#   shifttab  2 by 2; "A1", Tab, "B1", ⇧Tab, "<" (back to the cell before)
#   f7big     3 by 3 in format 7; f8big in format 8 (their pictures merge the first column's
#             lower cells too)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T2
m() { "$H/m" "$@"; }
table() {
  m key alt+shift+t; sleep 1.5
  if [ -n "$1" ]; then m click "$1" "$2"; sleep 0.5; fi
  m dclick 368 331; sleep 0.3; m type "$3"; m key Tab; m type "$4"; sleep 0.3
  m key Return; sleep 2
}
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
  m move 790 590; sleep 0.5; m shot "T2-$name" > /dev/null
  "$H/printps" "T2 $name.ps" "$OUT/$name.ps" > /dev/null || echo "$name: no PostScript"
  "$H/savedoc" "T2 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
variant text "table '' '' 2 2" 'm type A1' 'm key Tab' \
  "m type 'B1 holds a longer text that has to wrap in its cell, on and on and on'" \
  'm key Tab' 'm type A2' 'm key Tab' 'm type B2'
variant long "table '' '' 2 60" 'm type first'
variant heading "table 375 203 2 2" 'm type Head' 'm key Tab' 'm type x' 'm key Tab' 'm type y'
variant tabend "table '' '' 2 2" 'm type A1' 'm key Tab Tab Tab Tab' 'm type Z'
variant shifttab "table '' '' 2 2" 'm type A1' 'm key Tab' 'm type B1' 'm key shift+Tab' "m type '<'"
variant f7big "table 435 203 3 3"
variant f8big "table 495 203 3 3"
"$H/wn" stop > /dev/null

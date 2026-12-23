#!/bin/bash
# T3: Tab past a table's last cell, step by step, and the table palette's nine tools. Each
# variant after a fresh boot in a new document with a 2 by 2 table in the first format
# (⇧⌘T, "2", Tab, "2", Return), logged (docs/T3/<v>.log), photographed after each step
# (T3-<v>-<step>) and at the end after a click far below the text (T3-<v>), and saved
# (<v>.wn).
#   tabend    "A1", then Tab once at a time, with a picture after each: 1 to 3 go to the next
#             cells, 4 goes past the last; then "Z"
#   tool1 … tool9   "A1", then a click on the palette's tool: 1 at 471,89 and the others 26
#             pixels below each other (the palette right of the table, T1); tools 8 and 9 look
#             like pop-up menus and are pressed, photographed and released instead
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T3
m() { "$H/m" "$@"; }
table() {
  m key alt+shift+t; sleep 1.5
  m dclick 368 331; sleep 0.3; m type 2; m key Tab; m type 2; sleep 0.3
  m key Return; sleep 2
}
step() { m move 790 590; sleep 0.5; m shot "T3-$name-$1" > /dev/null; }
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
  m move 790 590; sleep 0.5; m shot "T3-$name" > /dev/null
  "$H/savedoc" "T3 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
variant tabend table 'm type A1' 'step typed' \
  'm key Tab' 'step tab1' 'm key Tab' 'step tab2' 'm key Tab' 'step tab3' 'm key Tab' 'step tab4' \
  'm type Z' 'step z'
for i in 1 2 3 4 5 6 7; do
  variant "tool$i" table 'm type A1' 'step typed' "m click 471 $((89 + 26 * (i - 1)))" 'sleep 1' 'step clicked'
done
for i in 8 9; do
  variant "tool$i" table 'm type A1' 'step typed' "m popup 471 $((89 + 26 * (i - 1))) T3-tool$i-menu" 'sleep 1' 'step clicked'
done
"$H/wn" stop > /dev/null

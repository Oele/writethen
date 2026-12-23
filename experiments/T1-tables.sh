#!/bin/bash
# T1: tables (Format ▸ Insert Table, ⇧⌘T). In a fresh WriteNow, each variant in a new document,
# logged (docs/T1/<v>.log), photographed (T1-<v>; T1-<v>-dialog with the dialog set up) and
# saved (<v>.wn); `default` is also printed to PostScript (docs/T1/default.ps):
#   default   Insert Table with the dialog's defaults (the first format, 5 columns, 3 rows)
#   small     2 columns, 2 rows ("2", Tab, "2" typed in the fields)
#   f1 … f8   2 columns, 2 rows in each of the eight formats (D1: two rows of four pictures at
#             x 315, 375, 435, 495 and y 175, 203)
#   cells     2 by 2 in the first format; "A1", Tab, "B1", Tab, "A2", Tab, "B2"
#   cellret   2 by 2; "A1", Return, "more"
#   midtext   "The quick brown fox jumps.", ← 16 times (the insertion point after "quick "),
#             Insert Table 2 by 2
# Each variant after a fresh boot (the first run, with one boot for all, froze the Mac after f6's
# OK); give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T1
m() { "$H/m" "$@"; }
# The dialog: Columns selected on opening; Tab goes to Rows; Return is OK (D1).
table() {
  m key alt+shift+t; sleep 1.5
  if [ -n "${1:-}" ]; then m click "$1" "$2"; sleep 0.5; fi
  if [ -n "${3:-}" ]; then m dclick 368 331; sleep 0.3; m type "$3"; m key Tab; m type "$4"; sleep 0.3; fi
  m move 790 590; sleep 0.3; m shot "T1-$name-dialog" > /dev/null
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
  m move 790 590; sleep 0.5; m shot "T1-$name" > /dev/null
  if [ "$name" = default ]; then
    "$H/printps" "T1 default.ps" "$OUT/default.ps" > /dev/null || echo "default: no PostScript"
  fi
  "$H/savedoc" "T1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
variant default 'table'
variant small "table '' '' 2 2"
for i in 0 1 2 3 4 5 6 7; do
  variant "f$((i + 1))" "table $((315 + 60 * (i % 4))) $((175 + 28 * (i / 4))) 2 2"
done
variant cells "table '' '' 2 2" "m type A1" "m key Tab" "m type B1" "m key Tab" "m type A2" "m key Tab" "m type B2"
variant cellret "table '' '' 2 2" "m type A1" "m key Return" "m type more"
variant midtext "m type 'The quick brown fox jumps.'" \
  "m key Left Left Left Left Left Left Left Left Left Left Left Left Left Left Left Left" "table '' '' 2 2"
"$H/wn" stop > /dev/null

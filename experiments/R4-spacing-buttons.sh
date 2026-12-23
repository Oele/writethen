#!/bin/bash
# R4: the ruler's two buttons for a point less or more of line spacing, held down, and how small
# and large the spacing can get. "Alpha." and an active ruler; pictures R4-<variant>-<n>. Each after
# a fresh boot.
#   hold      the spacing at 16: the button for more held 1.2 seconds and photographed while down
#             (1), photographed once up (2); set to 16 again and held 1.6 seconds (3, 4); then the
#             button for less from 30, 1.2 seconds (5, 6)
#   limits    the values 1, 0, 100, 127, 128, 255, 256 and 999 typed in the "Line spacing:" dialog, a
#             picture after each OK (and ⌘. in case it was refused); from 3 the button for less held
#             down 1.6 seconds
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
: "${WRITETHEN_LAB:?}"
m() { "$H/m" "$@"; }
ONLY=" $* "
wanted() { [ "$ONLY" = "  " ] || [[ "$ONLY" == *" $1 "* ]]; }
begin() {
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  m type Alpha.; sleep 0.4; m click 150 30; sleep 0.8
}
value() { m click 405 53; sleep 1.2; m type "$1"; sleep 0.3; m key Return; sleep 1; }
if wanted hold; then
  begin
  m popup 377 53 R4-hold-1 > /dev/null; sleep 0.8; m shot R4-hold-2 > /dev/null
  value 16
  m dragshot 377 53 377 53 R4-hold-3 > /dev/null; sleep 0.8; m shot R4-hold-4 > /dev/null
  value 30
  m popup 356 53 R4-hold-5 > /dev/null; sleep 0.8; m shot R4-hold-6 > /dev/null
  echo "hold done"
fi
if wanted limits; then
  begin
  for v in 1 0 100 127 128 255 256 999; do
    value "$v"; m shot "R4-limits-$v" > /dev/null; m key alt+period; sleep 0.8
  done
  value 3; m dragshot 356 53 356 53 R4-limits-less > /dev/null; sleep 0.8; m shot R4-limits-end > /dev/null
  echo "limits done"
fi
"$H/wn" stop > /dev/null

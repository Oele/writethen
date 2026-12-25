#!/bin/bash
# ST14: what unit a style's definition has when WriteNow Preferences… has centimetres (ST6 had inches). Photos of
# the Paragraph Style dialog (New…), each with the end of the definition as well:
#   start      as it opens
#   left       the left margin dragged from its place at 1 inch to the ruler's 4 cm
#   reduced80  after Cancel and Page Setup's Ruler Reduction 80: the dialog as it opens
#   reduced70  the same with 70 after it
#   inches     after Cancel and inches chosen again, still at 70 %
# All after one boot, and that twice: ST14-1-<name> and ST14-2-<name>.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
: "${WRITETHEN_LAB:?}"
m() { "$H/m" "$@"; }
prefs() { m menu 53 9 80 283; sleep 2; m click "$1" 189; sleep 0.5; m click 535 367; sleep 1.5; }
photo() {
  m move 790 590; sleep 0.5; m shot "ST14-$run-$1" > /dev/null
  for _ in 1 2 3; do m click 613 340; sleep 0.3; done
  m move 790 590; sleep 0.5; m shot "ST14-$run-$1-end" > /dev/null
}
open() { m submenu 200 9 240 123 410 123; sleep 1.5; }
reduction() { # the first OK leaves Page Setup open (D3)
  m key alt+shift+u; sleep 3; m click 528 310; sleep 0.3
  m key BackSpace BackSpace BackSpace BackSpace; sleep 0.3; m type "$1"; sleep 0.3
  m click 603 44; sleep 2; m click 603 44; sleep 2
}
cancel() { m key alt+period; sleep 1; }
for run in 1 2; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  m close; m new; m type Alpha; sleep 0.3
  prefs 451
  open; photo start
  m drag 73 36 114 36; sleep 0.5; photo left
  cancel
  for percent in 80 70; do reduction $percent; open; photo "reduced$percent"; cancel; done
  prefs 380
  open; photo inches; cancel
  echo "run $run done"
done
"$H/wn" stop > /dev/null

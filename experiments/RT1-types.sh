#!/bin/bash
# RT1: which types File ▸ Open…, File ▸ Insert Document/Graphic… and Custom ▸ Import Styles… offer.
# Each dialog's type list is scrolled down with its arrow, photographed after every click
# (RT1-<dialog>-<n>), and closed with Command-period. All three in one run.
# Run twice; the first time each list was scrolled only as far as WordPerfect.
#   savetype   a document saved as RTF: its file type and creator (docs/RT1/savetype.txt)
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/RT1
m() { "$H/m" "$@"; }
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
types() { # types NAME X Y X2 Y2: the dialog of that menu item
  m menu "$2" "$3" "$4" "$5"; sleep 2.5
  m move 790 590; sleep 0.3; m shot "RT1-$1-0" > /dev/null
  for n in 1 2 3 4 5 6 7 8 9; do
    for _ in 1 2; do m click 445 399; sleep 0.4; done
    m move 790 590; sleep 0.3; m shot "RT1-$1-$n" > /dev/null
  done
  m key alt+period; sleep 1.2
}
types open 53 9 80 43
types insert 53 9 80 59
types import 200 9 240 203
m type 'Alpha'
"$H/savedoc" 'RT1 r' "$OUT/savetype.rtf" rtf > "$OUT/savetype.txt"
"$H/wn" stop > /dev/null

#!/bin/bash
# F5: where a WriteNow document keeps its Page Setup settings. Each variant is a new document
# with "Alpha bravo charlie.", one setting changed in File > Page Setup (LaserWriter 8 with
# WriteNow's own settings below), saved as WriteNow to $WRITETHEN_LAB/docs/F5/<variant>.wn.
# The dialog is photographed before OK (F5-<variant>). control and control2 change nothing,
# so what differs between them is not a setting. Give variant names as arguments to run only
# those.
#
#   startpage5   Starting Page Number 5
#   nofootnum    Auto-Number Footnotes off
#   footstart3   footnotes' Starting Number 3
#   hfheight     Set Header/Footer Height on, header 1.5 in., footer 0.5 in.
#   columns2     Number of Columns 2
#   binding      Binding Margins: left 0.5 in., right 0.25 in.
#   alternate    Binding Margins: Alternate on
#   fracwidths   Fractional Widths on
#   wrap36       Page Wrap Factor 36 pts.
#   reduction50  Ruler Reduction 50 %
#   reduce75     Reduce or Enlarge 75 %
#   landscape    Orientation: landscape
#
# Dialog coordinates on the 800x600 screen (from a screenshot): a field is edited by a click
# inside the right end of its box, Delete six times and typing. A click within about 3 pixels
# of a field's frame does not reach the field (the first run lost footstart3 that way).
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/F5
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.2; done; }
fld() { m click "$1" "$2"; sleep 0.3; k BackSpace BackSpace BackSpace BackSpace BackSpace BackSpace; m type "$3"; sleep 0.3; }
STARTPAGE="332 199"; FOOTSTART="322 240"; HEADER="266 286"; FOOTER="266 311"
COLUMNS="547 197"; LEFT="465 240"; RIGHT="585 240"; WRAP="498 287"; RULER="530 309"
REDUCE="396 121"
AUTONUM="165 221"; SETHF="165 263"; ALTERNATE="493 221"; FRACTIONAL="387 263"
LANDSCAPE="427 159"; OK="603 44"

ONLY=" $* "
variant() {
  local name=$1 c; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  m type 'Alpha bravo charlie.'; sleep 0.3
  k alt+shift+u; sleep 3
  for c in "$@"; do eval "$c"; sleep 0.3; done
  m move 790 590; sleep 0.3; m shot "F5-$name" > /dev/null
  m click $OK; sleep 2
  m move 790 590; sleep 0.3; m shot "F5-$name-ok" > /dev/null
  if "$H/savedoc" "F5 $name" "$OUT/$name.wn" > /dev/null; then
    m close
    echo "$name done"
  else
    m shot "F5-$name-fail" > /dev/null
    echo "$name: not saved (see F5-$name-ok and F5-$name-fail)"
    m key Escape; sleep 1; m key Return; sleep 1; m closeany || true
  fi
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant control
variant startpage5 'fld $STARTPAGE 5'
variant nofootnum 'm click $AUTONUM'
variant footstart3 'fld $FOOTSTART 3'
variant hfheight 'm click $SETHF' 'fld $HEADER 1.5' 'fld $FOOTER 0.5'
variant columns2 'fld $COLUMNS 2'
variant binding 'fld $LEFT 0.5' 'fld $RIGHT 0.25'
variant alternate 'm click $ALTERNATE'
variant fracwidths 'm click $FRACTIONAL'
variant wrap36 'fld $WRAP 36'
variant reduction50 'fld $RULER 50'
variant reduce75 'fld $REDUCE 75'
variant landscape 'm click $LANDSCAPE'
variant control2
"$H/wn" stop > /dev/null

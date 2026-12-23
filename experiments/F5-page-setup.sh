#!/bin/bash
# F5: where a WriteNow document keeps its Page Setup settings. Each variant is a new document
# with "Alpha bravo charlie.", one setting changed in File > Page Setup (LaserWriter 8 with
# WriteNow's own settings below), saved as WriteNow to $WRITETHEN_LAB/docs/F5/<variant>.wn.
# The dialog is photographed before OK (F5-<variant>) and after it (F5-<variant>-ok).
# control, control2 and control3 change nothing, so what differs between them is not a
# setting. Give variant names as arguments to run only those.
#
#   startpage5   Starting Page Number 5
#   nofootnum    Auto-Number Footnotes off
#   footstart3   footnotes' Starting Number 3
#   hfheight     Set Header/Footer Height on, header 1.5 in., footer 0.5 in.
#   columns2     Number of Columns 2
#   binding      Binding Margins: left 0.5 in., right 0.25 in.
#   alternate    Binding Margins: Alternate on
#   fracwidths   Fractional Widths on
#   wrap36       Page Wrap Factor 36 pts. (the dialog refuses it: OK selects the field)
#   reduction50  Ruler Reduction 50 % (refused the same way)
#   wrap12       Page Wrap Factor 12 pts.
#   reduction80  Ruler Reduction 80 %
#   reduce75     Reduce or Enlarge 75 %
#   landscape    Orientation: landscape
#   legal, a4, b5   Paper: US Legal, A4, B5
#   a4land       A4 and landscape
#
# Dialog coordinates on the 800x600 screen (from a screenshot): a field is edited by a click
# inside the right end of its box, Delete six times and typing. A click within about 3 pixels
# of a field's frame does not reach the field (the first run lost footstart3 that way).
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
PY=${WRITETHEN_PYTHON:-python3}
OUT=${WRITETHEN_LAB:?}/docs/F5
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.2; done; }
fld() { m click "$1" "$2"; sleep 0.3; k BackSpace BackSpace BackSpace BackSpace BackSpace BackSpace; m type "$3"; sleep 0.3; }
# Measured from the dialog's frames in a screenshot (the second run still missed the page wrap
# field and the Alternate box).
STARTPAGE="340 197"; FOOTSTART="322 240"; HEADER="264 286"; FOOTER="264 310"
COLUMNS="545 196"; LEFT="463 240"; RIGHT="583 240"; WRAP="520 286"; RULER="528 310"
REDUCE="394 121"
AUTONUM="165 222"; SETHF="165 264"; ALTERNATE="502 222"; FRACTIONAL="386 264"
LANDSCAPE="427 159"; PAPER="385 65"; OK="603 44"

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
  # Narrower columns bring an alert (the column width is now narrower; it suggests smaller
  # ruler margins), whose frame is a solid line at x 214. Its default button is OK.
  if [ "$("$PY" "$H/look" dark 214 150 215 330)" -ge 100 ]; then m key Return; sleep 1; fi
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
variant wrap12 'fld $WRAP 12'
variant reduction80 'fld $RULER 80'
variant reduce75 'fld $REDUCE 75'
variant landscape 'm click $LANDSCAPE'
variant legal 'm drag $PAPER 385 82'
variant a4 'm drag $PAPER 385 99'
variant b5 'm drag $PAPER 385 115'
variant a4land 'm drag $PAPER 385 99' 'm click $LANDSCAPE'
variant control2
variant control3
"$H/wn" stop > /dev/null

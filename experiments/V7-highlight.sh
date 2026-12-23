#!/bin/bash
# V7: the shape of the selection's highlight: over line ends, paragraph ends, indents, centred
# text, page ends and in cells.
#
# Each variant starts from a fresh boot in a new document with a long paragraph (three lines), a
# short one and an empty one. Log, document and screenshots (V7-<variant>.png) as in the other
# experiments, and where each row of pixels of the window is black (<variant>.rows, from
# harness/highlight), which the core's lab test compares with its own highlight. Give variant
# names as arguments to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/V7
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.4; m shot "V7-$name-$1" > /dev/null; "$PY" "$H/highlight" "V7-$name-$1" > "$OUT/$name-$1.rows"; }

ONLY=" $* "
variant() { # name, then the steps
  name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type 'The first paragraph is long enough to take three lines of this page, so that a selection can begin on one line, cover another as a whole and end on the third, which is what this is about.'
  m key Return; m type 'Short.'; m key Return; m key Return; m type 'Last.'; sleep 0.5
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.6; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "V7-$name" > /dev/null
  "$PY" "$H/highlight" "V7-$name" > "$OUT/$name.rows"
  "$H/savedoc" "V7 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
variant lines 'm drag 200 72 150 104'
variant within 'm drag 200 72 300 72'
variant lineend 'm drag 200 72 600 72'
variant pasttext 'm drag 80 120 300 120'
variant triple 'm tclick 100 120'
variant triplelong 'm tclick 100 88'
variant last 'm tclick 85 152'
variant all 'm key alt+a'
variant empty 'm drag 90 120 74 152'
variant emptyline 'm tclick 76 136'
variant shiftend 'm click 90 120' 'm key alt+shift+Right'
variant shiftdown 'm click 90 120' 'm key shift+Down'
variant cell 'm key Return' 'm key alt+shift+t; sleep 1; m dclick 368 331; m type 2; m key Tab; m type 2; m key Return; sleep 1' 'm type "A cell with more text than fits on one of its lines"' 'm drag 120 171 100 187'
# Where past the end of a paragraph, of a line and of a cell's text a drag takes the end along.
scan() { local x; for x in $3; do m drag "$1" "$2" "$x" "$2"; sleep 0.4; step "$x"; done; }
variant scan 'scan 80 120 "102 104 105 106 107 108 109 110 112 114 118 130"'
variant scanend 'scan 80 120 "115 116 117"' 'scan 80 152 "100 102 104 106 108 110 114 130"'
variant scanbig 'm key alt+a' 'm key BackSpace' 'm menu 293 9 320 107' 'm type Big' 'm key Return' 'm type x' 'scan 80 78 "112 114 116 118 120 122 124 126 128 130 132 134 138 142"'
variant scanline 'scan 200 72 "530 533 534 535 536 537 538 540 542 545 550"'
variant scancell 'm key Return' 'm key alt+shift+t; sleep 1; m dclick 368 331; m type 2; m key Tab; m type 2; m key Return; sleep 1' 'm type Short.' 'scan 85 171 "108 110 111 112 113 114 115 116 118 120 124 136"'
"$H/wn" stop > /dev/null

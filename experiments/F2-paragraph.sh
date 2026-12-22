#!/bin/bash
# F2: paragraph formatting (the ruler) in the file format.
#
# Each variant is a new document with one paragraph, "Alpha bravo charlie.", whose ruler is
# changed in one way: the ruler is activated with a first click (which selects the paragraph)
# and then changed. Saved as WriteNow and RTF to $WRITETHEN_LAB/docs/F2/<variant>.{wn,rtf},
# with a screenshot F2-<variant>.png taken while the ruler is still active. Give variant names
# as arguments to run only those.
#
# Ruler coordinates on an 800x600 screen: x = 1 + 72 * inches, the marker row at y = 36; the
# second row of the active ruler at y = 53 holds four alignment buttons (left, justify, center,
# right at x 80, 110, 139, 168),
# four tab wells (left, center, right, decimal at x 227, 251, 278, 299), two line-spacing
# buttons (x 356, 378), the spacing value and the Fixed/Flexible switch (x 442).
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/F2
m() { "$H/m" "$@"; }
x() { python3 -c "print(round(1 + 72 * $1))"; }   # ruler x for a position in inches

ONLY=" $* "
variant() { # name, then the actions on the active ruler
  local name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  m type 'Alpha bravo charlie.'; sleep 0.3
  m click 73 36; sleep 0.8               # activate the ruler; selects the paragraph
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m move 790 590; sleep 0.3; m shot "F2-$name" > /dev/null
  m click 400 300; sleep 0.5             # back into the text
  "$H/savedoc" "F2 $name" "$OUT/$name.wn" > /dev/null
  "$H/savedoc" "F2 $name r" "$OUT/$name.rtf" rtf > /dev/null
  m close
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close   # the untitled document WriteNow opens with: every variant starts from no window

variant plain
variant align1 'm click 80 53'
variant align2 'm click 110 53'
variant align3 'm click 139 53'
variant align4 'm click 168 53'
variant left150 "m drag 73 36 $(x 1.5) 36"
variant first150 "m drag 73 41 $(x 1.5) 41"
variant right700 "m drag $(x 7.5) 36 $(x 7) 36"
variant tableft300 "m drag 227 53 $(x 3) 36"
variant tabcenter300 "m drag 251 53 $(x 3) 36"
variant tabright300 "m drag 278 53 $(x 3) 36"
variant tabdecimal300 "m drag 299 53 $(x 3) 36"
variant tabremove150 "m drag $(x 1.5) 36 $(x 1.5) 100"
variant spacing1 'm click 356 53'
variant spacing2 'm click 378 53'
variant fixed 'm click 442 53'
"$H/wn" stop > /dev/null

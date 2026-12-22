#!/bin/bash
# L7: where text goes after centre, right and decimal tabs. Each variant is a new document:
# a first paragraph "Alpha bravo 1234.5678 X" at the left margin (to read where the ink of
# these characters starts, from their known positions), then a second paragraph whose ruler has the default stops at 1.5" and 2"
# dragged off and the variant's stops added, holding the variant's text. Screenshot
# L7-<variant>; saved as WriteNow to $WRITETHEN_LAB/docs/L7/<variant>.wn. Give variant names
# as arguments to run only those.
#
#   center3      centre stop at 3":            TAB "Alpha bravo"
#   right3       right stop at 3":             TAB "Alpha bravo"
#   decimal3     decimal stop at 3":           TAB "1234.5678"
#   decimalnone  decimal stop at 3":           TAB "Alpha bravo" (no decimal point)
#   center125    centre stop at 1.25":         TAB "Alpha bravo charlie" (wider than the room)
#   rightpast    right stop at 3":             "Alpha bravo charlie delta echo" TAB "X"
#   twostops     centre at 3", right at 5":    TAB "Alpha" TAB "bravo"
#
# Ruler: a click at (73, 36) activates it; the tab wells on its second row are left, centre,
# right and decimal at x 227, 251, 278, 299 (y 53); a stop is dragged from a well onto the
# scale (y 36) or off it (to y 100). Two clicks at (400, 300) go back into the text, at its
# end (spec/editing.md). x for a position in inches: 1 + 72 * inches.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/L7
m() { "$H/m" "$@"; }
x() { python3 -c "print(round(1 + 72 * $1))"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.2; done; }
stops() { # the ruler for the paragraph with the insertion point: defaults off, then "WELL INCHES"...
  m click 73 36; sleep 0.8
  m drag "$(x 1.5)" 36 "$(x 1.5)" 100; sleep 0.5
  m drag "$(x 2)" 36 "$(x 2)" 100; sleep 0.5
  while [ $# -gt 0 ]; do m drag "$1" 53 "$(x "$2")" 36; sleep 0.5; shift 2; done
  m click 400 300; sleep 0.5; m click 400 300; sleep 0.5
}

ONLY=" $* "
variant() { # name, then commands
  local name=$1 c; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  m type 'Alpha bravo 1234.5678 X'; m key Return; sleep 0.3
  for c in "$@"; do eval "$c"; sleep 0.2; done
  sleep 0.3; m click 400 72; sleep 0.3   # the insertion point to the end of the first line
  m move 790 590; sleep 0.3; m shot "L7-$name" > /dev/null
  "$H/savedoc" "L7 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant center3 'stops 251 3' 'k Tab' "m type 'Alpha bravo'"
variant right3 'stops 278 3' 'k Tab' "m type 'Alpha bravo'"
variant decimal3 'stops 299 3' 'k Tab' "m type '1234.5678'"
variant decimalnone 'stops 299 3' 'k Tab' "m type 'Alpha bravo'"
variant center125 'stops 251 1.25' 'k Tab' "m type 'Alpha bravo charlie'"
variant rightpast 'stops 278 3' "m type 'Alpha bravo charlie delta echo'" 'k Tab' "m type X"
variant twostops 'stops 251 3 278 5' 'k Tab' "m type Alpha" 'k Tab' "m type bravo"
"$H/wn" stop > /dev/null

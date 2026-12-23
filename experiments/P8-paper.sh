#!/bin/bash
# P8: pages on other paper. In P1 to P7 (US Letter, LaserWriter 8) a page's text window is the
# paper's height less the header and footer heights less 31 points, where 31 is perhaps the
# paper the LaserWriter cannot print on above (or below) its printable area. Each variant opens
# the same document of 100 one-line paragraphs "Line 001" … in Geneva 12 (written by
# WriteThen's writer) in a fresh WriteNow, changes one setting in File ▸ Page Setup
# (photographed before OK as P8-<variant>, after it as P8-<variant>-ok) and prints to
# PostScript ($WRITETHEN_LAB/docs/P8/<variant>.ps); nothing is saved:
#   letter     nothing changed (a control)
#   legal      Paper: US Legal
#   a4         Paper: A4
#   b5         Paper: B5
#   reduce75   Reduce or Enlarge 75 %
#   landscape  Orientation: landscape
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P8
SHARED=$LAB/shared/P8
SOURCES=$LAB/sources/P8
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.2; done; }
fld() { m click "$1" "$2"; sleep 0.3; k BackSpace BackSpace BackSpace BackSpace BackSpace BackSpace; m type "$3"; sleep 0.3; }
# The LaserWriter 8 Page Setup dialog on the 800x600 screen (F5): the Paper pop-up menu at
# 385,65 with US Letter, US Legal, A4 and B5 at y 65, 82, 99 and 115.
PAPER="385 65"; REDUCE="394 121"; LANDSCAPE="427 159"; OK="603 44"

VARIANTS=${*:-letter legal a4 b5 reduce75 landscape}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" -c "
import sys; open(sys.argv[1], 'w').write('\n'.join('Line %03d' % i for i in range(1, 101)))" "$SOURCES/lines100.txt"
"$HERE/target/release/examples/wnrewrite" "$SOURCES/lines100.txt" "$SOURCES/lines100"; rm "$SOURCES/lines100.txt"
printf 'nX^2nX^n\001\000' > "$SOURCES/.finf/lines100"; head -c 22 /dev/zero >> "$SOURCES/.finf/lines100"

for v in $VARIANTS; do
  case $v in
    letter) change=:;;
    legal) change="m drag $PAPER 385 82";;
    a4) change="m drag $PAPER 385 99";;
    b5) change="m drag $PAPER 385 115";;
    reduce75) change="fld $REDUCE 75";;
    landscape) change="m click $LANDSCAPE";;
  esac
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/lines100" "$SHARED/$v"; cp "$SOURCES/.finf/lines100" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P8:$v"
  sleep 3
  k alt+shift+u; sleep 3
  eval "$change"; sleep 1
  m move 790 590; sleep 0.3; m shot "P8-$v" > /dev/null
  m click $OK; sleep 3
  m move 790 590; sleep 0.3; m shot "P8-$v-ok" > /dev/null
  # Narrower paper brings an alert (F5: the column width is now narrower; it suggests smaller
  # ruler margins), whose frame is a solid line at x 214. Its default button is OK.
  if [ "$("$PY" "$H/look" dark 214 150 215 330)" -ge 100 ]; then m key Return; sleep 1; fi
  if "$H/printps" "P8 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null

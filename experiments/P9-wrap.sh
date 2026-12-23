#!/bin/bash
# P9: the Page Wrap Factor (File ▸ Page Setup, 24 pts. by default). In P1 to P8 a page's text
# window is the page's height less the header and footer heights less 31 points, whatever the
# paper and printer; a first look suggested 31 is the Page Wrap Factor plus 7. Each variant opens
# the same document of 100 one-line paragraphs "Line 001" … in Geneva 12 (written by
# WriteThen's writer) in a fresh WriteNow, changes one setting in File ▸ Page Setup
# (photographed before OK as P9-<variant>, after it as P9-<variant>-ok) and prints to
# PostScript ($WRITETHEN_LAB/docs/P9/<variant>.ps); then Go to Page… 2 (⇧⌘G) shows the second
# page's top on screen (P9-<variant>-page2). Nothing is saved. Variants: wrapN sets the Page
# Wrap Factor to N points and confirms "Are you sure you want to change the page wrap factor?"
# with its default button: wrap24 (unchanged, a control), wrap6, wrap12, wrap30, wrap48, wrap64,
# wrap65. By hand (once each) the dialog took 6 to 64 with that question and refused 0 to 5 and
# 66 and more, leaving the dialog open.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P9
SHARED=$LAB/shared/P9
SOURCES=$LAB/sources/P9
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.2; done; }
# The LaserWriter 8 Page Setup dialog on the 800x600 screen (F5): the Page Wrap Factor field.
# Its frame reaches x 530, its text only x 527: a click at 528 leaves the focus where it was.
WRAP="517 289"; OK="603 44"

VARIANTS=${*:-wrap24 wrap6 wrap12 wrap30 wrap48 wrap64 wrap65}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" -c "
import sys; open(sys.argv[1], 'w').write('\n'.join('Line %03d' % i for i in range(1, 101)))" "$SOURCES/lines100.txt"
"$HERE/target/release/examples/wnrewrite" "$SOURCES/lines100.txt" "$SOURCES/lines100"; rm "$SOURCES/lines100.txt"
printf 'nX^2nX^n\001\000' > "$SOURCES/.finf/lines100"; head -c 22 /dev/zero >> "$SOURCES/.finf/lines100"

for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/lines100" "$SHARED/$v"; cp "$SOURCES/.finf/lines100" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P9:$v"
  sleep 3
  k alt+shift+u; sleep 3
  # A single click puts the caret between the digits; a double-click selects the number.
  m dclick $WRAP; sleep 0.5; m type "${v#wrap}"; sleep 1
  m move 790 590; sleep 0.3; m shot "P9-$v" > /dev/null
  m click $OK; sleep 3
  m move 790 590; sleep 0.3; m shot "P9-$v-ok" > /dev/null
  # A changed factor brings "Are you sure you want to change the page wrap factor?"; its
  # default button is OK.
  if [ "$v" != wrap24 ]; then m key Return; sleep 3; m move 790 590; sleep 0.3; m shot "P9-$v-confirmed" > /dev/null; fi
  # A value Page Setup does not take leaves the dialog open; its left edge is dark at x 146.
  if [ "$("$PY" "$H/look" dark 146 100 152 330)" -ge 200 ]; then
    echo "$v: Page Setup still open"; k Escape; sleep 1; k Escape; sleep 1; continue
  fi
  if "$H/printps" "P9 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
  k shift+alt+g; sleep 1.5; m type 2; m key Return; sleep 2
  m move 790 590; sleep 0.3; m shot "P9-$v-page2" > /dev/null
done
"$H/wn" stop > /dev/null

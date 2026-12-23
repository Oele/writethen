#!/bin/bash
# P12: columns. Page Setup's Number of Columns is 1 in a new document; the file keeps it at
# 0x168 of the root's tail with the column width at 0x16a (spec/file-format.md). Each variant
# opens a document written by WriteThen's writer in a fresh WriteNow, sets Number of Columns
# in File ▸ Page Setup (photographed before OK as P12-<variant>, after it as P12-<variant>-ok),
# photographs the window at the document's top (P12-<variant>-top, after ten clicks on the
# scroll bar's up arrow) and prints to PostScript ($WRITETHEN_LAB/docs/P12/<variant>.ps).
# Nothing is saved.
#   lines2   100 one-line paragraphs "Line 001" … in Geneva 12, two columns
#   lines3   the same, three columns
#   text2    twelve paragraphs of the same 26 words, two columns, to see where lines break
#   text1    the same text in one column (a control)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P12
SHARED=$LAB/shared/P12
SOURCES=$LAB/sources/P12
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.2; done; }
shot() { m move 790 590; sleep 0.3; m shot "P12-$1" > /dev/null; }
# The LaserWriter 8 Page Setup dialog on the 800x600 screen (P9): the Number of Columns field
# (a double-click selects its number) and OK; the window's scroll bar's up arrow (V1).
COLUMNS="528 196"; OK="603 44"; UP="621 69"

VARIANTS=${*:-lines2 lines3 text2 text1}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" - "$SOURCES" <<'PYEOF'
import os, sys
out = sys.argv[1]
open(os.path.join(out, 'lines.txt'), 'w').write('\n'.join('Line %03d' % i for i in range(1, 101)))
words = ('Alpha bravo charlie delta echo foxtrot golf hotel india juliet kilo lima mike november '
         'oscar papa quebec romeo sierra tango uniform victor whiskey xray yankee zulu.')
open(os.path.join(out, 'text.txt'), 'w').write('\n'.join([words] * 12))
PYEOF
for src in lines text; do
  "$HERE/target/release/examples/wnrewrite" "$SOURCES/$src.txt" "$SOURCES/$src"; rm "$SOURCES/$src.txt"
  printf 'nX^2nX^n\001\000' > "$SOURCES/.finf/$src"; head -c 22 /dev/zero >> "$SOURCES/.finf/$src"
done

for v in $VARIANTS; do
  src=${v%[0-9]}; columns=${v#"$src"}
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$src" "$SHARED/$v"; cp "$SOURCES/.finf/$src" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P12:$v"
  sleep 3
  k alt+shift+u; sleep 3
  m dclick $COLUMNS; sleep 0.5; m type "$columns"; sleep 1
  shot "$v"
  m click $OK; sleep 3
  shot "$v-ok"
  # An alert (P8: the column width is narrower than it used to be) has its frame at x 214;
  # its default button is OK.
  if [ "$("$PY" "$H/look" dark 214 150 215 330)" -ge 100 ]; then k Return; sleep 1; shot "$v-alert-ok"; fi
  for _ in $(seq 1 10); do m click $UP; sleep 0.4; done
  shot "$v-top"
  if "$H/printps" "P12 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null

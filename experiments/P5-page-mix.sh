#!/bin/bash
# P5: pages of lines of different heights, and page breaks. P1 to P4 printed lines of one
# height each; there page breaks lie on a fixed grid in the main text's column and each page is
# centred between header and footer (spec/printing.md). Each variant is a document of 100
# one-line paragraphs "Line 001" … in Geneva, written by WriteThen's writer onto the shared
# volume, opened in a fresh WriteNow and printed to PostScript ($WRITETHEN_LAB/docs/P5/<v>.ps):
#   mixed     12 and 24 point in turn (lines of 16 and 28 points)
#   mixed3    9, 18 and 36 point in turn (16, 22 and 45)
#   break10   12 point, with a page break before Line 011
#   breaks    12 point, with page breaks before Line 011 and Line 051
#   break40   12 point, with a page break before Line 040, where the first page ends anyway
# The document is not saved. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P5
SHARED=$LAB/shared/P5
SOURCES=$LAB/sources/P5
m() { "$H/m" "$@"; }

VARIANTS=${*:-mixed mixed3 break10 breaks break40}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
for v in $VARIANTS; do
  "$PY" - "$SOURCES" "$v" <<'PYEOF'
import os, sys
out, v = sys.argv[1], sys.argv[2]
lines = []
for i in range(1, 101):
    line = 'Line %03d' % i
    if v == 'mixed':
        line = '%d|%s' % ((12, 24)[(i - 1) % 2], line)
    elif v == 'mixed3':
        line = '%d|%s' % ((9, 18, 36)[(i - 1) % 3], line)
    elif (v, i) in (('break10', 11), ('breaks', 11), ('breaks', 51), ('break40', 40)):
        line = '\f' + line
    lines.append(line)
open(os.path.join(out, v + '.txt'), 'w').write('\n'.join(lines))
open(os.path.join(out, '.finf', v), 'wb').write(b'nX^2nX^n' + b'\x01\x00' + b'\0' * 22)
PYEOF
  "$HERE/target/release/examples/wnrewrite" "$SOURCES/$v.txt" "$SOURCES/$v"; rm "$SOURCES/$v.txt"
done

for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P5:$v"
  sleep 3
  m move 790 590; sleep 0.3; m shot "P5-$v" > /dev/null
  if "$H/printps" "P5 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null

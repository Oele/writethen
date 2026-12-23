#!/bin/bash
# P3: where each page's text starts. In P1 and P2 the top of the first line on paper moved by a
# few points from page to page and from document to document (80, 84, 77, 73 points from the
# paper's top). Each variant is a document of N one-line paragraphs "Line 001" … in Geneva
# 12, written by WriteThen's writer onto the shared volume, opened in a fresh WriteNow and
# printed to PostScript ($WRITETHEN_LAB/docs/P3/lines<N>.ps), which gives every page's lines.
# The document is not saved (Save As removed long documents from the shared volume, P1).
# Give the numbers of lines to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P3
SHARED=$LAB/shared/P3
SOURCES=$LAB/sources/P3
m() { "$H/m" "$@"; }

COUNTS=${*:-1 8 20 21 22 30 38 39 40 41 50 60 61 77 78 79 80}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
for n in $COUNTS; do
  "$PY" - "$SOURCES" "$n" <<'PYEOF'
import os, sys
out, n = sys.argv[1], int(sys.argv[2])
open(os.path.join(out, 'lines%d.txt' % n), 'w').write('\n'.join('Line %03d' % i for i in range(1, n + 1)))
open(os.path.join(out, '.finf', 'lines%d' % n), 'wb').write(b'nX^2nX^n' + b'\x01\x00' + b'\0' * 22)
PYEOF
  "$HERE/target/release/examples/wnrewrite" "$SOURCES/lines$n.txt" "$SOURCES/lines$n"; rm "$SOURCES/lines$n.txt"
done

for n in $COUNTS; do
  name=lines$n
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$name" "$SHARED/$name"; cp "$SOURCES/.finf/$name" "$SHARED/.finf/$name"
  "$H/opendoc" "Unix:P3:$name"
  sleep 3
  m move 790 590; sleep 0.3; m shot "P3-$name" > /dev/null
  if "$H/printps" "P3 $name.ps" "$OUT/$name.ps"; then echo "$name printed"; else echo "$name: no PostScript"; fi
done
"$H/wn" stop > /dev/null

#!/bin/bash
# P10: footnotes that do not fit. In P10 a page's notes take their height off its text window,
# and a note that does not fit below its line moves to the next page's notes while the line
# stays. Variants written by WriteThen's writer are 100 one-line paragraphs "Line 001" … in
# Geneva 12, with footnotes made as WriteNow makes them (reference Geneva 10 superscript; the
# note's number Geneva 9 superscript, its text Geneva 10), one note paragraph a line:
#   bignote   a note of 30 paragraphs on Line 010
#   latebig   a note of 30 paragraphs on Line 030
#   hugenote  a note of 60 paragraphs on Line 010, taller than a page's window
#   every     a one-line note on each of Line 001 to Line 060
#   twobig    notes of 20 paragraphs on Line 010 and Line 012
# Each is opened in a fresh WriteNow and printed to PostScript ($WRITETHEN_LAB/docs/P10/<v>.ps);
# nothing is saved. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P10
SHARED=$LAB/shared/P10
SOURCES=$LAB/sources/P10
m() { "$H/m" "$@"; }

VARIANTS=${*:-bignote latebig hugenote every twobig}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
for v in $VARIANTS; do
  "$PY" - "$SOURCES/$v.txt" "$v" <<'PYEOF'
import sys
out, v = sys.argv[1], sys.argv[2]
def note(n, name):
    return '|'.join('%s, line %d.' % (name, i) for i in range(1, n + 1))
notes = {'bignote': {10: note(30, 'Note one')}, 'latebig': {30: note(30, 'Note one')},
         'hugenote': {10: note(60, 'Note one')},
         'every': {i: 'Note %d.' % i for i in range(1, 61)},
         'twobig': {10: note(20, 'Note one'), 12: note(20, 'Note two')}}[v]
open(out, 'w').write('\n'.join('Line %03d' % i + ('^' + notes[i] if i in notes else '') for i in range(1, 101)))
PYEOF
  "$HERE/target/release/examples/wnrewrite" "$SOURCES/$v.txt" "$SOURCES/$v"; rm "$SOURCES/$v.txt"
  printf 'nX^2nX^n\001\000' > "$SOURCES/.finf/$v"; head -c 22 /dev/zero >> "$SOURCES/.finf/$v"
done

for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P10:$v"
  sleep 3
  m move 790 590; sleep 0.3; m shot "P10-$v" > /dev/null
  if "$H/printps" "P10 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null

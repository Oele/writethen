#!/bin/bash
# P7: footnotes on paper. In P6 a one-line page with one footnote printed its text 3 points
# higher than a page without (77 points from the paper's top instead of 80), and the stretch
# from the text's top to the note's bottom lay centred on the paper. Variants written by
# WriteThen's writer are 100 one-line paragraphs "Line 001" … in Geneva 12, with footnotes made
# as WriteNow makes them (reference Geneva 10 superscript; the note's number Geneva 9
# superscript, its text Geneva 10):
#   note10    a footnote "Note one." on Line 010
#   notes3    footnotes on Line 010, Line 050 and Line 090
#   notes2    footnotes on Line 005 and Line 006
#   longnote  a five-paragraph footnote on Line 010
#   note39    a footnote on Line 039, the last line of the first page without notes
#   note38    a footnote on Line 038
# And F1's superscript document as WriteNow saved it: wnsuper.
# Each is opened in a fresh WriteNow and printed to PostScript ($WRITETHEN_LAB/docs/P7/<v>.ps);
# nothing is saved. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P7
SHARED=$LAB/shared/P7
SOURCES=$LAB/sources/P7
m() { "$H/m" "$@"; }

VARIANTS=${*:-note10 notes3 notes2 longnote note39 note38 wnsuper}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
for v in $VARIANTS; do
  if [[ $v == wnsuper ]]; then
    cp "$LAB/docs/F1/super.wn" "$SOURCES/$v"
  else
    "$PY" - "$SOURCES/$v.txt" "$v" <<'PYEOF'
import sys
out, v = sys.argv[1], sys.argv[2]
notes = {'note10': {10: 'Note one.'}, 'notes3': {10: 'Note one.', 50: 'Note two.', 90: 'Note three.'},
         'notes2': {5: 'Note one.', 6: 'Note two.'},
         'longnote': {10: 'Note one, a.|Note one, b.|Note one, c.|Note one, d.|Note one, e.'},
         'note39': {39: 'Note one.'}, 'note38': {38: 'Note one.'}}[v]
open(out, 'w').write('\n'.join('Line %03d' % i + ('^' + notes[i] if i in notes else '') for i in range(1, 101)))
PYEOF
    "$HERE/target/release/examples/wnrewrite" "$SOURCES/$v.txt" "$SOURCES/$v"; rm "$SOURCES/$v.txt"
  fi
  printf 'nX^2nX^n\001\000' > "$SOURCES/.finf/$v"; head -c 22 /dev/zero >> "$SOURCES/.finf/$v"
done

for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P7:$v"
  sleep 3
  m move 790 590; sleep 0.3; m shot "P7-$v" > /dev/null
  if "$H/printps" "P7 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null

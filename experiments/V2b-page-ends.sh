#!/bin/bash
# V2b: what the document window shows at the end of a page. V2 showed the header on the page
# in the document window. Documents written by WriteThen's writer as P6 and P7 wrote them: 100
# lines "Line 001" … in Geneva 12 with
#   hfpage  a header "Page #" and a footer "- # -" (# the page number field)
#   note10  a footnote "Note one." on Line 010
# Each is opened in a fresh WriteNow and photographed (V2b-<v>-<step>): p2 (after Go to Page…
# 2), p2up (six clicks on the up arrow above that, the first page's end and the second's top
# in view) and p2up12 (six more). Nothing is saved. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
SHARED=$LAB/shared/V2b
SOURCES=$LAB/sources/V2b
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.3; m shot "V2b-$1" > /dev/null; }
UP="621 69"
VARIANTS=${*:-hfpage note10}
mkdir -p "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
for v in $VARIANTS; do
  case $v in
    hfpage) opts=(--header "Page #" --footer "- # -"); notes='{}';;
    note10) opts=(); notes="{10: 'Note one.'}";;
  esac
  "$PY" -c "
import sys; notes = $notes
open(sys.argv[1], 'w').write('\n'.join('Line %03d' % i + ('^' + notes[i] if i in notes else '') for i in range(1, 101)))" \
    "$SOURCES/$v.txt"
  "$HERE/target/release/examples/wnrewrite" "${opts[@]}" "$SOURCES/$v.txt" "$SOURCES/$v"; rm "$SOURCES/$v.txt"
  printf 'nX^2nX^n\001\000' > "$SOURCES/.finf/$v"; head -c 22 /dev/zero >> "$SOURCES/.finf/$v"
done

for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:V2b:$v"
  sleep 3
  m key shift+alt+g; sleep 1.5; m type 2; m key Return; sleep 2
  shot "$v-p2"
  for _ in $(seq 1 6); do m click $UP; sleep 0.4; done
  shot "$v-p2up"
  for _ in $(seq 1 6); do m click $UP; sleep 0.4; done
  shot "$v-p2up12"
  echo "$v photographed"
done
"$H/wn" stop > /dev/null

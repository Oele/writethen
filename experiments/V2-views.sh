#!/bin/bash
# V2: headers, footers and footnotes in the document window, the View menu's Header/Footer
# View and Footnote View, and Print Preview. Documents written by WriteThen's writer as P6 and
# P7 wrote them: 100 lines "Line 001" … in Geneva 12 with
#   hf      a header "Header text" and a footer "Footer text" (four centred paragraphs each)
#   note10  a footnote "Note one." on Line 010
# Each is opened in a fresh WriteNow and photographed (V2-<v>-<step>): open, top (after ten
# clicks on the scroll bar's up arrow), viewmenu (the View menu held open), hfview (after View ▸
# Header/Footer View), notesview (after View ▸ Document View and View ▸ Footnote View), docview
# (after View ▸ Document View), preview (File ▸ Print Preview, ⇧⌘P), and after Command-period
# (unpreview). Nothing is saved. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
SHARED=$LAB/shared/V2
SOURCES=$LAB/sources/V2
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.3; m shot "V2-$1" > /dev/null; }
UP="621 69"
# The View menu's title, and its first three items' rows (spec/menus.md: Document View,
# Header/Footer View, Footnote View).
VIEW="382 9"; DOCVIEW="382 27"; HFVIEW="382 43"; NOTEVIEW="382 59"

VARIANTS=${*:-hf note10}
mkdir -p "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
for v in $VARIANTS; do
  case $v in
    hf) opts=(--header "Header text" --footer "Footer text"); notes='{}';;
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
  "$H/opendoc" "Unix:V2:$v"
  sleep 3
  shot "$v-open"
  for _ in $(seq 1 10); do m click $UP; sleep 0.4; done
  shot "$v-top"
  m hold $VIEW "V2-$v-viewmenu" > /dev/null; sleep 0.5
  m menu $VIEW $HFVIEW; sleep 2; shot "$v-hfview"
  m menu $VIEW $DOCVIEW; sleep 2
  m menu $VIEW $NOTEVIEW; sleep 2; shot "$v-notesview"
  m menu $VIEW $DOCVIEW; sleep 2; shot "$v-docview"
  m key shift+alt+p; sleep 4; shot "$v-preview"
  m key alt+period; sleep 2; shot "$v-unpreview"
  echo "$v photographed"
done
"$H/wn" stop > /dev/null

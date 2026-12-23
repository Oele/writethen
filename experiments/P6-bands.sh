#!/bin/bash
# P6: headers, footers, page numbers and footnotes on paper. Variants written by WriteThen's
# writer are 100 one-line paragraphs "Line 001" … in Geneva 12 with a header and a footer of
# four centred paragraphs, as WriteNow makes them (the header's text in its last paragraph,
# the footer's in its first; "#" is the page number field):
#   hf        header "Header text", footer "Footer text"
#   hfpage    header "Page #", footer "- # -"
#   hf6       six-paragraph header "H1" … "H6" and footer "F1" … "F6", taller than 65 points
# Variants made by WriteNow itself are F3's one-page documents, printed as saved:
#   wnheader wnfooter wnpagenum wnfootnote wntwonotes
# Each is opened in a fresh WriteNow and printed to PostScript ($WRITETHEN_LAB/docs/P6/<v>.ps);
# nothing is saved. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P6
SHARED=$LAB/shared/P6
SOURCES=$LAB/sources/P6
m() { "$H/m" "$@"; }

VARIANTS=${*:-hf hfpage hf6 wnheader wnfooter wnpagenum wnfootnote wntwonotes}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" -c "
import sys; open(sys.argv[1], 'w').write('\n'.join('Line %03d' % i for i in range(1, 101)))" "$SOURCES/lines100.txt"
for v in $VARIANTS; do
  case $v in
    hf) bands=(--header 'Header text' --footer 'Footer text');;
    hfpage) bands=(--header 'Page #' --footer '- # -');;
    hf6) bands=(--header 'H1|H2|H3|H4|H5|H6' --footer 'F1|F2|F3|F4|F5|F6');;
    wn*) cp "$LAB/docs/F3/${v#wn}.wn" "$SOURCES/$v";;
  esac
  if [[ $v != wn* ]]; then
    "$HERE/target/release/examples/wnrewrite" "${bands[@]}" "$SOURCES/lines100.txt" "$SOURCES/$v"
  fi
  printf 'nX^2nX^n\001\000' > "$SOURCES/.finf/$v"; head -c 22 /dev/zero >> "$SOURCES/.finf/$v"
done
rm "$SOURCES/lines100.txt"

for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P6:$v"
  sleep 3
  m move 790 590; sleep 0.3; m shot "P6-$v" > /dev/null
  if "$H/printps" "P6 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null

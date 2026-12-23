#!/bin/bash
# V6: the Even and Odd check boxes on a header's or footer's bar in Header/Footer View. A
# document written by WriteThen's writer, 100 lines "Line 001" … in Geneva 12 (three printed
# pages), is opened in a fresh WriteNow; with the insertion point at the start of the text:
#   both      Insert New Header (⇧⌘H), "Head", Document View (⌘D)
#   oddonly   ⇧⌘H, "Head", a click on Even (119,133), ⌘D
#   evenonly  ⇧⌘H, "Head", a click on Odd (177,133), ⌘D
#   pair      ⇧⌘H, "Odd head", a click on Even, ⌘D, ⇧⌘H, "Even head", a click on the second
#             header's Odd (177,227), ⌘D
#   footodd   Insert New Footer (⇧⌘F), "Foot", a click on its Even (119,68), ⌘D
# Header/Footer View is photographed after the clicks (V6-<v>), the document printed to
# docs/V6/<v>.ps and saved to docs/V6/<v>.wn. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
SHARED=$LAB/shared/V6
SOURCES=$LAB/sources/V6
OUT=$LAB/docs/V6
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.8; m shot "V6-$1" > /dev/null; }
VARIANTS=${*:-both oddonly evenonly pair footodd}
mkdir -p "$SHARED/.finf" "$SOURCES/.finf" "$OUT"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" -c "
import sys
open(sys.argv[1], 'w').write('\n'.join('Line %03d' % i for i in range(1, 101)))" "$SOURCES/lines.txt"
"$HERE/target/release/examples/wnrewrite" "$SOURCES/lines.txt" "$SOURCES/lines"; rm "$SOURCES/lines.txt"

HEADER='m key shift+alt+h; sleep 2'
FOOTER='m key shift+alt+f; sleep 2'
DOC='m key alt+d; sleep 2'
for v in $VARIANTS; do
  case $v in
    both) steps=("$HEADER" 'm type Head' 'shot both' "$DOC");;
    oddonly) steps=("$HEADER" 'm type Head' 'm click 119 133' 'shot oddonly' "$DOC");;
    evenonly) steps=("$HEADER" 'm type Head' 'm click 177 133' 'shot evenonly' "$DOC");;
    pair) steps=("$HEADER" "m type 'Odd head'" 'm click 119 133' "$DOC" "$HEADER" "m type 'Even head'"
      'm click 177 227' 'shot pair' "$DOC");;
    footodd) steps=("$FOOTER" 'm type Foot' 'm click 119 68' 'shot footodd' "$DOC");;
  esac
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/lines" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:V6:$v"
  sleep 3
  for c in "${steps[@]}"; do eval "$c"; sleep 0.5; done
  if "$H/printps" "V6 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
  m move 790 590; sleep 0.5
  "$H/savedoc" "V6 $v" "$OUT/$v.wn" > /dev/null
  echo "$v saved"
done
"$H/wn" stop > /dev/null

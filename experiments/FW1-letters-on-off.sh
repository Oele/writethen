#!/bin/bash
# FW1: Page Setup's Fractional Widths, off and on, in ordinary letters: where the lines break, and where every
# letter stands in the window and on paper. WriteThen writes the documents (experiments/fw-texts.py and
# core/examples/wnrewrite): FW1_FILES=1 does that and runs nothing. Each is opened in a freshly started
# WriteNow, photographed (FW1-<v>), saved with its line breaks (docs/FW1/<v>.txt) and as WriteNow (<v>.wn),
# and printed (<v>.ps). The document as WriteThen wrote it is <v>.own.
#   geneva newyork times helvetica courier monaco   a letter in 12 points, and its middle in 9 to 18
#   bars    rows of bars, which show where each character stands
#   set     justified, centred, right-aligned and tabbed lines
#   table   a table whose cells have lines that wrap
#   widths  one paragraph right-aligned in every font and eleven sizes: fw-widths.py adds up how wide it is
#   f-X     X with Fractional Widths on
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
REWRITE=${WNREWRITE:-$HERE/target/release/examples/wnrewrite}
OUT=$LAB/docs/FW1
SHARED=$LAB/shared/FW1
SOURCES=$LAB/sources/FW1
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
VARIANTS=${*:-geneva newyork times helvetica courier monaco bars set table widths f-geneva f-newyork f-times f-helvetica f-courier f-monaco f-bars f-set f-table}
if [ -n "${FW1_FILES:-}" ]; then
  "$PY" "$HERE/experiments/fw-texts.py" "$SOURCES"
  long="She has decided that she wants to play the violin, so I have been calling around to find out what it costs to rent one."
  echo "A table:" > "$SOURCES/table.txt"
  for v in $VARIANTS; do
    options=(--marks); case $v in f-*) options+=(--fractional);; esac
    case $v in *table) options+=(--table "3|$long|Times 12:$long|Helvetica 11:$long|Times 14:$long|Courier 12:$long|New York 12:$long");; esac
    "$REWRITE" "${options[@]}" "$SOURCES/${v#f-}.txt" "$OUT/$v.own"
  done
  exit
fi
for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$OUT/$v.own" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:FW1:$v" > /dev/null; sleep 3
  m move 790 590; sleep 0.5; m shot "FW1-$v" > /dev/null
  "$H/printps" "FW1 $v.ps" "$OUT/$v.ps" > /dev/null || echo "$v: not printed"
  "$H/savedoc" "FW1 $v t" "$OUT/$v.txt" textlb > /dev/null || echo "$v: no text"
  "$H/savedoc" "FW1 $v" "$OUT/$v.wn" > /dev/null || echo "$v: not saved"
  echo "$v done"
done
"$H/wn" stop > /dev/null

#!/bin/bash
# T23: does a row get another height when Page Setup's Fractional Widths goes on or off and a cell's text then takes
# another number of lines? The documents are WriteThen's: "above" and a table of 2 by 2 whose cell A1 has a text in
# Times 12 of one line without Fractional Widths and of two with them (`narrow` has them off, `wide` on). Each variant
# from a fresh boot, photographed (T23-<v>-<step>) and saved (docs/T23/<v>.wn):
#   on        narrow, Fractional Widths turned on
#   onundo    the same, then Undo
#   off       wide, Fractional Widths turned off
#   shown     narrow, the markers of a new header and footer put in "of" in A1, then View ▸ Show Markers, whose icons
#             take room
#   hidden    the same, then Hide Markers
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/T23
SHARED=$LAB/shared/T23
SOURCES=$LAB/sources/T23
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.5; m shot "T23-$name-$1" > /dev/null; }
turn() { # the LaserWriter 8 Page Setup dialog's Fractional Widths (P17)
  m key alt+shift+u; sleep 3; m click 386 264; sleep 0.5; shot setup; m click 603 44; sleep 3
  if [ "$("$PY" "$H/look" dark 214 150 215 330)" -ge 100 ]; then m key Return; sleep 1; fi
  shot turned
}
ONLY=" $* "
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
TABLE="2|Times 12:for them time them that plan plan plan little of|Times 12:b|Times 12:c|Times 12:d"
echo above > "$SOURCES/above.txt"
"$HERE/target/release/examples/wnrewrite" --table "$TABLE" "$SOURCES/above.txt" "$SOURCES/narrow"
"$HERE/target/release/examples/wnrewrite" --fractional --table "$TABLE" "$SOURCES/above.txt" "$SOURCES/wide"
variant() { # variant NAME SOURCE STEP...
  local c source; name=$1 source=$2; shift 2
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$source" "$SHARED/$name"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$name"; head -c 22 /dev/zero >> "$SHARED/.finf/$name"
  "$H/opendoc" "Unix:T23:$name" > /dev/null; sleep 3
  shot open
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  shot end
  "$H/savedoc" "T23 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
variant on narrow turn
variant onundo narrow turn 'm key alt+z'
variant off wide turn
HEAD=('m click 290 91' 'm key alt+shift+h; sleep 1.5' 'm type H' 'm key alt+d; sleep 1.5' 'm key alt+shift+f; sleep 1.5' 'm type F' 'm key alt+d; sleep 1.5' 'shot head' 'm key alt+y; sleep 1.5')
variant shown narrow "${HEAD[@]}"
variant hidden narrow "${HEAD[@]}" 'shot shown' 'm key alt+y; sleep 1.5'
"$H/wn" stop > /dev/null

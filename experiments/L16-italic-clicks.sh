#!/bin/bash
# L16: where clicks in and beside italic text put the insertion point, and what is highlighted
# there (L15: inside italic text the insertion point stands half the text's overhang further
# right, after its last character the whole). L15's document, opened after a fresh boot.
#   clicks18 clicks12   a click at each pixel through the italic word of the third line (Times
#              18, x 106 to 155) or the first (Geneva 12, x 94 to 131), photographed twice
#              half a blink apart ($WRITETHEN_LAB/shots/L16-<x>-{a,b}.png)
#   ranges     Shift-Right from the edges of the italic word of the third line: ranges
#              photographed (L16-range-<from>-<length>.png)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
SHARED=$LAB/shared/L16
SOURCES=$LAB/sources/L15
m() { "$H/m" "$@"; }
mkdir -p "$SHARED/.finf"
for v in ${*:-clicks18 clicks12 ranges}; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/lines" "$SHARED/lines"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/lines"; head -c 22 /dev/zero >> "$SHARED/.finf/lines"
  "$H/opendoc" "Unix:L16:lines" > /dev/null; sleep 3
  case $v in
    clicks18) at=$(seq 106 155) y=106 ;;
    clicks12) at=$(seq 94 131) y=74 ;;
    ranges) at= ;;
  esac
  for x in $at; do
    # A click elsewhere between, so that two never make a double click.
    m click 300 130; sleep 0.8; m click "$x" "$y"; sleep 0.3; m move 790 590; sleep 0.3
    m shot "L16-$v-$x-a" > /dev/null; sleep 0.53; m shot "L16-$v-$x-b" > /dev/null
  done
  if [ $v = ranges ]; then
    for r in '3 1' '4 1' '4 2' '4 3' '5 1' '5 2' '6 1' '6 2' '3 4' '3 5' '7 1'; do
      set -- $r
      m click 74 106; sleep 0.8
      for _ in $(seq "$1"); do m key Right; sleep 0.15; done
      for _ in $(seq "$2"); do m key shift+Right; sleep 0.15; done
      m move 790 590; sleep 0.5; m shot "L16-range-$1-$2" > /dev/null
    done
  fi
  echo "$v done"
done
"$H/wn" stop > /dev/null

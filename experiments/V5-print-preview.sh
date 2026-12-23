#!/bin/bash
# V5: Print Preview (File ▸ Print Preview, ⇧⌘P). A document written by WriteThen's writer: 100
# lines "Line 001" … in Geneva 12 with the header "Page #" and the footer "- # -" (# the page
# number field), three printed pages. Opened in a fresh WriteNow, then photographed
# (V5-<step>) after each of:
#   one       ⇧⌘P
#   two       a click on Views' second icon (747,53: two pages)
#   many      a click on Views' third icon (769,53)
#   facing    a click on Facing (720,84)
#   onepage   a click on Views' first icon (724,53)
#   unfacing  a click on Facing again
#   zoom1     a click with the magnifier (the tool chosen at first) at 345,200 on the page
#   zoom2     another click there
#   hand      a click on Tools' second icon (747,138: the hand)
#   dragged   a drag with it from 345,300 to 345,200
#   tool3     a click on Tools' third icon (769,138)
#   next      a click on the scroll bar's down arrow (695,590)
#   done      a click on Done (746,548)
# Nothing is saved.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
SHARED=$LAB/shared/V5
SOURCES=$LAB/sources/V5
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.8; m shot "V5-$1" > /dev/null; }
v=hfpage
mkdir -p "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" -c "
import sys
open(sys.argv[1], 'w').write('\n'.join('Line %03d' % i for i in range(1, 101)))" "$SOURCES/$v.txt"
"$HERE/target/release/examples/wnrewrite" --header "Page #" --footer "- # -" "$SOURCES/$v.txt" "$SOURCES/$v"
rm "$SOURCES/$v.txt"
printf 'nX^2nX^n\001\000' > "$SOURCES/.finf/$v"; head -c 22 /dev/zero >> "$SOURCES/.finf/$v"

"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
"$H/opendoc" "Unix:V5:$v"
sleep 3
m key shift+alt+p; sleep 5; shot one
m click 747 53; sleep 4; shot two
m click 769 53; sleep 4; shot many
m click 720 84; sleep 4; shot facing
m click 724 53; sleep 4; shot onepage
m click 720 84; sleep 4; shot unfacing
m click 345 200; sleep 4; shot zoom1
m click 345 200; sleep 4; shot zoom2
m click 747 138; sleep 1; shot hand
m drag 345 300 345 200; sleep 3; shot dragged
m click 769 138; sleep 1; shot tool3
m click 695 590; sleep 4; shot next
m click 746 548; sleep 3; shot done
"$H/wn" stop > /dev/null
echo done

#!/bin/bash
# V9: Print Preview's grids and what it opens with. Documents of lines "Line 001" … with the
# header "Page #", as in V8, of 5 to 110 printed pages (most of 12), opened in a fresh WriteNow,
# then the steps below, each followed by a picture (V9-<variant>-<n>).
#   p5 p7 p30 p60 p110   ⇧⌘P and many pages; Facing
#   p20       ⇧⌘P and many pages; the down arrow; Facing; the down arrow
#   p50       ⇧⌘P and many pages; the down arrow; the scroll bar's grey area; End; Facing
#   one       12 pages: Facing with one page; the down arrow; the grey area; End; Facing off
#   turn      12 pages: the down arrow; two pages; End; one page; many pages; one page
#   end2      12 pages: two pages; Facing; End; Home
#   zoommany  12 pages: many pages; the magnifier at 420,300 (page 7); a click there; one page
#   gomany    12 pages: many pages; the third tool; a click with it at 420,300 (page 7)
#   gotwo     12 pages: two pages; the down arrow; the third tool; a click with it at 500,300
#   at3       12 pages, the insertion point on page 3 (two pages down in the window, a click):
#             ⇧⌘P; Done
#   zoomkeys  12 pages: the magnifier at 345,100; Page Down; End; Home; the grey area twice more
#   zoommid   12 pages: the magnifier at 345,250; a click; the magnifier at 200,330; a click; two
#             pages; the magnifier at 420,300 on the right one
#   grey      12 pages: a click with the magnifier on the grey at 60,300; with the third tool there
#   again     12 pages: two pages, Facing, the hand's neighbour tool, Done; ⇧⌘P again
# Give variant names to run only those. Nothing is saved.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
SHARED=$LAB/shared/V9
SOURCES=$LAB/sources/V9
m() { "$H/m" "$@"; }
mkdir -p "$SHARED/.finf" "$SOURCES"
ONLY=" $* "
variant() { # name, lines of text, steps
  local c n=0 name=$1 lines=$2; shift 2
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  for n in $(seq -w 1 "$lines"); do echo "Line $n"; done > "$SOURCES/$name.txt"
  "$HERE/target/release/examples/wnrewrite" --header "Page #" "$SOURCES/$name.txt" "$SOURCES/$name"
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$name" "$SHARED/$name"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$name"; head -c 22 /dev/zero >> "$SHARED/.finf/$name"
  "$H/opendoc" "Unix:V9:$name" > /dev/null || echo "$name: opendoc"
  sleep 3; n=0
  for c in "$@"; do
    n=$((n + 1))
    eval "$c" || { echo "$name: stopped at: $c"; break; }
    sleep 4; m move 790 590; sleep 0.5; m shot "V9-$name-$n" > /dev/null
  done
  echo "$name done"
}
SHOW='m key shift+alt+p; sleep 4'; DOWN='m click 692 566'; GREY='m click 692 400'
ONE='m click 724 61'; TWO='m click 747 61'; MANY='m click 769 61'; FACING='m click 720 84'
THIRD='m click 769 138'
variant p5 190 "$SHOW; $MANY" "$FACING"
variant p7 265 "$SHOW; $MANY" "$FACING"
variant p30 1165 "$SHOW; $MANY" "$FACING"
variant p60 2335 "$SHOW; $MANY" "$FACING"
variant p110 4280 "$SHOW; $MANY" "$FACING"
variant p20 770 "$SHOW; $MANY" "$DOWN" "$FACING" "$DOWN"
variant p50 1950 "$SHOW; $MANY" "$DOWN" "$GREY" 'm key End' "$FACING"
variant one 440 "$SHOW; $FACING" "$DOWN" "$GREY" 'm key End' "$FACING"
variant turn 440 "$SHOW; $DOWN" "$TWO" 'm key End' "$ONE" "$MANY" "$ONE"
variant end2 440 "$SHOW; $TWO; sleep 2; $FACING" 'm key End' 'm key Home'
variant zoommany 440 "$SHOW; $MANY" 'm click 420 300' 'm click 420 300' "$ONE"
variant gomany 440 "$SHOW; $MANY" "$THIRD" 'm click 420 300'
variant gotwo 440 "$SHOW; $TWO; sleep 2; $DOWN" "$THIRD" 'm click 500 300'
variant at3 440 'm key Next; sleep 1; m key Next; sleep 1; m key Next; sleep 1; m key Next; sleep 1; m click 150 300' "$SHOW" 'm click 746 566'
variant zoomkeys 440 "$SHOW; m click 345 100" 'm key Next' 'm key End' 'm key Home' "$GREY" "$GREY"
variant zoommid 440 "$SHOW; m click 345 250" 'm click 345 250' 'm click 200 330' 'm click 200 330' "$TWO" 'm click 420 300'
variant grey 440 "$SHOW; m click 60 300" "$THIRD; sleep 1; m click 60 300"
variant again 440 "$SHOW; $TWO; sleep 2; $FACING; sleep 2; $THIRD" 'm click 746 566' "$SHOW"
"$H/wn" stop > /dev/null

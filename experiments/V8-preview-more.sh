#!/bin/bash
# V8: Print Preview beyond V5: a document of 440 lines "Line 001" … with the header "Page #",
# twelve printed pages, opened in a fresh WriteNow, then ⇧⌘P and the steps below, each followed by
# a picture (V8-<variant>-<n>; -0 right after ⇧⌘P).
#   scroll    the scroll bar's down arrow twice, its grey area below the box, the up arrow; its box
#             dragged down 200 pixels
#   keys      Page Down, End, Home, Down, Page Up
#   two       two pages; the down arrow, the grey area; Facing; the down arrow
#   many      many pages; the down arrow; Facing
#   hand      a click with the magnifier at 345,400; the hand; a drag with it from 345,400 to
#             345,200; one from 345,200 to 445,300; the down arrow; the grey area
#   place     a click with the magnifier at 200,500 (what comes under the pointer)
#   goto      the magnifier at 345,400; the third tool; a click with it at 150,300; "#" typed
#   gotofar   the scroll bar's grey area twice; the third tool; a click with it at 345,300; "#"
#   done      the down arrow twice, Done; "#" typed
#   return    the down arrow, Return; "#" typed
#   print     Print; Command-period
# Give variant names to run only those. Nothing is saved.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
SHARED=$LAB/shared/V8
SOURCES=$LAB/sources/V8
m() { "$H/m" "$@"; }
mkdir -p "$SHARED/.finf" "$SOURCES"
if [ ! -f "$SOURCES/long" ]; then
  for n in $(seq -w 1 440); do echo "Line $n"; done > "$SOURCES/long.txt"
  "$HERE/target/release/examples/wnrewrite" --header "Page #" "$SOURCES/long.txt" "$SOURCES/long.$$"
  mv "$SOURCES/long.$$" "$SOURCES/long"
fi
ONLY=" $* "
variant() {
  local c n=0 name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/long" "$SHARED/long"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/long"; head -c 22 /dev/zero >> "$SHARED/.finf/long"
  "$H/opendoc" "Unix:V8:long" > /dev/null || echo "$name: opendoc"
  sleep 3; m key shift+alt+p; sleep 6; m move 790 590; m shot "V8-$name-0" > /dev/null
  for c in "$@"; do
    n=$((n + 1))
    eval "$c" || { echo "$name: stopped at: $c"; break; }
    sleep 4; m move 790 590; sleep 0.5; m shot "V8-$name-$n" > /dev/null
  done
  echo "$name done"
}
DOWN='m click 692 566'; GREY='m click 692 400'
variant scroll "$DOWN" "$DOWN" "$GREY" 'm click 692 37' 'm drag 692 110 692 310'
variant keys 'm key Next' 'm key End' 'm key Home' 'm key Down' 'm key Prior'
variant two 'm click 747 61' "$DOWN" "$GREY" 'm click 720 84' "$DOWN"
variant many 'm click 769 61' "$DOWN" 'm click 720 84'
variant hand 'm click 345 400' 'm click 747 138' 'm drag 345 400 345 200' 'm drag 345 200 445 300' "$DOWN" "$GREY"
variant place 'm click 200 500'
variant goto 'm click 345 400' 'm click 769 138' 'm click 150 300' 'm type "#"'
variant gotofar "$GREY" "$GREY" 'm click 769 138' 'm click 345 300' 'm type "#"'
variant done "$DOWN" "$DOWN" 'm click 746 566' 'm type "#"'
variant return "$DOWN" 'm key Return' 'm type "#"'
variant print 'm click 746 533' 'm key alt+period'
"$H/wn" stop > /dev/null

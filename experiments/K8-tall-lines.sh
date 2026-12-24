#!/bin/bash
# K8: does the window follow typing in lines taller than K5's 16 pixels? "x" and Return 24 times in a new
# document, a picture after every second one (K8-<v>-1 to -12); nothing is saved. Each variant once after a
# fresh boot.
#   s14 s18 s24 s36   in that size, chosen first
#   f32 x32           12 points with Fixed and with Flexible line spacing of 32, chosen with the ruler
#   x23 to x29 x33 x47 x53 x61   as x32, with that many points
#   back32 back20     with Flexible spacing of 32 (20): "x" and Return 14 times, a click in the eighth line, then
#              Backspace twice and a picture, twelve times
#   down24 down12     "x" in 24 points and Return in 12, and the other way round, once a picture: how far the
#              insertion point goes down and how tall its new line is differ
#   mid24             in 24 points, but "x" and Return 6 times with a click in the third line, 14 lines typed
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.4; m shot "K8-$name-$1" > /dev/null; }
size() { m menu 293 9 320 "$1"; sleep 0.8; }
spacing() { m click 73 36; sleep 0.8; m dclick 405 53; sleep 0.8; m type $1; m key Return; sleep 0.8; m click 400 300; sleep 0.5; m click 400 300; sleep 0.5; }
ONLY=" $* "
variant() {
  local i; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  eval "$1"; sleep 0.5; step 0
  for i in $(seq 12); do eval "${2:-m type x; m key Return; m type x; m key Return}"; sleep 0.4; step "$i"; done
  echo "$name done"
}
variant s14 'size 75'
variant s18 'size 91'
variant s24 'size 107'
variant s36 'size 123'
variant x32 'spacing 32'
for n in 23 24 25 26 27 28 29 33 47 53 61; do variant "x$n" "spacing $n"; done
for n in 32 20; do
  variant "back$n" "spacing $n; for i in \$(seq 14); do m type x; m key Return; done; m click 300 \$((64 + 7 * $n + 10)); sleep 0.5" \
    'm key BackSpace BackSpace'
done
variant f32 'spacing 32; m click 73 36; sleep 0.8; m click 440 53; sleep 0.8; m click 400 300; sleep 0.5; m click 400 300; sleep 0.5'
variant down24 'sleep 0' 'size 107; m type x; size 59; m key Return'
variant down12 'sleep 0' 'size 59; m type x; size 107; m key Return'
variant mid24 'size 107; for i in $(seq 14); do m type x; m key Return; done; m click 300 200; sleep 0.5'
"$H/wn" stop > /dev/null

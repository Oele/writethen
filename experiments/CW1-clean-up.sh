#!/bin/bash
# CW1: View ▸ Clean Up Windows… and Send Window Behind (⌘=). Each variant after a fresh boot, with new
# documents "1", "2", … each with its number typed; the last is in front. Pictures CW1-<variant>-<n>.
#   one, two, three, four, five   so many windows: the picture before, then the dialog's five arrangements
#               in turn, each photographed
#   order       three windows, the second brought to the front with the View menu's list, then the third
#               arrangement: which window goes where
#   behind      three windows: the View menu held open, then ⌘= three times, each photographed, and the
#               View menu once more
#   single      one window: the View menu, ⌘=
# The windows' edges are where a row or a column of the pictures is dark for 60 pixels.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
m() { "$H/m" "$@"; }
shot() { n=$((n + 1)); m move 790 590; sleep 0.8; m shot "CW1-$name-$n" > /dev/null; }
view() { n=$((n + 1)); m hold 381 9 "CW1-$name-$n" > /dev/null; sleep 0.8; }
windows() { local k; for k in $(seq 1 "$1"); do m key alt+n; sleep 2.5; m type "$k"; sleep 0.6; done; }
arrange() { m menu 381 9 400 235; sleep 1.5; m click $((218 + 48 * $1)) 226; sleep 2.5; }
ONLY=" $* "
variant() {
  local c; name=$1; n=0; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  for c in "$@"; do eval "$c" || { echo "$name: stopped at $c"; break; }; done
  echo "$name done"
}
all='shot; for k in 1 2 3 4 5; do arrange $k; shot; done'
variant one 'windows 1' "$all"
variant two 'windows 2' "$all"
variant three 'windows 3' "$all"
variant four 'windows 4' "$all"
variant five 'windows 5' "$all"
variant order 'windows 3' view 'm menu 381 9 400 299; sleep 1.5; shot' 'arrange 3; shot' view
variant behind 'windows 3' view 'for k in 1 2 3; do m key alt+equal; sleep 1.5; shot; done' view
variant single 'windows 1' view 'm key alt+equal; sleep 1; shot'
"$H/wn" stop > /dev/null

#!/bin/bash
# R1: drag the left-margin marker +0.5" while three paragraphs are selected.
#
# Paragraphs A, B and C have left indents 0", 1" and 0" (relative to the 1" page margin).
# All three are selected and the left-margin marker (which the ruler shows at A's indent)
# is dragged from 0" to 0.5", once without a modifier, once with Shift, once with Command.
# Each variant starts from a fresh boot. Output: left edge of each line in pixels; the page
# margin is at x=74 and 72 px = 1".
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
PY=${WRITETHEN_PYTHON:-python3}

run() { # $1 = label, $2 = xdotool modifier ("" for none)
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  "$H/m" type 'Alpha paragraph'; "$H/m" key Return
  "$H/m" type 'Bravo paragraph'; "$H/m" key Return
  "$H/m" type 'Charlie paragraph'; sleep 0.5
  "$H/m" click 150 88; sleep 0.5          # caret in Bravo
  "$H/m" click 73 36; sleep 0.8           # first click on the ruler only activates it
  "$H/m" drag 73 36 145 36; sleep 0.8     # Bravo: left margin 1" -> 2" on the ruler
  "$H/m" click 300 104; sleep 0.5         # back to the text
  "$H/m" move 700 300; sleep 0.3; "$H/m" shot "R1-$1-before" > /dev/null
  "$H/m" key alt+a; sleep 0.5             # Command-A: select all three paragraphs
  "$H/m" click 73 36; sleep 0.8           # activate the ruler for the selection
  "$H/m" drag 73 36 109 36 "$2"; sleep 0.8
  "$H/m" move 700 300; sleep 0.3; "$H/m" shot "R1-$1-drag" > /dev/null
  "$H/m" click 400 104; sleep 0.5         # deselect
  "$H/m" move 700 300; sleep 0.3; "$H/m" shot "R1-$1-after" > /dev/null
  echo "$1 before: $("$PY" "$H/textx" "$WRITETHEN_LAB/shots/R1-$1-before.png" | awk '{printf "%s ", $3}')"
  echo "$1 after:  $("$PY" "$H/textx" "$WRITETHEN_LAB/shots/R1-$1-after.png" | awk '{printf "%s ", $3}')"
}

run plain ""
run shift shift
run command alt
"$H/wn" stop > /dev/null

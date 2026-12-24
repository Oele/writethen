#!/bin/bash
# US2: what becomes of the footnotes of cells that are removed, emptied, merged or made text, and whether
# Undo brings them back. Each variant after a fresh boot: "above", a footnote "Note a", a table of 3
# columns and 2 rows with "x" and a footnote "Note b" in A1 and "z" in C1, and "below" with a footnote
# "Note c" (T6's document); then what the list says, with a picture after each step that may ask
# (US2-<v>-asked), and Footnote View (US2-<v>-notes); logged (docs/US2/<v>.log) and saved (<v>.wn).
# With "undo" before the name Command-Z follows first, and the Edit menu is photographed before and after
# it (US2-<v>-menu, -after).
#   row undorow          tool 4 in A1: its row removed
#   col undocol          tool 3: its column removed
#   clear undoclear      the cells A1 and B1 chosen, Clear
#   cut undocut          the same, Cut
#   merge undomerge      the same, tool 7
#   totext undototext    Table to Text in A1
#   whole undowhole      the whole column chosen, tool 4: the alert that the table goes, OK
#   across undoacross    all selected from "above" to "below", Delete, and OK where it asks
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/US2
m() { "$H/m" "$@"; }
step() { local log=${M_LOG:-}; m move 790 590; sleep 0.5; m shot "US2-$name-$1" > /dev/null; }
NOTE() { m key shift+alt+n; sleep 1; m type "$1"; m key alt+d; sleep 1; }
ONLY=" $* "
variant() {
  local c base=$1; shift
  for name in "$base" "undo$base"; do
    if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then continue; fi
    "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
    export M_LOG=$OUT/$name.log; : > "$M_LOG"
    m type above; NOTE 'Note a'; m key Return
    m key alt+shift+t; sleep 1.5; m dclick 368 331; m type 3; m key Tab; m type 2; m key Return; sleep 1
    m type x; NOTE 'Note b'; m key Tab; sleep 0.3; m key Tab; sleep 0.3; m type z
    m click 300 560; m type below; NOTE 'Note c'
    for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.8; done
    step asked
    if [[ $name == undo* ]]; then
      m hold 91 9 "US2-$name-menu" > /dev/null; sleep 0.5; m key alt+z; sleep 1
      step undone; m hold 91 9 "US2-$name-after" > /dev/null; sleep 0.5
    fi
    unset M_LOG
    "$H/savedoc" "US2 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
    m menu 382 9 382 59; sleep 1.5; step notes
    echo "$name done"
  done
}
mkdir -p "$OUT"
TWO='m drag 120 91 260 91'
variant row 'm click 200 93' 'm click 471 167'
variant col 'm click 200 93' 'm click 471 142'
variant clear "$TWO" 'm menu 91 9 150 107' 'step first' 'm key Return'
variant cut "$TWO" 'm key alt+x'
variant merge "$TWO" 'm click 471 243' 'step first'
variant totext 'm click 200 93' 'm menu 135 9 180 107; sleep 1'
variant whole 'm drag 120 91 120 112' 'm click 471 167' 'step first' 'm key Return'
variant across 'm click 74 72' 'm sclick 300 560' 'm key BackSpace' 'step first' 'm key Return'
"$H/wn" stop > /dev/null

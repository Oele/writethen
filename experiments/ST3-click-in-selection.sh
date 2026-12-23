#!/bin/bash
# ST3: a click inside the selection (ST1 pnewcenter: after New…'s OK, a click inside the
# selected, centred "Alpha" left the selection as it was; ST2 clicksel: a click inside a word
# selected by a double click a second before placed the insertion point). Each variant once,
# in a new document, logged (docs/ST3/<variant>.log), "X" typed at the end, saved:
#   dclickwait  "Alpha bravo.", a double click on bravo, a click inside it 1 s later
#   dclickfast  the same, the click 0.6 s later
#   tclick      "Alpha bravo.", a triple click (the line), a click inside bravo 1 s later
#   shiftsel    "Alpha bravo.", the insertion point after "Alpha " by a click, a shift-click
#               after bravo, a click inside bravo 1 s later
#   newstyle    "Alpha bravo.", ⇧⌘Y, Return (the text is selected), a click inside bravo 1 s
#               later
#   newstyle2   the same, with a second click inside bravo 1 s after the first
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ST3
m() { "$H/m" "$@"; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m type X
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "ST3-$name" > /dev/null
  "$H/savedoc" "ST3 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name saved"
}
TEXT="m type 'Alpha bravo.'"
NEW='m key shift+alt+y; sleep 2; m key Return; sleep 1.5'

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant dclickwait "$TEXT" 'm dclick 125 70' 'sleep 0.5' 'm click 125 70'
variant dclickfast "$TEXT" 'm dclick 125 70' 'm click 125 70'
variant tclick "$TEXT" 'm tclick 80 70' 'sleep 0.5' 'm click 125 70'
variant shiftsel "$TEXT" 'm click 113 70' 'm sclick 150 70' 'sleep 0.5' 'm click 125 70'
variant newstyle "$TEXT" "$NEW" 'sleep 0.5' 'm click 125 70'
variant newstyle2 "$TEXT" "$NEW" 'sleep 0.5' 'm click 125 70' 'sleep 0.5' 'm click 125 70'
"$H/wn" stop > /dev/null

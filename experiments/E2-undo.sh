#!/bin/bash
# E2: what Undo (Command-Z) undoes and redoes. Each variant types a little in a new document,
# edits it, and saves three things: the Edit menu before Command-Z (shots/E2-<variant>-menu),
# the text after it (docs/E2/<variant>-undone.txt), and the text after a "#" is typed then
# (docs/E2/<variant>.txt), which shows where the insertion point or selection was. The Edit
# menu after the undo is in shots/E2-<variant>-after. Give variant names as arguments to run
# only those.
#
#   typing     "Alpha bravo." typed, then undone
#   typing2    "Alpha", Left, "X": is only the X undone?
#   redo       "Alpha", Command-Z twice
#   back       "Alpha bravo", Delete three times
#   typeback   "Alpha bravo", Delete three times, "XY"
#   bold       "Alpha bravo.", Select All, Command-B (also saved as RTF)
#   cut        "Alpha bravo charlie.", "bravo" double-clicked and cut
#   paste      "Alpha bravo.", "Alpha" copied, pasted at the end
#   replace    "Alpha bravo charlie.", "bravo" double-clicked, "Z" typed
#   click      "Alpha bravo", a click at the line's start, then Command-Z
#   return     "Alpha", Return, "bravo"
#   twice      "Alpha", a click at its start, "X", Command-Z twice
#   clickredo  "Alpha bravo", a click at its start, Command-Z twice: where Redo puts the
#              insertion point, after the typing or where the click had put it
#   undomove   "Alpha bravo", a click at its start, "X", Command-Z, a click at the end,
#              Command-Z twice: the same question for the second Undo
#
# Geneva 12 on line 1 (y 72): "Alpha" spans x 73-108, "bravo" 112-146.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/E2
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.25; done; }
undo() { # Command-Z with the Edit menu photographed before and after
  m move 790 590; sleep 0.3; m hold 91 9 "E2-$name-menu" > /dev/null; sleep 0.5
  k alt+z; sleep 0.5
  m move 790 590; sleep 0.3; m hold 91 9 "E2-$name-after" > /dev/null; sleep 0.5
}

ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"   # the actions, for the core's replay tests
  for c in "$@"; do eval "$c"; sleep 0.3; done
  unset M_LOG
  "$H/savedoc" "E2 $name u" "$OUT/$name-undone.txt" text > /dev/null
  if [ "$name" = bold ]; then "$H/savedoc" "E2 $name r" "$OUT/$name-undone.rtf" rtf > /dev/null; fi
  export M_LOG=$OUT/$name.log
  m type '#'; sleep 0.3
  unset M_LOG
  "$H/savedoc" "E2 $name" "$OUT/$name.txt" text > /dev/null
  m discard
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close

variant typing "m type 'Alpha bravo.'" undo
variant typing2 "m type Alpha" 'k Left' 'm type X' undo
variant redo "m type Alpha" 'k alt+z' undo
variant back "m type 'Alpha bravo'" 'k BackSpace BackSpace BackSpace' undo
variant typeback "m type 'Alpha bravo'" 'k BackSpace BackSpace BackSpace' 'm type XY' undo
variant bold "m type 'Alpha bravo.'" 'k alt+a alt+b' undo
variant cut "m type 'Alpha bravo charlie.'" 'm dclick 129 72' 'k alt+x' undo
variant paste "m type 'Alpha bravo.'" 'm dclick 90 72' 'k alt+c' 'm click 400 300' 'k alt+v' undo
variant replace "m type 'Alpha bravo charlie.'" 'm dclick 129 72' 'm type Z' undo
variant click "m type 'Alpha bravo'" 'm click 73 72' undo
variant return "m type Alpha" 'k Return' 'm type bravo' undo
variant twice "m type Alpha" 'm click 73 72' 'm type X' 'k alt+z' undo
variant clickredo "m type 'Alpha bravo'" 'm click 73 72' 'k alt+z' undo
variant undomove "m type 'Alpha bravo'" 'm click 73 72' 'm type X' 'k alt+z' 'm click 200 72' 'k alt+z' undo
"$H/wn" stop > /dev/null

#!/bin/bash
# E6: the character format of an empty paragraph. Does WriteNow keep a Style, Size or Font
# command given in an empty line when the insertion point leaves it, does the line's height
# follow, and is it in the saved file? Each variant in a new document, logged
# (docs/E6/<v>.log), photographed (E6-<v>) and saved (<v>.wn). Geneva 12 lines are 16 pixels
# high: line 1 at y 68, 2 at 84, 3 at 100. Three lines: "Alpha", Return, Return, "Charlie".
#   leave      three lines; a click in line 2, Bold (⌘B), a click at the end of line 3
#   back       the same, then a click in line 2, "z"
#   sizeleave  three lines; a click in line 2, Size ▸ 18, a click in line 1
#   sizeback   the same, then a click in line 2, "z"
#   return     "Alpha", Return, Bold, Return, "z"
#   returns    "Alpha", Return, Bold, Return, Return, Bold, "z"
#   last       "Alpha", Return, Bold: the document ends in the empty line
#   emptied    "Alpha", Return, Bold, "b", Delete, Return, "z"
#   first      a new document: Bold, Return, Bold, "z"
#   selected   three lines; Select All, Bold; a click in line 2, "z"
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/E6
m() { "$H/m" "$@"; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "E6-$name" > /dev/null
  "$H/savedoc" "E6 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  m closeany
  echo "$name done"
}
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
BOLD='m key alt+b'
RETURN='m key Return'
THREE="m type Alpha; $RETURN; $RETURN; m type Charlie"
SIZE18='m menu 293 9 320 91'
LINE2='m click 200 84'
variant leave "$THREE" "$LINE2" "$BOLD" 'm click 300 100'
variant back "$THREE" "$LINE2" "$BOLD" 'm click 300 100' "$LINE2" 'm type z'
variant sizeleave "$THREE" "$LINE2" "$SIZE18" 'm click 300 68'
variant sizeback "$THREE" "$LINE2" "$SIZE18" 'm click 300 68' "$LINE2" 'm type z'
variant return 'm type Alpha' "$RETURN" "$BOLD" "$RETURN" 'm type z'
variant returns 'm type Alpha' "$RETURN" "$BOLD" "$RETURN" "$RETURN" "$BOLD" 'm type z'
variant last 'm type Alpha' "$RETURN" "$BOLD"
variant emptied 'm type Alpha' "$RETURN" "$BOLD" 'm type b' 'm key BackSpace' "$RETURN" 'm type z'
variant first "$BOLD" "$RETURN" "$BOLD" 'm type z'
variant selected "$THREE" 'm key alt+a' "$BOLD" "$LINE2" 'm type z'
"$H/wn" stop > /dev/null

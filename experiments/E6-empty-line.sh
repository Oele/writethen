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
#   menu       three lines; a click in line 2, Bold; the Edit menu photographed (E6-menu-edit:
#              what Undo names, if anything), a click at the end of line 3, the menu again
#              (E6-menu-after)
#   undo       three lines; a click in line 2, Bold, Undo, "z"
#   undoaway   the same with a click at the end of line 3 before Undo, then a click in line 2
#   word       "Alpha bravo", a click between the words, Bold, a click at the end, a click
#              between the words again, "z": is it kept there too?
#   sameprev   Bold, "Alpha", Return, Bold (off), Return, "Charlie", a click in line 2, Bold: typing
#              there is bold as in line 1, its mark plain. Is there a record for both?
#   samestay   the same without the last Bold, a click in line 2, "z"
#   wordleave  "Alpha bravo", a click between the words, Bold, a click at the end: the record alone
#   wordbs     the same, a click back, Delete (takes the space), away and back, "z"
#   wordtwice  the same with Italic at the place after coming back, a click at the end
#   wordspan   the same, then Select All and Italic, a click between the words, "z"
#   wordend    "Alpha", Return, "bravo", a click at the end of line 1, Bold, a click in line 2,
#              a click at the end of line 1, "z"
#   wordstart  the same at the start of line 2
#   plainafter "Alpha bravo", a click between the words, Bold, Bold, a click at the end, saved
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
EDIT='m hold 97 9 "E6-$name-edit" > /dev/null'
variant menu "$THREE" "$LINE2" "$BOLD" "$EDIT" 'm click 300 100' 'm hold 97 9 "E6-$name-after" > /dev/null'
variant undo "$THREE" "$LINE2" "$BOLD" 'm key alt+z' 'm type z'
variant undoaway "$THREE" "$LINE2" "$BOLD" 'm click 300 100' 'm key alt+z' "$LINE2" 'm type z'
variant word "m type 'Alpha bravo'" 'm click 112 68' "$BOLD" 'm click 300 68' 'm click 112 68' 'm type z'
ITALIC='m key alt+i'
WORD="m type 'Alpha bravo'"
BETWEEN='m click 112 68'
END='m click 300 68'
variant sameprev "$BOLD" 'm type Alpha' "$RETURN" "$BOLD" "$RETURN" 'm type Charlie' "$LINE2" "$BOLD" 'm click 300 100'
variant samestay "$BOLD" 'm type Alpha' "$RETURN" "$BOLD" "$RETURN" 'm type Charlie' "$LINE2" 'm type z'
variant wordleave "$WORD" "$BETWEEN" "$BOLD" "$END"
variant wordbs "$WORD" "$BETWEEN" "$BOLD" "$END" "$BETWEEN" 'm key BackSpace' "$END" "$BETWEEN" 'm type z'
variant wordtwice "$WORD" "$BETWEEN" "$BOLD" "$END" "$BETWEEN" "$ITALIC" "$END"
variant wordspan "$WORD" "$BETWEEN" "$BOLD" "$END" 'm key alt+a' "$ITALIC" "$BETWEEN" 'm type z'
variant wordend 'm type Alpha' "$RETURN" 'm type bravo' "$END" "$BOLD" 'm click 300 84' "$END" 'm type z'
variant wordstart 'm type Alpha' "$RETURN" 'm type bravo' 'm click 62 84' "$BOLD" 'm click 300 84' 'm click 62 84' 'm type z'
variant plainafter "$WORD" "$BETWEEN" "$BOLD" "$BOLD" "$END"
"$H/wn" stop > /dev/null

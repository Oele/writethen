#!/bin/bash
# T6: footnotes with references in a table's cells (E5 cellnote put one there): their numbers,
# where they are printed, and what deleting takes along. In new documents after one fresh
# boot; each variant logged (docs/T6/<v>.log), photographed (T6-<v>, and after some steps
# T6-<v>-<step>) and saved (<v>.wn); "print" also printed (<v>.ps).
# The document: "above", a footnote "Note a", Return, a table of 3 columns and 2 rows, "x" in A1
# and a footnote "Note b" there, "z" in the third cell, a click below the table, "below", a
# footnote "Note c". The table's first row lies at y 91, its columns at x 120, 300, 420.
#   print      nothing more; printed: are the numbers 1, 2 and 3, and all notes at the foot?
#   between    a click after "z", Insert New Footnote, "Note new", Document View
#   delete     a click after A1's reference, Delete; the alert, photographed; Return; Footnote
#              View
#   row        a click in A1, tool 4 (its row removed) or the alert that the whole table goes,
#              photographed; Return; Footnote View
#   copy       Select All in A1 (a drag over its text), Copy, a click after "z", Paste; Footnote
#              View
#   header     a click after "z", Insert New Header (⇧⌘H): possible in a cell?
#   typeover   a drag over A1's text, "q" typed: does it ask?
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T6
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T6-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type above; NOTE 'Note a'; m key Return
  m key alt+shift+t; sleep 1; m dclick 368 331; m type 3; m key Tab; m type 2; m key Return; sleep 1
  m type x; NOTE 'Note b'; m key Tab; m key Tab; m type z
  m click 300 560; m type below; NOTE 'Note c'
  step made
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  step end
  "$H/savedoc" "T6 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  if [ "$name" = print ]; then "$H/printps" "T6 $name.ps" "$OUT/$name.ps" > /dev/null || echo "$name: not printed"; fi
  m closeany
  echo "$name done"
}
NOTE() { m key shift+alt+n; sleep 0.5; m type "$1"; m key alt+d; sleep 0.5; }
FNVIEW='m menu 382 9 382 59; sleep 1'
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
variant print
variant between 'm click 440 93' 'NOTE "Note new"'
variant delete 'm click 200 93' 'm key BackSpace' 'step asked' 'm key Return' "$FNVIEW" 'step notes' 'm key alt+d'
variant row 'm click 200 93' 'm click 471 167' 'step asked' 'm key Return' "$FNVIEW" 'step notes' 'm key alt+d'
variant copy 'm drag 78 93 200 93' 'm key alt+c' 'm click 440 93' 'm key alt+v' "$FNVIEW" 'step notes' 'm key alt+d'
variant header 'm click 440 93' 'm key shift+alt+h' 'step view' 'm key alt+d'
variant typeover 'm drag 78 93 200 93' 'm type q' 'step asked' 'm key Return'
"$H/wn" stop > /dev/null

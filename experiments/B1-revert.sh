#!/bin/bash
# B1: File ▸ Revert to Saved and Revert to Backup, and what the disk holds. A new document, "One " typed,
# is saved as "B1 <variant>" (all but unsaved and never); then the steps. WriteNow asks nothing. Pictures
# B1-<variant>-<step>: the window or the File menu held open; the files on the Mac's disk go to
# docs/B1/<variant>.list, the file at the end to <variant>.wn.
#   unsaved    nothing saved: the menu; typed: the menu
#   never      nothing saved, "One " typed: Revert to Saved, the menu, ⌘Z, ⌘Z
#   once       after the first save: the menu, Revert to Backup, the menu
#   twice      "Two " typed, ⌘S; the same, and Revert once more
#   thrice     "Two ", ⌘S, "Three ", ⌘S; the same
#   dirty      "Two ", ⌘S, "Three " typed: Revert to Saved, the menu, Revert to Backup, the menu
#   undone     as twice, then the Edit menu, "X" typed, the File menu, Revert
#   saveas     "Two ", ⌘S, "Three " and Save As "B1 other": the menu, Revert to Backup
#   opened     "Two ", ⌘S, closed and opened again: the menu, Revert to Backup, the menu
#   openedonce opened again after one save, "Two " typed and saved with ⌘S: Revert, the menu
#   place      "Two ", ⌘S, the insertion point behind "One", "Three " typed, Revert: where it is
#   resave     as twice, then "Four ", ⌘S, Revert
#   undobackup as twice, then ⌘Z, the File menu, ⌘Z and the menu again, ⌘S
#   undosaved  as dirty, but ⌘Z after Revert to Saved, the menu, and ⌘Z again
#   undosetup  two columns set in Page Setup, not saved, "Two " typed; Revert to Saved, ⌘Z
#   header     "Two " typed in the header, ⌘S, "Three " there: Revert to Saved, ⌘Z
#   closed     as twice, then ⌘W: whether it asks to save
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/B1
PY=${WRITETHEN_PYTHON:-python3}
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.5; m shot "B1-$name-$1" > /dev/null; }
menu() { m hold 53 9 "B1-$name-$1" > /dev/null; sleep 0.5; }
save() { m key alt+s; sleep 3; }
revert() { m menu 53 9 80 139; sleep 2; shot "$1"; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close; m new; sleep 0.5
  if [ "$name" != unsaved ] && [ "$name" != never ]; then
    m type "One "; sleep 0.5
    "$H/savedoc" "B1 $name" "$OUT/$name.first" > /dev/null || echo "$name: not saved"
  fi
  for c in "$@"; do eval "$c"; sleep 0.5; done
  "$PY" "$H/getfile" --list > "$OUT/$name.list" || true
  [ "$name" = unsaved ] || [ "$name" = never ] || "$PY" "$H/getfile" "B1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: no file"
  echo "$name done"
}
mkdir -p "$OUT"
TWO='m type "Two "; save'
THREE='m type "Three "; save'
variant unsaved 'menu menu' 'm type "One "' 'menu typed'
variant never 'm type "One "' 'revert done' 'menu after' 'm key alt+z; sleep 1; shot undone' 'm key alt+z; sleep 1; shot redone'
variant once 'menu menu' 'revert done' 'menu after'
variant twice "$TWO" 'menu menu' 'revert done' 'menu after' 'revert done2' 'menu after2'
variant thrice "$TWO" "$THREE" 'menu menu' 'revert done' 'menu after' 'revert done2' 'menu after2'
variant dirty "$TWO" 'm type "Three "' 'menu menu' 'revert done' 'menu after' 'revert done2' 'menu after2'
variant undone "$TWO" 'revert done' 'm hold 90 9 B1-undone-edit > /dev/null' 'm type X; sleep 0.5; shot typed' 'menu after' 'revert done2'
variant saveas "$TWO" 'm type "Three "' '"$H/savedoc" "B1 other" "$OUT/other.first" > /dev/null' 'menu menu' 'revert done' 'menu after' '"$PY" "$H/getfile" "B1 other" "$OUT/other.wn" > /dev/null'
variant opened "$TWO" 'm close' '"$H/opendoc" "Macintosh HD:B1 opened"; sleep 2' 'menu menu' 'revert done' 'menu after'
variant openedonce 'm close' '"$H/opendoc" "Macintosh HD:B1 openedonce"; sleep 2' 'menu menu' "m key alt+Down; $TWO" 'menu saved' 'revert done' 'menu after'
variant place "$TWO" 'm click 90 70; m type Three' 'revert done'
variant resave "$TWO" 'revert done' 'm type "Four "; save' 'menu after' 'revert done2'
variant undobackup "$TWO" 'revert done' 'm key alt+z; sleep 1; shot undone' 'menu after' 'm key alt+z; sleep 1; shot redone' 'menu after2' 'm key alt+z; sleep 1; save; menu saved'
variant undosaved "$TWO" 'm type "Three "' 'revert done' 'm key alt+z; sleep 1; shot undone' 'menu after' 'm key alt+z; sleep 1; shot redone' 'menu after2'
variant undosetup 'm key alt+shift+u; sleep 2; m dclick 528 196; m type 2; m click 603 44; sleep 3; m key Return; sleep 1' 'm type "Two "; shot two' 'revert done' 'm key alt+z; sleep 1; shot undone'
variant header 'm key alt+shift+h; sleep 1.5; m type "Two "; save' 'm type "Three "; shot before' 'revert done' 'menu after' 'm key alt+z; sleep 1; shot undone'
variant closed "$TWO" 'revert done' 'm key alt+w; sleep 2; shot asked'
"$H/wn" stop > /dev/null

#!/bin/bash
# SA1: what is selected and what can be done when a selection holds more than one note or header.
#
# A new document "Alpha bravo" with two notes, "Note one" after "Alpha" and "Second" at the end, in Footnote
# View; or with two headers, "Head" and "More". Then (each once after a fresh boot, a picture of the selection
# in SA1-<v>-1 and of the end in SA1-<v>):
#   bold size center   Select All in the notes, then ⌘B, ⌘K, ⇧⌘C (centred)
#   type back cut   Select All, then "x", Backspace, ⌘X (the alert photographed, SA1-<v>-2)
#   copy       Select All, ⌘C, Document View, a click below the text, ⌘V
#   left right down   Select All, the arrow, "#"
#   drag dragup   a drag from "one" in the first note into the second, and backwards; ⌘B
#   sclick     a click in the first note, a Shift-click in the second, ⌘B
#   headbold headdrag   Select All in the headers and ⌘B; a drag from "Head" into "More" and ⌘B
# Logged (docs/SA1/<v>.log) and saved (<v>.wn). Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/SA1
m() { "$H/m" "$@"; }
ONLY=" $* "
mkdir -p "$OUT"
NOTES='m type Alpha; m key alt+shift+n; sleep 1; m type "Note one"; m key alt+d; sleep 1; m click 300 560; m type " bravo"; m key alt+shift+n; sleep 1; m type Second'
HEADS='m type Alpha; m key alt+shift+h; sleep 1; m type Head; m key alt+d; sleep 1; m click 300 560; m type " bravo"; m key alt+shift+h; sleep 1; m type More'
ALL='m key alt+a'
alert() { (unset M_LOG; m shot "SA1-$name-2" > /dev/null); m key Return; sleep 0.5; }
variant() {
  local step; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  eval "$1"; sleep 0.5; eval "$2"; sleep 0.8
  m move 790 590; sleep 0.4; (unset M_LOG; m shot "SA1-$name-1" > /dev/null); shift 2
  for step in "$@"; do eval "$step"; sleep 0.8; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "SA1-$name" > /dev/null
  "$H/savedoc" "SA1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
variant bold "$NOTES" "$ALL" 'm key alt+b'
variant size "$NOTES" "$ALL" 'm key alt+k'
variant center "$NOTES" "$ALL" 'm key alt+shift+c'
variant type "$NOTES" "$ALL" 'm type x' alert
variant back "$NOTES" "$ALL" 'm key BackSpace' alert
variant cut "$NOTES" "$ALL" 'm key alt+x' alert
variant copy "$NOTES" "$ALL" 'm key alt+c' 'm key alt+d; sleep 1' 'm click 300 560' 'm key alt+v'
variant left "$NOTES" "$ALL" 'm key Left' 'm type "#"'
variant right "$NOTES" "$ALL" 'm key Right' 'm type "#"'
variant down "$NOTES" "$ALL" 'm key Down' 'm type "#"'
variant drag "$NOTES" 'm drag 110 72 95 94' 'm key alt+b'
variant dragup "$NOTES" 'm drag 95 94 110 72' 'm key alt+b'
variant sclick "$NOTES" 'm click 110 72; sleep 1; m sclick 95 94' 'm key alt+b'
variant headbold "$HEADS" "$ALL" 'm key alt+b'
variant headdrag "$HEADS" 'm drag 303 118 303 204' 'm key alt+b'
"$H/wn" stop > /dev/null

#!/bin/bash
# US4: what US1 left open. Each variant after a fresh boot in a new document, logged (docs/US4/<v>.log)
# and saved (<v>.wn); pictures US4-<v>-<step> of the window, or of the Edit menu held open ("-menu").
# TEXT is "Alpha bravo charlie.", where "bravo" and "charlie" can be double-clicked.
#   Copy, which US1 found to be a step:
#   copytwo     "bravo" copied, "charlie" copied, Command-Z, a click at the end, Paste: which one?
#   copyredo    the same with Command-Z twice
#   copycut     "bravo" copied, "charlie" cut, Command-Z, Paste at the end
#   copyfirst   "bravo" copied, Command-Z, the Edit menu, Show Clipboard
#   copymove    "bravo" copied, a click at the end, Command-Z: the selection
#   copytyped   "bravo" copied, a click at the end, "X" typed, Command-Z twice
#   copywindow  "bravo" and then "charlie" copied with the clipboard's window open, Command-Z
#   copycells   two cells of a table copied: the Edit menu
#   copyruler   Command-1; copyfss: Command-3: the Edit menu
#   copyrulers  a centred paragraph's ruler copied, then a plain one's, Command-Z, and Paste Ruler
#   Page Setup:
#   setupsame   opened and OK, nothing changed: the Edit menu
#   setupbands  Set Header/Footer Height, header 1.5 in.; Command-Z; Page Setup again
#   setupruler  a tab at 2 in. and "x", Ruler Reduction 70, saved as setupruler-70.wn, Command-Z
#   setupredo   landscape, Command-Z twice
#   The keys of WriteNow's help for the alignment:
#   alignleft alignright aligncenter alignjustify   Command-Shift and L, R, C, J in a paragraph
#               (alignleft: centred first): the window, then "x" typed
#   aligntwo    in the second of three paragraphs, chosen with the first
#   aligncell   Command-Shift-C in a table's cell; alignhead: Command-Shift-R in a new header
#   aligntyped  "Alpha", Command-Shift-C, " bravo", Command-Z
#   Clear:
#   cleartext   "bravo" double-clicked, Clear, "#": does a space go along, as with Cut?
#   clearnote   "Alpha", a footnote, " bravo", all selected, Clear: does it ask, as Delete does?
#   Saving, other programs:
#   finder      "Alpha", a click on the desktop and one on the window's title, " bravo", Command-Z
#   savemenu    "Alpha", Save As, the Edit menu; saveundo: and Command-Z: is the document changed?
#   countmenu   "Alpha", Count…, Return, the Edit menu
#   savekey     "Alpha", Save As, " bravo", Command-S, the Edit menu
#   clipmenu setupmenu findmenu dialogmenu   "Alpha", Show Clipboard and Command-W, Page Setup and
#               Cancel, Find and Command-W, Insert Date/Time… and Cancel, and the Edit menu
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/US4
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.3; done; }
quiet() { local log=$M_LOG; unset M_LOG; "$@"; export M_LOG=$log; }
shot() { m move 790 590; sleep 0.5; m shot "US4-$name-$1" > /dev/null; }
menu() { m move 790 590; sleep 0.3; m hold 91 9 "US4-$name-$1" > /dev/null; sleep 0.5; }
edit() { m menu 91 9 150 "$1"; sleep 1; }
setup() { # setup COMMAND...: Page Setup, the changes, OK
  local c; k alt+shift+u; sleep 3
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m click 603 44; sleep 3
}
fld() { m click "$1" "$2"; sleep 0.3; k BackSpace BackSpace BackSpace BackSpace BackSpace BackSpace; m type "$3"; sleep 0.3; }
mkdir -p "$OUT"
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  shot end
  "$H/savedoc" "US4 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
TEXT="m type 'Alpha bravo charlie.'"
BRAVO='m dclick 129 72'; CHARLIE='m dclick 170 72'; END='m click 400 72'
variant copytwo "$TEXT" "$BRAVO" 'k alt+c' "$CHARLIE" 'k alt+c' 'k alt+z' 'menu menu' "$END" 'k alt+v'
variant copyredo "$TEXT" "$BRAVO" 'k alt+c' "$CHARLIE" 'k alt+c' 'k alt+z alt+z' 'menu menu' "$END" 'k alt+v'
variant copycut "$TEXT" "$BRAVO" 'k alt+c' "$CHARLIE" 'k alt+x' 'k alt+z' "$END" 'k alt+v'
variant copyfirst "$TEXT" "$BRAVO" 'k alt+c' 'k alt+z' 'menu menu' 'quiet edit 267' 'shot clip'
variant copymove "$TEXT" "$BRAVO" 'k alt+c' "$END" 'k alt+z' 'shot undone' 'm type "#"'
variant copytyped "$TEXT" "$BRAVO" 'k alt+c' "$END" 'm type X' 'k alt+z' 'menu menu' 'k alt+z'
variant copywindow "$TEXT" 'quiet edit 267; sleep 1' 'quiet m click 200 72' "$BRAVO" 'k alt+c' 'shot one' "$CHARLIE" 'k alt+c' 'shot two' 'k alt+z' 'shot undone'
variant copycells 'k alt+shift+t; sleep 1.5; k Return; sleep 1' 'm type a' 'k Tab' 'm type b' 'm drag 120 75 260 75' 'k alt+c' 'menu menu'
variant copyruler "$TEXT" 'k alt+1' 'menu menu'
variant copyfss "$TEXT" "$BRAVO" 'k alt+3' 'menu menu'
variant copyrulers 'm type Alpha; k alt+shift+c; sleep 0.8; m click 400 72; k Return' 'm type Bravo; k alt+shift+r; sleep 0.8; m click 300 88; k alt+1' \
  'm click 300 72; k alt+1' 'k alt+z' 'menu menu' 'm click 300 88; k Return; m type Charlie; k alt+2; sleep 0.8'
variant setupsame "$TEXT" 'setup' 'menu menu'
variant setupbands "$TEXT" "setup 'm click 165 264' 'fld 264 286 1.5'" 'shot changed' 'menu menu' 'k alt+z; sleep 1' 'shot undone' 'k alt+shift+u; sleep 3; shot again; k alt+period; sleep 1'
variant setupruler "$TEXT" 'k Tab; m type x' "setup 'fld 528 310 70'" 'k Return; sleep 1' 'shot changed' 'menu menu' \
  'quiet "$H/savedoc" "US4 70" "$OUT/setupruler-70.wn" > /dev/null' 'k alt+z; sleep 1' 'menu after'
variant setupredo "$TEXT" "setup 'm click 427 159'" 'k alt+z; sleep 1' 'shot undone' 'k alt+z; sleep 1'
variant alignleft 'm type "Alpha bravo"' 'k alt+shift+c; sleep 0.8; shot centred' 'k alt+shift+l; sleep 0.8; shot keyed; menu menu' 'm type x'
variant alignright 'm type "Alpha bravo"' 'k alt+shift+r; sleep 0.8; shot keyed' 'm type x'
variant aligncenter 'm type "Alpha bravo"' 'k alt+shift+c; sleep 0.8; shot keyed' 'm type x'
variant alignjustify 'm type "Alpha bravo"' 'k alt+shift+j; sleep 0.8; shot keyed' 'm type x'
variant aligntwo 'm type Alpha; k Return; m type Bravo; k Return; m type Charlie' 'm drag 85 72 90 88' 'k alt+shift+r; sleep 0.8; shot keyed; menu menu' 'k alt+shift+c; sleep 0.8' 'm click 300 104' 'm type x'
variant aligncell 'k alt+shift+t; sleep 1.5; k Return; sleep 1' 'm type a' 'k alt+shift+c; sleep 0.8; shot keyed' 'm type x'
variant alignhead 'm type Alpha; k alt+shift+h; sleep 1.5' 'm type Head' 'k alt+shift+r; sleep 0.8; shot keyed' 'm type x' 'k alt+d; sleep 1'
variant aligntyped 'm type Alpha' 'k alt+shift+c; sleep 0.8' 'm type " bravo"' 'menu menu' 'k alt+z; sleep 0.5' 'shot undone'
variant cleartext "$TEXT" "$BRAVO" 'edit 107' 'm type "#"'
variant clearnote 'm type Alpha; k alt+shift+n; sleep 1; m type Note; k alt+d; sleep 1; m type " bravo"' 'k alt+a' 'edit 107' 'shot asked' 'k Return'
variant finder 'm type Alpha' 'quiet m click 715 300; sleep 1.5; shot desktop; quiet m click 320 46; sleep 1.5' 'm type " bravo"' 'k alt+z; sleep 0.5'
variant savemenu 'm type Alpha' 'quiet "$H/savedoc" "US4 first" "$OUT/savemenu-first.wn" > /dev/null' 'menu menu' 'm type " bravo"'
variant saveundo 'm type Alpha' 'quiet "$H/savedoc" "US4 first" "$OUT/saveundo-first.wn" > /dev/null' 'k alt+z; sleep 0.5' 'menu menu' 'm hold 53 9 US4-saveundo-file > /dev/null; sleep 0.5'
variant countmenu 'm type Alpha' 'edit 219; k Return; sleep 1' 'menu menu'
variant savekey 'm type Alpha' 'quiet "$H/savedoc" "US4 first" "$OUT/savekey-first.wn" > /dev/null' 'm type " bravo"' 'quiet k alt+s; sleep 3' 'menu menu'
variant clipmenu 'm type Alpha' 'quiet edit 267; sleep 1; quiet k alt+w; sleep 1' 'menu menu'
variant setupmenu 'm type Alpha' 'k alt+shift+u; sleep 3; k alt+period; sleep 1' 'menu menu'
variant findmenu 'm type Alpha' 'k alt+f; sleep 1; k alt+w; sleep 1' 'menu menu'
variant dialogmenu 'm type Alpha' 'm menu 135 9 180 155; sleep 1.5; k alt+period; sleep 1' 'menu menu'
"$H/wn" stop > /dev/null

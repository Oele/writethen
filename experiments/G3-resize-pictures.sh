#!/bin/bash
# G3: changing the size of a picture. A double click chooses a picture and shows three handles
# (G2 dclick). Each variant starts, after a fresh boot, with "Alpha ", G1's picture of 100 by
# 60 (at x 112 to 211, y 64 to 123), " bravo" and a double click on the picture; it is logged
# (docs/G3/<v>.log), photographed (G3-<v>, and G3-<v>-dragged before the click that ends it),
# saved (<v>.wn) and printed (<v>.ps):
#   right, rightin     the right handle 40 to the right, 40 to the left
#   bottom, bottomin   the bottom handle 30 down, 30 up
#   corner, cornerin   the corner handle 40 right and 30 down; 40 left and 30 up
#   skew               the corner handle 40 right only
#   inside             a drag from the middle, 20 left and 20 up
#   again              the corner 40 and 30 out, a click, a double click, back by 40 and 30
#   undo               the corner out, the Edit menu (G3-undo-menu), Undo
#   delete             Backspace
#   line               a horizontal line chosen, its corner handle 100 to the left
#   names              the Edit menu (G3-names-<step>) after inserting the picture, and after a
#                      drag of the right handle, of the bottom one and of the picture itself
#   during             the screen with the button still down (G3-during-<handle>) at the end of a
#                      drag of the right handle, the bottom one, the picture itself and the corner
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/G3
SHARED=$LAB/shared/G1
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "G3-$name-$1" > /dev/null; }
ONLY=" $* "
mkdir -p "$OUT"
"$PY" "$H/testpict" "$SHARED"
insert() { # insert NAME: the picture from the shared volume, in the Insert dialog
  (unset M_LOG; OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Unix:G1:$1" > /dev/null)
  printf 'insert\t%s\n' "$1" >> "$M_LOG"; sleep 2; step inserted
}
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "G3-$name" > /dev/null
  "$H/savedoc" "G3 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  "$H/printps" "G3 $name.ps" "$OUT/$name.ps" > /dev/null || echo "$name: not printed"
  echo "$name done"
}
START='m type "Alpha "; insert box; m type " bravo"; m dclick 150 90; sleep 1'
AWAY='step dragged; m click 400 300; sleep 0.5'
variant right "$START" 'm drag 208 94 248 94' "$AWAY"
variant rightin "$START" 'm drag 208 94 168 94' "$AWAY"
variant bottom "$START" 'm drag 162 119 162 149' "$AWAY"
variant bottomin "$START" 'm drag 162 119 162 89' "$AWAY"
variant corner "$START" 'm drag 208 119 248 149' "$AWAY"
variant cornerin "$START" 'm drag 208 119 168 89' "$AWAY"
variant skew "$START" 'm drag 208 119 248 119' "$AWAY"
variant inside "$START" 'm drag 140 100 120 80' "$AWAY"
variant again "$START" 'm drag 208 119 248 149' "$AWAY" 'm dclick 150 90; sleep 1' 'step chosen' 'm drag 248 149 208 119' "$AWAY"
variant undo "$START" 'm drag 208 119 248 149' 'm hold 90 9 G3-undo-menu > /dev/null' 'm key alt+z; sleep 0.5'
variant delete "$START" 'm key BackSpace'
variant line 'm type Alpha' 'm menu 139 9 170 203; sleep 1.2; m click 481 294; sleep 1' 'm dclick 300 91; sleep 1' 'step chosen' 'm drag 536 88 436 88' "$AWAY"
EDIT='m hold 90 9 G3-names-$step > /dev/null'
variant names 'm type "Alpha "; insert box' "step=insert; $EDIT" 'm type " bravo"; m dclick 150 90; sleep 1' \
  'm drag 208 94 248 94' "step=right; $EDIT" 'm drag 182 119 182 149' "step=bottom; $EDIT" 'm drag 140 100 120 80' "step=inside; $EDIT"
variant during "$START" 'm dragshot 208 94 248 94 G3-during-right > /dev/null' 'm dragshot 182 119 182 149 G3-during-bottom > /dev/null' \
  'm dragshot 140 100 120 80 G3-during-inside > /dev/null' 'm dragshot 248 149 288 179 G3-during-corner > /dev/null'
"$H/wn" stop > /dev/null

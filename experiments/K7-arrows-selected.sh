#!/bin/bash
# K7: the movement keys with text selected: from which end do they go?
#
# Four one-line paragraphs, and in them a selection: fwd (a drag from the second to the third line), back
# (the same backwards), word (a double click on "golf"), para (a triple click on the second), align (⇧⌘R
# with the insertion point in the second), all (⌘A) and wordback (⇧⌥← twice from within the third). Then
# the key: up, down, wleft and wright (with Option), start and end (⌘← and ⌘→), top and bottom (⌘↑ and
# ⌘↓), oup and odown (⌥↑ and ⌥↓); and "#". Each variant (selection-key) once after a fresh boot, logged
# (docs/K7/<v>.log), photographed (K7-<v>) and saved (<v>.wn).
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/K7
m() { "$H/m" "$@"; }
ONLY=" $* "
mkdir -p "$OUT"
declare -A CHOOSE=(
  [fwd]='m drag 120 88 160 104' [back]='m drag 160 104 120 88' [word]='m dclick 150 88' [para]='m tclick 150 88'
  [align]='m click 150 88; sleep 0.5; m key alt+shift+r' [all]='m key alt+a'
  [wordback]='m click 160 104; sleep 0.5; m key shift+super+Left; m key shift+super+Left'
)
declare -A KEY=(
  [up]=Up [down]=Down [wleft]=super+Left [wright]=super+Right [start]=alt+Left [end]=alt+Right
  [top]=alt+Up [bottom]=alt+Down [oup]=super+Up [odown]=super+Down
)
for choice in fwd back word para align all wordback; do
  for key in up down wleft wright start end top bottom oup odown; do
    name=$choice-$key
    if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then continue; fi
    "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
    export M_LOG=$OUT/$name.log; : > "$M_LOG"
    m type 'Alpha bravo charlie delta.'; m key Return; m type 'Echo foxtrot golf hotel.'; m key Return
    m type 'India juliet kilo lima.'; m key Return; m type 'Mike november oscar papa.'; sleep 0.5
    eval "${CHOOSE[$choice]}"; sleep 0.8
    m key "${KEY[$key]}"; sleep 0.8; m type '#'; sleep 0.5
    unset M_LOG
    m move 790 590; sleep 0.5; m shot "K7-$name" > /dev/null
    "$H/savedoc" "K7 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
    echo "$name done"
  done
done
"$H/wn" stop > /dev/null

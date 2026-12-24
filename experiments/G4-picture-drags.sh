#!/bin/bash
# G4: dragging a chosen picture's handles with Shift, Option or Command held, and how far outside its
# frame a press still takes hold of it. As G3: each variant after a fresh boot, "Alpha ", G1's picture
# of 100 by 60 (at x 112 to 211, y 64 to 123), " bravo" and a double click on the picture; logged
# (docs/G4/<v>.log), photographed (G4-<v>) and saved (<v>.wn).
#   s..., o..., c...   with Shift, Option and Command: right (the right handle 40 to the right and 10
#              down), bottom (the bottom one 30 down, 10 right), corner (40 right, 10 down), cornerdown
#              (10 right, 30 down), inside (from the middle, 20 left and 10 up)
#   nearright nearbottom nearcorner nearleft   a press 0 to 5 pixels outside that edge, or diagonally
#              outside the lower right corner, and a drag of 20 pixels, photographed (G4-<v>-<n>), and back
#              again before letting go; the picture is chosen anew for each
#   beside     "Alpha", the picture and "bravo" without spaces, a double click on "Alpha", "x" typed
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/G4
SHARED=$LAB/shared/G1
m() { "$H/m" "$@"; }
ONLY=" $* "
mkdir -p "$OUT"
"$PY" "$H/testpict" "$SHARED"
insert() { # insert NAME: the picture from the shared volume, in the Insert dialog
  (unset M_LOG; OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Unix:G1:$1" > /dev/null)
  printf 'insert\t%s\n' "$1" >> "$M_LOG"; sleep 2
}
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in 'm type "Alpha "; insert box; m type " bravo"; m dclick 150 90; sleep 1' "$@"; do
    eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5
  done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "G4-$name" > /dev/null
  "$H/savedoc" "G4 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
for mod in 's shift' 'o super' 'c alt'; do
  read -r letter key <<< "$mod"
  variant "${letter}right" "m drag 208 94 248 104 $key"
  variant "${letter}bottom" "m drag 162 119 172 149 $key"
  variant "${letter}corner" "m drag 208 119 248 129 $key"
  variant "${letter}cornerdown" "m drag 208 119 218 149 $key"
  variant "${letter}inside" "m drag 140 100 120 90 $key"
done
if [ "$ONLY" == "  " ] || [[ "$ONLY" == *" beside "* ]]; then
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/beside.log; : > "$M_LOG"
  m type Alpha; insert box; m type bravo; m dclick 90 120; sleep 1; m shot G4-beside > /dev/null; m type x; sleep 0.5
  unset M_LOG
  "$H/savedoc" "G4 beside" "$OUT/beside.wn" > /dev/null || echo "beside: not saved"
  echo "beside done"
fi
near() { local n; for n in 0 1 2 3 4 5; do m dclick 150 90; sleep 0.6; eval "m dragback $1 G4-$name-$n"; sleep 0.6; done; }
variant nearright "near '\$((211 + n)) 94 \$((231 + n)) 94'"
variant nearbottom "near '162 \$((123 + n)) 162 \$((143 + n))'"
variant nearcorner "near '\$((211 + n)) \$((123 + n)) \$((231 + n)) \$((143 + n))'"
variant nearleft "near '\$((112 - n)) 90 \$((92 - n)) 90'"
"$H/wn" stop > /dev/null

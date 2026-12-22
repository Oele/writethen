#!/bin/bash
# K3: what Option-Left and Option-Right take as a word. M2's document (three paragraphs, the
# third "Don't stop: it's 3.14 or 2,5 and e-mail's fine;  two  spaces."); a click puts the
# insertion point at the end of the text, or at the start of the third paragraph (x 30, y 200),
# or after or before "12,345" on the third line; then the keys, then "#", saved with line breaks
# to $WRITETHEN_LAB/docs/K3/<variant>.txt. Give variant names as arguments to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/K3
m() { "$H/m" "$@"; }
keys() { local n=$1 k=$2 i; for i in $(seq 1 "$n"); do m key "$k"; sleep 0.25; done; }

TEXT='The quick brown fox jumps over the lazy dog, while seven well-known wizards quietly hex the jovial boxer; meanwhile a sphinx of black quartz judges my vow (and five boxing wizards jump quickly over 12,345 hazy mountains). Pack my box with five dozen liquor jugs, then grab every last waltzing nymph for quick jigs and vex the bad fjord: "How razorback-jumping frogs can level six piqued gymnasts!" Amazingly few discotheques provide jukeboxes.'
THIRD="Don't stop: it's 3.14 or 2,5 and e-mail's fine;  two  spaces."

ONLY=" $* "
variant() { # name, click x y, presses, key
  local name=$1 x=$2 y=$3 n=$4 k=$5
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"   # the actions, for the core's replay tests
  m type "$TEXT"; m key Return; m type 'Golf hotel india.'; m key Return; m type "$THIRD"; sleep 0.5
  m click "$x" "$y"; sleep 0.4
  keys "$n" "$k"
  m type '#'; sleep 0.3
  unset M_LOG
  "$H/savedoc" "K3 $name" "$OUT/$name.txt" textlb > /dev/null
  m discard
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close

for n in 1 2 3 4 5 6 7 8 9 10 11 12; do variant left$n 500 200 $n super+Left; done
for n in 1 2 3 4 5 6 7 8 9 10 11 12; do variant right$n 30 200 $n super+Right; done
variant digitsleft 485 104 1 super+Left
variant digitsright 440 104 1 super+Right
variant hyphenleft 511 72 1 super+Left
variant hyphenright 437 72 1 super+Right
"$H/wn" stop > /dev/null

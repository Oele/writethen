#!/bin/bash
# M2: what M1 left open. M1's document plus a third paragraph with apostrophes, decimals and two
# spaces in a row: "Don't stop: it's 3.14 or 2,5 and e-mail's fine;  two  spaces." (on line 9,
# y 200; WriteNow types the apostrophes as curly ones). Mouse actions, then "#", saved with line
# breaks to $WRITETHEN_LAB/docs/M2/<variant>.txt. Give variant names as arguments to run only
# those.
#
# Character spans (screen x): line 3 (y 104): "(" 169-174, "1" of 12,345 441-449, its comma
# 457-461, "4" 469-477. Line 9: "D" 73-81, the apostrophe of "Don't" 95-99, its "t" 99-105,
# the point of 3.14 177-180, its "4" 188-196, the comma of 2,5 225-229, "i" of e-mail 298-303,
# the two spaces before "two" 352-356 and 356-360. Line 1: "r" of "brown" 143-149, so x 146 is
# halfway in paper coordinates (a tie).
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/M2
m() { "$H/m" "$@"; }

TEXT='The quick brown fox jumps over the lazy dog, while seven well-known wizards quietly hex the jovial boxer; meanwhile a sphinx of black quartz judges my vow (and five boxing wizards jump quickly over 12,345 hazy mountains). Pack my box with five dozen liquor jugs, then grab every last waltzing nymph for quick jigs and vex the bad fjord: "How razorback-jumping frogs can level six piqued gymnasts!" Amazingly few discotheques provide jukeboxes.'
THIRD="Don't stop: it's 3.14 or 2,5 and e-mail's fine;  two  spaces."

ONLY=" $* "
variant() { # name, then mouse commands, each one m command as a string
  local name=$1 c; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"   # the actions, for the core's replay tests
  m type "$TEXT"; m key Return; m type 'Golf hotel india.'; m key Return; m type "$THIRD"; sleep 0.5
  for c in "$@"; do eval "m $c"; sleep 0.5; done
  m move 790 590; sleep 0.2
  m type '#'; sleep 0.3
  unset M_LOG
  "$H/savedoc" "M2 $name" "$OUT/$name.txt" textlb > /dev/null
  m discard
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close

variant d12 'dclick 445 104'
variant dcomma 'dclick 459 104'
variant d4 'dclick 473 104'
variant dparen 'dclick 171 104'
variant dDon 'dclick 77 200'
variant dapos 'dclick 97 200'
variant dt 'dclick 102 200'
variant dpoint 'dclick 178 200'
variant d314 'dclick 192 200'
variant d25 'dclick 227 200'
variant demail 'dclick 300 200'
variant dspace1 'dclick 354 200'
variant dspace2 'dclick 358 200'
variant r146 'click 146 72'
variant gap78 'click 161 78'
variant gap79 'click 161 79'
variant cmdclick 'drag 161 72 161 72 alt'
variant optclick 'drag 161 72 161 72 super'
"$H/wn" stop > /dev/null

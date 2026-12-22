#!/bin/bash
# L2: line breaking cases that L1 left open: soft hyphens, tabs, justified text, en dashes and
# slashes, a size drawn from TrueType outlines, the outline, shadow, condense and extend styles,
# and bold in fonts whose family record gives style extras.
#
# Each variant is a new document built by its commands (format choices and typing), saved as
# WriteNow and as "Text with line breaks" to $WRITETHEN_LAB/docs/L2/<variant>.{wn,txt}, as L1
# does. Give variant names as arguments to run only those.
#
# Menus: Font title x 252, items at x 290: Helvetica y 75, Times 155. Style title x 336, items
# at x 360: Outline y 91, Shadow 107, Condense 123, Extend 139. Size > Other... is Shift-Cmd-O.
# Option-hyphen types an en dash; Command-hyphen a soft hyphen.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/L2
m() { "$H/m" "$@"; }
font() { m menu 252 9 290 "$1"; sleep 0.3; }
style() { m menu 336 9 360 "$1"; sleep 0.3; }
other_size() { m key alt+shift+o; sleep 1.2; m type "$1"; sleep 0.3; m key Return; sleep 0.8; }
# A word typed in pieces with a soft hyphen between them.
soft() { local first=1 piece; for piece in "$@"; do
  if [ $first = 0 ]; then m key alt+minus; sleep 0.2; fi; m type "$piece"; first=0; done; }
# Words with a tab after each.
tabbed() { local w; for w in "$@"; do m type "$w"; m key Tab; sleep 0.1; done; }

TEXT='The quick brown fox jumps over the lazy dog, while seven well-known wizards quietly hex the jovial boxer; meanwhile a sphinx of black quartz judges my vow (and five boxing wizards jump quickly over 12,345 hazy mountains). Pack my box with five dozen liquor jugs, then grab every last waltzing nymph for quick jigs and vex the bad fjord: "How razorback-jumping frogs can level six piqued gymnasts!" Amazingly few discotheques provide jukeboxes.'

ONLY=" $* "
variant() { # name, then the commands that build the document
  local name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  for c in "$@"; do eval "$c"; sleep 0.2; done
  sleep 0.5; m move 790 590; sleep 0.3; m shot "L2-$name" > /dev/null
  "$H/savedoc" "L2 $name" "$OUT/$name.wn" > /dev/null
  "$H/savedoc" "L2 $name t" "$OUT/$name.txt" textlb > /dev/null
  m close
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close   # the untitled document WriteNow opens with: every variant starts from no window

# Soft hyphens in long words that reach the end of a line, in Geneva 12 and 14.
variant softhyphen "m type 'The quick brown fox jumps over the lazy dog, while seven well-known '" \
  "soft su per cal i frag i lis tic ex pi al i do cious" "m type ' wizards quietly hex the jovial boxer; meanwhile a sphinx of black quartz judges my '" \
  "soft in com pre hen si bil i ties" "m type ' and more words follow to fill the lines.'"
variant softhyphen14 "other_size 14" "m type 'The quick brown fox jumps over the lazy dog, while '" \
  "soft su per cal i frag i lis tic ex pi al i do cious" "m type ' wizards quietly hex the jovial boxer; meanwhile '" \
  "soft in com pre hen si bil i ties" "m type ' and more words follow.'"
# Tabs: default stops at 1.5", 2" and 6"; what a tab does after the last stop.
variant tabs "tabbed Alpha Bravo Charlie Delta Echo Foxtrot Golf Hotel India Juliet Kilo Lima Mike November Oscar Papa"
variant tabslong "tabbed Alphabetical Bravissimo Charlieston Deltawave Echolocation Foxtrotting Golfcourse Hotelier"
variant justified "m click 73 36" "m click 110 53" "m click 400 300" "m type \"\$TEXT\""
variant dashes "m type 'The quick brown fox jumps over the lazy dog while seven wizards hex the jovial boxer'" \
  "m key super+minus" "m type 'and/or the sphinx of black quartz judges my vow and five boxing wizards'" \
  "m key super+minus" "m type 'jump quickly over the hazy mountains/hills of the far north and the bad fjord.'"
variant geneva11 "other_size 11" "m type \"\$TEXT\""
variant times13 "font 155" "other_size 13" "m type \"\$TEXT\""
variant outline "style 91" "m type \"\$TEXT\""
variant shadow "style 107" "m type \"\$TEXT\""
variant condense "style 123" "m type \"\$TEXT\""
variant extend "style 139" "m type \"\$TEXT\""
variant timesbold "font 155" "m key alt+b" "m type \"\$TEXT\""
variant helveticabold "font 75" "m key alt+b" "m type \"\$TEXT\""
"$H/wn" stop > /dev/null

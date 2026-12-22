#!/bin/bash
# L1: where WriteNow breaks lines, for comparison with WriteThen's line breaking.
#
# Each variant is a new document: a font, size or style is chosen first, then one paragraph of
# fixed text is typed. The document is saved as WriteNow and as "Text with line breaks" to
# $WRITETHEN_LAB/docs/L1/<variant>.{wn,txt}, the second holding WriteNow's own line breaks.
# Give variant names as arguments to run only those.
#
# Menus: Font title x 252, items at x 290: Courier y 43, Geneva 59, Helvetica 75, New York
# 107, Palatino 123, Times 155. Size title x 293, items at x 320: 9 Point y 27, 10 Point 43,
# 14 Point 75, 18 Point 91, 24 Point 107.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/L1
m() { "$H/m" "$@"; }
font() { m menu 252 9 290 "$1"; sleep 0.3; }
size() { m menu 293 9 320 "$1"; sleep 0.3; }

TEXT='The quick brown fox jumps over the lazy dog, while seven well-known wizards quietly hex the jovial boxer; meanwhile a sphinx of black quartz judges my vow (and five boxing wizards jump quickly over 12,345 hazy mountains). Pack my box with five dozen liquor jugs, then grab every last waltzing nymph for quick jigs and vex the bad fjord: "How razorback-jumping frogs can level six piqued gymnasts!" Amazingly few discotheques provide jukeboxes.'
LONG="Start $(printf 'x%.0s' $(seq 1 90)) end of the long word, and a second line follows here."

ONLY=" $* "
variant() { # name, the text, then the commands that set the format before typing
  local name=$1 text=$2; shift 2
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  for c in "$@"; do eval "$c"; sleep 0.3; done
  m type "$text"; sleep 0.5
  m move 790 590; sleep 0.3; m shot "L1-$name" > /dev/null
  "$H/savedoc" "L1 $name" "$OUT/$name.wn" > /dev/null
  "$H/savedoc" "L1 $name t" "$OUT/$name.txt" textlb > /dev/null
  m close
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close   # the untitled document WriteNow opens with: every variant starts from no window

variant geneva12 "$TEXT"
variant geneva9 "$TEXT" "size 27"
variant geneva10 "$TEXT" "size 43"
variant geneva14 "$TEXT" "size 75"
variant geneva24 "$TEXT" "size 107"
variant times12 "$TEXT" "font 155"
variant courier12 "$TEXT" "font 43"
variant helvetica12 "$TEXT" "font 75"
variant newyork12 "$TEXT" "font 107"
variant palatino12 "$TEXT" "font 123"
variant bold12 "$TEXT" "m key alt+b"
variant italic12 "$TEXT" "m key alt+i"
variant longword "$LONG"
"$H/wn" stop > /dev/null

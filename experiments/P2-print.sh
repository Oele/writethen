#!/bin/bash
# P2: what WriteNow sends to the printer. Each variant is a new document, printed with
# LaserWriter 8 to a PostScript file (harness/printps) to $WRITETHEN_LAB/docs/P2/<variant>.ps
# and saved as WriteNow to <variant>.wn; the PostScript gives every piece of text's position
# in points and every page break. Give variant names as arguments to run only those.
#
#   plain      "Alpha bravo charlie." (Geneva 12)
#   geneva     L1's paragraph in Geneva 12 (its screen line breaks are known)
#   times      the same paragraph in Times 12
#   lines60    60 one-line paragraphs "Line 01" to "Line 60" in Geneva 12: page breaks
#
# Font menu (title x 252, items x 290): Times y 155.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/P2
m() { "$H/m" "$@"; }
font() { m menu 252 9 290 "$1"; sleep 0.3; }
TEXT='The quick brown fox jumps over the lazy dog, while seven well-known wizards quietly hex the jovial boxer; meanwhile a sphinx of black quartz judges my vow (and five boxing wizards jump quickly over 12,345 hazy mountains). Pack my box with five dozen liquor jugs, then grab every last waltzing nymph for quick jigs and vex the bad fjord: "How razorback-jumping frogs can level six piqued gymnasts!" Amazingly few discotheques provide jukeboxes.'
lines() { local i; for i in $(seq -w 1 60); do m type "Line $i"; if [ "$i" != 60 ]; then m key Return; fi; done; }

ONLY=" $* "
variant() {
  local name=$1 c; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.3; done
  unset M_LOG
  m move 790 590; sleep 0.3; m shot "P2-$name" > /dev/null
  "$H/printps" "P2 $name" "$OUT/$name.ps" > /dev/null
  "$H/savedoc" "P2 $name w" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant plain "m type 'Alpha bravo charlie.'"
variant geneva 'm type "$TEXT"'
variant times 'font 155' 'm type "$TEXT"'
variant lines60 lines
"$H/wn" stop > /dev/null

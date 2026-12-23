#!/bin/bash
# PC1: what the Color palette (Style ▸ Color) shows of the colour the text has. Pictures
# PC1-<variant>-<step> with the palette open; nothing is chosen while one is taken.
#   black    "Alpha", selected
#   chosen   the same in the palette's row 2, column 3 (from 1), with the pointer on Color
#   over     the same, with the pointer on another swatch (row 6, column 5), and on one of row 1
#   caret    red typed after black: at the end, and after ← to between the black letters
#   mixed    "Alpha " black and "bravo" red, both selected; the other way round
#   far      a document of WriteThen's whose "bravo" has a colour the palette does not have (1212, 5656,
#            9a9a in place of aaaa, 0, 0); farnamed: one of WriteNow's changed the same way, with the name
#            of the red still beside it; near: aaaa, 0101, 0; classic: the cyan every document has
#   style    the Paragraph Style dialog: before and after a colour is chosen
#   cell     a table's cell filled with its palette's tool 8: the tool's palette afterwards, in that cell
#            and in the next
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
m() { "$H/m" "$@"; }
held() { m hold 336 9 "PC1-$name-$1" 380 187 "${@:2}" > /dev/null; sleep 0.5; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  for c in "$@"; do eval "$c"; sleep 0.5; done
  echo "$name done"
}
new() { m new; sleep 0.5; }
opened() { # the document NAME from the lab's sources/PC1, with "bravo" selected
  mkdir -p "$LAB/shared/PC1/.finf"; cp "$LAB/sources/PC1/$1" "$LAB/shared/PC1/$1"
  { printf 'nX^2nX^n\001\000'; head -c 22 /dev/zero; } > "$LAB/shared/PC1/.finf/$1"
  "$H/opendoc" "Unix:PC1:$1"; sleep 1; m dclick 129 72
}
variant black new 'm type Alpha; m key alt+a' 'held open'
variant chosen new 'm type Alpha; m key alt+a; m color 1 2' 'held open'
variant over new 'm type Alpha; m key alt+a; m color 1 2' 'held one 435 189 471 234' 'held two 435 189 462 189'
variant caret new 'm type Alpha; m color 1 2; m type bravo' 'held end' 'm key Left Left Left Left Left Left Left' 'held within'
variant mixed new 'm type "Alpha "; m color 1 2; m type bravo; m key alt+a' 'held black' 'm key Right; m key Return; m type "Alpha "; m color 0 0; m type bravo; m key super+shift+Left; m key super+shift+Left' 'held red'
for v in far farnamed near classic; do variant $v "opened $v" 'held open'; done
variant style new 'm submenu 200 9 240 123 410 123; sleep 1.5; m shot PC1-style-dialog > /dev/null' 'held before' 'm color 4 3' 'held after'
popup() { m popup 471 271 "PC1-$name-$1" > /dev/null; sleep 1; }
table() { # Insert Table… with 2 columns and 2 rows
  m key alt+shift+t; sleep 1.5
  m dclick 368 331; sleep 0.3; m type 2; m key Tab; m type 2; sleep 0.3
  m key Return; sleep 2
}
variant cell new table 'm click 100 91; m type A1' 'popup before' 'm pick 471 271 489 278; sleep 1' 'popup after' 'm key Tab; sleep 0.5' 'popup next'
"$H/wn" stop > /dev/null

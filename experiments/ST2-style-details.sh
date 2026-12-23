#!/bin/bash
# ST2: details of paragraph styles, each variant once, in a new document, logged for the
# core's replay tests (docs/ST2/<variant>.log) and saved (<variant>.wn):
#   order      "Alpha", ⇧⌘Y, the name "Aardvark" typed over the selected name, Return; the
#              Paragraph Styles submenu held open (shot ST2-order-psub): where does a new
#              style sort?
#   bodybold   "Alpha bravo.", bravo bold (double click, ⌘B), the paragraph 14 point (triple
#              click, Size ▸ 14), a click in the paragraph, Paragraph Styles ▸ Body Style: what
#              does Body Style keep?
#   headerbold the same with Header Style
#   twopara    "Alpha", Return, "Beta"; Alpha 14 point; a selection from Alpha to the end of
#              Beta, ⇧⌘Y, Return: which format does the style take, which paragraphs get it?
#   clicksel   "Alpha bravo.", a double click on bravo, a click in it a second later, "X":
#              does a click inside a selection place the insertion point?
# Then the saved "order" document is opened again (shot ST2-reopen): are the style pop-ups
# at the window's bottom shown for a document that has a style of its own?
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/ST2
SHARED=$LAB/shared/ST2
m() { "$H/m" "$@"; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 0.8; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "ST2-$name" > /dev/null
  "$H/savedoc" "ST2 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name saved"
}
NEW='m key shift+alt+y; sleep 2'
OK='m key Return; sleep 1.5'
SIZE14='m menu 293 9 320 75'

mkdir -p "$OUT" "$SHARED/.finf"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant order 'm type Alpha' "$NEW" 'm type Aardvark' "$OK" \
  'm hold 200 9 ST2-order-psub 240 123 > /dev/null'
variant bodybold "m type 'Alpha bravo.'" 'm dclick 125 70' 'm key alt+b' 'm tclick 80 70' "$SIZE14" \
  'm click 80 70' 'pstyle 171'
variant headerbold "m type 'Alpha bravo.'" 'm dclick 125 70' 'm key alt+b' 'm tclick 80 70' "$SIZE14" \
  'm click 80 70' 'pstyle 219'
variant twopara 'm type Alpha' 'm key Return' 'm type Beta' 'm tclick 80 70' "$SIZE14" \
  'm click 80 70' 'm sclick 300 90' "$NEW" "$OK"
variant clicksel "m type 'Alpha bravo.'" 'm dclick 125 70' 'sleep 1' 'm click 125 70' 'm type X'
if [ -f "$OUT/order.wn" ]; then
  cp "$OUT/order.wn" "$SHARED/order"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/order"; head -c 22 /dev/zero >> "$SHARED/.finf/order"
  "$H/opendoc" "Unix:ST2:order" > /dev/null; sleep 1
  m move 790 590; sleep 0.5; m shot ST2-reopen > /dev/null
  m close
  echo "order reopened"
fi
"$H/wn" stop > /dev/null

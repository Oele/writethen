#!/bin/bash
# ST4b: more of the style commands, after ST4 (which see), each variant once in a new document
# after a fresh boot, logged (docs/ST4b/<v>.log), photographed before the last command
# (ST4b-<v>-before) and after it (ST4b-<v>), and saved (<v>.wn):
#   removesize   TEXT, Select All, Header Style; a click in the first paragraph, "Alpha"
#                selected (⌥⇧→), Size ▸ 18; Paragraph Styles ▸ Remove
#   removeruler  TEXT, Select All, Header Style; a click in the first paragraph, the ruler
#                activated (73,36) and its right-alignment button (168,53); Paragraph Styles ▸
#                Remove
#   cremovelocal "Alpha bravo charlie.", bravo bold 18 point made Character Style-1; bravo
#                double-clicked, ⌘I; Character Styles ▸ Remove
#   premovechar  the same, then Paragraph Styles ▸ Remove instead
#   addruler     TEXT, Select All, Header Style; the first paragraph triple-clicked, the ruler
#                activated and its right-alignment button; Add to Style (⇧⌘Z)
#   addbody      TEXT, the first paragraph triple-clicked, Size ▸ 18; Add to Style: Body Style
#   nextmid      "Alpha bravo"; New…, Size ▸ 18 in the dialog, Next paragraph use: Header Style,
#                OK; a click after the text, ← six times (after "Alpha"); Return
#   keyshift     TEXT; New…, Size ▸ 18, ⌘ Key: ⇧⌘M (y 356), OK; a click in the first
#                paragraph; ⇧⌘M
#   keyf5        the same with F5 (y 420)
#   importclash  a source document saved on Macintosh HD as "ST4b source": "Source" made a
#                paragraph style "Imported" of 18 points; closed; a new document "Alpha", New…,
#                the name "Imported", Size ▸ 14, OK; Custom ▸ Import Styles… from the source
# TEXT is "Alpha bravo charlie.", Return, "Delta echo.". Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ST4b
m() { "$H/m" "$@"; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 1; }
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 1; }
size() { m menu 293 9 320 "$1"; sleep 0.8; }
TEXT="m type 'Alpha bravo charlie.'; m key Return; m type 'Delta echo.'"
HEADERALL='m key alt+a; sleep 0.5; pstyle 219'
CNEW='m dclick 125 70; m key alt+b; sleep 0.5; size 91; cstyle 139; sleep 1; m key Return; sleep 1.5'
RIGHT='m click 73 36; sleep 0.8; m click 168 53; sleep 0.8'
NEW18='pstyle 123; sleep 1; size 91'
source_doc() {
  m type Source; sleep 0.3
  pstyle 123; sleep 1; size 91; m type Imported; sleep 0.3; m key Return; sleep 1.5
  "$H/savedoc" "ST4b source" "$OUT/source.wn" > /dev/null
  m close; sleep 1
  m new
}
ONLY=" $* "
variant() {
  local c last; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  last=${*: -1}
  for c in "${@:1:$#-1}"; do eval "$c"; sleep 0.5; done
  m move 790 590; sleep 0.5; m shot "ST4b-$name-before" > /dev/null
  eval "$last"; sleep 1.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "ST4b-$name" > /dev/null
  "$H/savedoc" "ST4b $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
variant removesize "$TEXT" "$HEADERALL" 'm click 80 70' 'm key shift+super+Right' 'size 91' 'pstyle 139'
variant removeruler "$TEXT" "$HEADERALL" 'm click 80 70' "$RIGHT" 'pstyle 139'
variant cremovelocal "m type 'Alpha bravo charlie.'" "$CNEW" 'm dclick 125 70' 'm key alt+i' 'cstyle 155'
variant premovechar "m type 'Alpha bravo charlie.'" "$CNEW" 'm dclick 125 70' 'm key alt+i' 'pstyle 139'
variant addruler "$TEXT" "$HEADERALL" 'm tclick 80 70' "$RIGHT" 'm key alt+shift+z'
variant addbody "$TEXT" 'm tclick 80 70' 'size 91' 'm key alt+shift+z'
variant nextmid "m type 'Alpha bravo'" "$NEW18" 'm pick 383 251 383 330' 'm key Return; sleep 1.5' \
  'm click 300 75' 'm key Left Left Left Left Left Left' 'm key Return'
variant keyshift "$TEXT" "$NEW18" 'm pick 265 229 265 356' 'm key Return; sleep 1.5' 'm click 80 70' \
  'm key alt+shift+m'
variant keyf5 "$TEXT" "$NEW18" 'm pick 265 229 265 420' 'm key Return; sleep 1.5' 'm click 80 70' 'm key F5'
variant importclash 'source_doc' 'm type Alpha' 'pstyle 123; sleep 1; m type Imported; size 75' \
  'm key Return; sleep 1.5' \
  'OPENDOC_MENU="200 9 240 203" "$H/opendoc" "Macintosh HD:ST4b source"; sleep 2'
"$H/wn" stop > /dev/null

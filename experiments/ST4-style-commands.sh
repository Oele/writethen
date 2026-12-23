#!/bin/bash
# ST4: the remaining style commands, each variant once in a new document after a fresh boot,
# logged (docs/ST4/<v>.log), photographed after its last step (ST4-<v>) and saved (<v>.wn).
# TEXT is "Alpha bravo charlie.", Return, "Delta echo.".
#   premove      TEXT, Select All, Header Style; a click in the first paragraph; Paragraph
#                Styles ▸ Remove; the submenu held open (ST4-premove-sub)
#   premovelocal the same with "Alpha" made 18 point before Remove
#   cremove      "Alpha bravo charlie.", bravo bold and 18 point, Character Styles ▸ New…, OK;
#                bravo double-clicked; Character Styles ▸ Remove
#   addsize      TEXT, Select All, Header Style; the first paragraph triple-clicked, Size ▸ 18;
#                Add to Style (⇧⌘Z): does the second paragraph follow?
#   addruler     the same with the ruler's right-alignment button (clicked twice: the first
#                click only activates the ruler) instead of Size ▸ 18
#   addchar      "Alpha bravo charlie.", bravo bold 18 point made Character Style-1, charlie
#                given it too; bravo double-clicked, ⌘I, Add to Style: does charlie follow?
#   cmdkey       TEXT; Paragraph Styles ▸ New…, Size ▸ 18 in the dialog, ⌘ Key: ⌘5, OK (the
#                style goes to the second paragraph, which holds the insertion point); a click
#                in the first paragraph, ⌘5; the submenu held open (ST4-cmdkey-sub)
#   nextuse      "Alpha"; New…, Size ▸ 18 in the dialog, Next paragraph use: Header Style, OK;
#                a click after the text, Return, "Bravo"
#   import       a source document saved on Macintosh HD as "ST4 source": "Source" made a
#                paragraph style "Imported" of 18 points, then bold and Character Style-1;
#                closed; a new document "Alpha", Custom ▸ Import Styles… from it; both
#                submenus held open (ST4-import-psub, ST4-import-csub)
# Pop-ups in the dialog (ST4a): ⌘ Key at 265,229 (⌘5 at y 260), Next paragraph use at
# 383,251 (Body Style 282, Footer 298, Footnote 314, Header 330, Table 346).
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ST4
m() { "$H/m" "$@"; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 1; }
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 1; }
size() { m menu 293 9 320 "$1"; sleep 0.8; }
add() { m key alt+shift+z; sleep 1.5; m shot "ST4-$name-add" > /dev/null; }
TEXT="m type 'Alpha bravo charlie.'; m key Return; m type 'Delta echo.'"
HEADERALL='m key alt+a; sleep 0.5; pstyle 219'
CNEW='m dclick 125 70; m key alt+b; sleep 0.5; size 91; cstyle 139; sleep 1; m key Return; sleep 1.5'
NEW18='pstyle 123; sleep 1; size 91'
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "ST4-$name" > /dev/null
  "$H/savedoc" "ST4 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
source_doc() {
  m type Source; sleep 0.3
  pstyle 123; sleep 1; size 91; m type Imported; sleep 0.3; m key Return; sleep 1.5
  m tclick 80 72; sleep 0.5; m key alt+b; sleep 0.5; cstyle 139; sleep 1; m key Return; sleep 1.5
  "$H/savedoc" "ST4 source" "$OUT/source.wn" > /dev/null
  m close; sleep 1
  m new
}
mkdir -p "$OUT"
variant premove "$TEXT" "$HEADERALL" 'm click 80 70' 'pstyle 139' \
  'm hold 200 9 ST4-premove-sub 240 123 > /dev/null'
variant premovelocal "$TEXT" "$HEADERALL" 'm click 80 70' 'm key shift+super+Right' 'size 91' 'pstyle 139'
variant cremove "m type 'Alpha bravo charlie.'" "$CNEW" 'm dclick 125 70' 'cstyle 155'
variant addsize "$TEXT" "$HEADERALL" 'm tclick 80 70' 'size 91' 'add'
variant addruler "$TEXT" "$HEADERALL" 'm tclick 80 70' 'm click 168 53' 'm click 168 53' 'add'
variant addchar "m type 'Alpha bravo charlie.'" "$CNEW" 'm dclick 190 70' 'cstyle 203' \
  'm dclick 125 70' 'm key alt+i' 'add'
variant cmdkey "$TEXT" "$NEW18" 'm pick 265 229 265 260' 'm key Return; sleep 1.5' 'm click 80 70' \
  'm key alt+5' 'm hold 200 9 ST4-cmdkey-sub 240 123 > /dev/null'
variant nextuse 'm type Alpha' "$NEW18" 'm pick 383 251 383 330' 'm key Return; sleep 1.5' \
  'm click 300 75' 'm key Return' 'm type Bravo'
variant import 'source_doc' 'm type Alpha' \
  'OPENDOC_MENU="200 9 240 203" "$H/opendoc" "Macintosh HD:ST4 source"; sleep 2' \
  'm hold 200 9 ST4-import-psub 240 123 > /dev/null' 'm hold 200 9 ST4-import-csub 240 139 > /dev/null'
"$H/wn" stop > /dev/null

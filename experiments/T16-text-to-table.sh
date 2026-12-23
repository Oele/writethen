#!/bin/bash
# T16: Format ▸ Text to Table (⇧⌘T), the name Insert Table has while text is selected. Each
# variant after a fresh boot in a new document, logged (docs/T16/<v>.log), photographed
# (T16-<v>-menu with the Format menu held open before the command, T16-<v>-asked right after it,
# T16-<v> at the end) and saved (<v>.wn). A dialog comes, "Text To Table:", with the eight
# formats of Insert Table's; Return is its OK.
#   tabs       "a<Tab>b<Tab>c" and "d<Tab>e<Tab>f", Select All
#   ragged     "a<Tab>b<Tab>c", "d", "e<Tab>f", Select All
#   one        "one line", Select All
#   lines      "one", "two", "three" without tabs, Select All
#   middle     "above", "a<Tab>b", "c<Tab>d", "below": the two in the middle selected
#   part       the same, from within "a…" to within "c…"
#   word       "one two three", "two" selected by a double click
#   blank      "a<Tab>b", an empty line, "c<Tab>d", Select All
#   long       a first cell with more text than fits, "b", Select All
#   bold       "a<Tab>b" with "a" bold, "c<Tab>d", Select All
#   allbold    "a<Tab>b", "c<Tab>d", all bold: what are the empty lines round the table?
#   times      the same with "a<Tab>b" alone in Times 18, the sixth format
#   ruler      "a<Tab>b" centred, a paragraph without tabs, Select All
#   margins    "a<Tab>b" with its left margin at 2 inches, a new line, "plain", Select All
#   six        a line with six tabs, Select All
#   undo       as tabs, then the Edit menu (T16-undo-edit) and Undo
#   back       as tabs, then a click in a cell and Table to Text
#   format     as tabs, with the sixth format picked in the dialog (black first row)
#   typed      as tabs, then "z": where does typing go?
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T16
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T16-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.4; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T16-$name" > /dev/null
  "$H/savedoc" "T16 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
T='m key Tab'
R='m key Return'
ALL='m key alt+a'
TABLE='m hold 139 9 "T16-$name-menu" > /dev/null; sleep 0.5; m key alt+shift+t; sleep 1.5; step asked; m key Return; sleep 1.5; step made'
PICK='m key alt+shift+t; sleep 1.5; m click 375 244; sleep 0.5; step asked; m key Return; sleep 1.5; step made'
AB="m type a; $T; m type b"
CD="m type c; $T; m type d"
variant tabs "$AB; $T; m type c; $R; m type d; $T; m type e; $T; m type f" "$ALL" "$TABLE"
variant ragged "$AB; $T; m type c; $R; m type d; $R; m type e; $T; m type f" "$ALL" "$TABLE"
variant one "m type 'one line'" "$ALL" "$TABLE"
variant lines "m type one; $R; m type two; $R; m type three" "$ALL" "$TABLE"
FOUR="m type above; $R; $AB; $R; $CD; $R; m type below"
variant middle "$FOUR" 'm drag 74 88 74 120' "$TABLE"
variant part "$FOUR" 'm drag 78 88 78 104' "$TABLE"
variant word "m type 'one two three'" 'm dclick 100 72' "$TABLE"
variant blank "$AB; $R; $R; $CD" "$ALL" "$TABLE"
variant long "m type 'This first cell holds more words than its share of the column has room for, so they wrap.'; $T; m type b" "$ALL" "$TABLE"
variant bold "$AB; $R; $CD" 'm click 74 72' 'm key shift+Right' 'm key alt+b' 'm key alt+a' "$TABLE"
variant allbold "$AB; $R; $CD" "$ALL" 'm key alt+b' "$TABLE"
variant times "$AB; $R; $CD" 'm click 74 72' 'm key shift+alt+Right' 'm menu 252 9 290 155; sleep 0.5' 'm menu 293 9 320 91; sleep 0.5' 'step font' "$ALL" "$PICK"
variant ruler "$AB" 'm click 73 36; sleep 0.8' 'm click 139 53; sleep 0.5' 'm click 400 300; sleep 0.8' \
  'm key alt+Down' "$R" 'm type plain' "$ALL" "$TABLE"
variant margins "$AB" 'm click 73 36; sleep 0.8' 'm drag 73 36 145 36; sleep 0.8' 'm click 400 300; sleep 0.8' \
  'm key alt+Down' "$R" 'm type plain' "$ALL" "$TABLE"
variant six "for c in a b c d e f; do m type \$c; $T; done; m type g" "$ALL" "$TABLE"
variant undo "$AB; $R; $CD" "$ALL" "$TABLE" 'm hold 90 9 T16-undo-edit > /dev/null' 'm key alt+z'
variant back "$AB; $R; $CD" "$ALL" "$TABLE" 'm click 120 91' 'm menu 139 9 170 107; sleep 1'
variant format "$AB; $R; $CD" "$ALL" "$PICK"
variant typed "$AB; $R; $CD" "$ALL" "$TABLE" 'm type z'
"$H/wn" stop > /dev/null

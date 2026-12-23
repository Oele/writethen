#!/bin/bash
# PR1: WriteNow Preferences…, "Preserve … after Editing Custom Style" (two small pictures stand for a
# paragraph and characters; it starts checked): what becomes of changes by hand when a style is edited
# with it off. Each variant after a fresh boot, with it cleared first; logged from there and saved
# (docs/PR1/<variant>.wn), pictures PR1-<variant>-<n>. The list's rows as in ES1 and ES2.
#   chars     "Alpha bravo charlie.", bravo bold and charlie 14 point by hand; Body Style made 18 point
#   on        the same with the preference left on
#   ruler     "Alpha", Return, "Beta", Alpha centred by hand; Body Style made 18 point
#   centre    the text of chars; Body Style centred
#   same      the text of chars; Body Style's dialog and OK, nothing changed
#   based     two paragraphs, the first in Header Style, the second in Body Style, each with a word made
#             bold by hand; Body Style made 18 point
#   header    the same text; Header Style made right-aligned
#   inchar    bravo in a new bold character style and then italic by hand; Body Style made 18 point
#   char      bravo in that style and italic by hand, charlie italic by hand and in none; the character
#             style made 18 point
#   charruler as char with the paragraph centred by hand
#   add       as based without Header Style: the first paragraph made 18 point, Add to Style
#   undo      chars, then ⌘Z
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/PR1
m() { "$H/m" "$@"; }
shot() { n=$((n + 1)); m move 790 590; sleep 0.8; m shot "PR1-$name-$n" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; n=0; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  m new
  m menu 53 9 80 283; sleep 2; [ "$name" = on ] || m click 255 260; sleep 0.5; shot; m click 535 367; sleep 1.5
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at $c"; break; }; sleep 0.5; done
  unset M_LOG
  shot
  "$H/savedoc" "PR1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
SIZE14='m menu 293 9 320 75' SIZE18='m menu 293 9 320 91'
CENTRE='m click 73 36; sleep 0.8; m click 139 53; sleep 0.5; m click 400 300; sleep 0.5'
OK='m key Return; sleep 1.5'
# Edit… of the style in the list's row at y.
edit() { m key shift+alt+e; sleep 2; m click 260 "$1"; sleep 0.5; m click 396 352; sleep 2; }
BODY='edit 173' HEADER='edit 221' OWN='edit 269'
CHARS=("m type 'Alpha bravo charlie.'" 'm dclick 125 70' 'm key alt+b' 'm dclick 165 70' "$SIZE14" 'm click 400 300' shot)
TWO=("m type 'Alpha bravo'" 'm key Return' "m type 'Charlie delta'")
BOLDS=('m dclick 125 86' 'm key alt+b')
STYLE=('m dclick 125 70' 'm submenu 200 9 240 139 410 139; sleep 2' 'm menu 336 9 380 91; sleep 0.5' "$OK" 'm key alt+i')
mkdir -p "$OUT"
variant chars "${CHARS[@]}" "$BODY" "$SIZE18" "$OK"
variant on "${CHARS[@]}" "$BODY" "$SIZE18" "$OK"
variant ruler 'm type Alpha' 'm key Return' 'm type Beta' 'm click 80 70' "$CENTRE" shot "$BODY" "$SIZE18" "$OK"
variant centre "${CHARS[@]}" "$BODY" 'm click 139 53' shot "$OK"
variant same "${CHARS[@]}" "$BODY" "$OK"
HEADERFIRST=('m click 80 70' 'm submenu 200 9 240 123 410 219; sleep 1' 'm dclick 325 70' 'm key alt+b' shot)
variant based "${TWO[@]}" "${BOLDS[@]}" "${HEADERFIRST[@]}" "$BODY" "$SIZE18" "$OK"
variant header "${TWO[@]}" "${BOLDS[@]}" "${HEADERFIRST[@]}" "$HEADER" 'm click 168 53' shot "$OK"
variant inchar "m type 'Alpha bravo charlie.'" "${STYLE[@]}" 'm click 400 300' shot "$BODY" "$SIZE18" "$OK"
variant char "m type 'Alpha bravo charlie.'" "${STYLE[@]}" 'm dclick 172 70' 'm key alt+i' 'm click 400 300' shot "$OWN" shot "$SIZE18" "$OK"
variant charruler "m type 'Alpha bravo charlie.'" "${STYLE[@]}" "$CENTRE" shot "$OWN" "$SIZE18" "$OK"
variant add "${TWO[@]}" "${BOLDS[@]}" 'm tclick 80 70' "$SIZE18" shot 'm key shift+alt+z; sleep 1'
variant undo "${CHARS[@]}" "$BODY" "$SIZE18" "$OK" shot 'm key alt+z; sleep 1'
"$H/wn" stop > /dev/null

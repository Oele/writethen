#!/bin/bash
# E9: the spaces round a word that is cut, copied and pasted. (T11 double: "A1" double-clicked,
# copied and pasted after "C3" gave "C3 A1".) Each variant types "Alpha bravo charlie." in a new
# document, selects a word, cuts or copies it and pastes it somewhere, types "#" where the
# insertion point then is, and saves the text. Give variant names as arguments to run only those.
#
# Geneva 12 on line 1 (y 72): "Alpha" spans x 73-108, "bravo" 112-146, "charlie." from 150.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/E9
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.25; done; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type "Alpha bravo charlie."; sleep 0.3
  for c in "$@"; do eval "$c"; sleep 0.4; done
  m type '#'; sleep 0.3
  unset M_LOG
  "$H/savedoc" "E9 $name" "$OUT/$name.txt" text > /dev/null
  m discard
  echo "$name done"
}
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
WORD='m dclick 129 72'
COPY='k alt+c'
CUT='k alt+x'
PASTE='k alt+v'
variant cut "$WORD" "$CUT"
variant cutfirst 'm dclick 90 72' "$CUT"
variant cutlast 'm dclick 170 72' "$CUT"
variant delete "$WORD" 'k BackSpace'
variant middle "$WORD" "$COPY" 'm click 171 72' "$PASTE"
variant before 'm dclick 129 72' "$COPY" 'm click 73 72' "$PASTE"
variant after "$WORD" "$COPY" 'm click 109 72' "$PASTE"
variant start "$WORD" "$COPY" 'm click 150 72' "$PASTE"
variant end "$WORD" "$COPY" 'm click 400 72' "$PASTE"
variant over 'm dclick 90 72' "$COPY" "$WORD" "$PASTE"
variant overpart 'm dclick 90 72' "$COPY" 'm drag 119 72 133 72' "$PASTE"
variant dragged 'm drag 113 72 146 72' "$COPY" 'm click 109 72' "$PASTE"
variant draggedspace 'm drag 113 72 150 72' "$COPY" 'm click 109 72' "$PASTE"
variant part 'm drag 119 72 146 72' "$COPY" 'm click 109 72' "$PASTE"
variant words 'm ddrag 90 72 129 72' "$COPY" 'k alt+Right' 'k Left' "$PASTE"
variant bracket "$WORD" "$COPY" 'k alt+Right' 'm type " ("' "$PASTE"
variant dash "$WORD" "$COPY" 'k alt+Right' 'm type " x-"' "$PASTE"
variant newline "$WORD" "$COPY" 'k alt+Right' 'k Return' "$PASTE" "$PASTE"
variant moved "$WORD" "$CUT" 'm click 73 72' "$PASTE"
variant undone "$WORD" "$COPY" 'm click 109 72' "$PASTE" 'k alt+z'
variant cutdragged 'm drag 113 72 146 72' "$CUT"
variant typedafter "$WORD" "$COPY" 'm click 109 72' "$PASTE" 'm type s'
# "delta" after an opening bracket, a quotation mark or a slash, cut; "bravo" pasted after such a mark.
variant cutbracket 'm type " (delta echo)"' 'm dclick 217 72' "$CUT"
variant cutquote "m type ' \"delta echo\"'" 'm dclick 217 72' "$CUT"
variant cutslash 'm type " x/delta echo"' 'm dclick 225 72' "$CUT"
variant pastesquare "$WORD" "$COPY" 'k alt+Right' "m type ' ['" "$PASTE"
variant pastequote "$WORD" "$COPY" 'k alt+Right' "m type ' \"'" "$PASTE"
variant pasteless "$WORD" "$COPY" 'k alt+Right' "m type ' <'" "$PASTE"
"$H/wn" stop > /dev/null

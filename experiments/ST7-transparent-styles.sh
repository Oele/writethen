#!/bin/bash
# ST7: character styles made with Transparent chosen in the Character Style dialog's Style menu
# (ST6). Each variant types "one two three", makes a style from the insertion point's or a
# word's format, applies it to words that have a style of their own and saves the document
# ($WRITETHEN_LAB/docs/ST7/<variant>.wn), with photos ST7-<variant>[-…].
#
#   opaque      a new style: Bold, left Opaque; applied to the italic word "two"
#   tbold       the same with Transparent chosen first
#   tplain      Transparent and nothing else; applied to the italic word
#   tunder      Transparent with Outline; the word italic with a dashed underline
#   tstrike     Transparent with Strike Thru; the word bold
#   toff        a transparent Bold style on an italic word, then No Character Style on it
#   twice       a transparent Bold style on a word that is bold by hand
#   edit        a transparent Bold style on an italic word; Edit/Delete Style: Italic added
#   editopaque  the same, made opaque in Edit/Delete Style
#   editplain   the same, made Plain Text (still transparent) in Edit/Delete Style
#   twiceplain  as twice, then the style made Plain Text in Edit/Delete Style
#   ohand       an opaque Bold style on a plain word, Italic by hand, then No Character Style
#   osize       the same with 24 points by hand instead of Italic
#   thand       a transparent Bold style on a plain word, Italic by hand, No Character Style
#   ooff        an opaque Bold style on an italic word, then No Character Style
#   tpara       a transparent Bold style on an italic word, then Header Style on the paragraph
#   opara       an opaque Bold style on a plain word, Italic by hand, then Header Style
#   tselect     a transparent Bold style on all of "one two three" with "two" italic
#   nostyle     No Character Style on a word made bold by hand, in no character style
#   tover       a word in an opaque Italic style, then a transparent Bold style on it
#   oover       a word in an opaque Italic style made 24 points by hand, then an opaque Bold one
#   tpitalic    a word in a transparent Bold style, then a new italic paragraph style on all
#   tbody       a word in a transparent Bold style, then Body Style made italic in Edit…
#   obody       the same with an opaque Bold style
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ST7
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.25; done; }
style() { m menu 336 9 380 "$1"; sleep 0.4; }         # the Style menu, the usual one
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 1.5; }  # Character Styles: 139 New…, 187 none, 203 the first
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 1.5; }  # Paragraph Styles: 171 Body, 219 Header
shot() { m move 790 590; sleep 0.3; m shot "ST7-$name${1:+-$1}" > /dev/null; }
two() { m dclick 108 72; sleep 0.4; }                 # the word "two" in "one two three"
# In the Character Style dialog the Style menu's items lie 48 pixels lower, below Opaque (31; a
# drag to 27 or 28 chose nothing) and Transparent (43).
OPAQUE=31 TRANSPARENT=43 PLAIN=75 BOLD=91 ITALIC=107 OUTLINE=139 STRIKE=203
WORD=135
make() { # make ITEM...: New… with those items chosen, on the unformatted word three, then OK
  local i
  m dclick "$WORD" 72; sleep 0.4; cstyle 139
  for i in "$@"; do style "$i"; done
  shot dialog; m key Return; sleep 1
}
edit() { # edit ITEM...: Edit/Delete Style, the document's own character style, Edit…, items, OK
  local i
  k shift+alt+e; sleep 1.5; m click 300 269; sleep 0.5; shot list; m click 396 352; sleep 1.5
  for i in "$@"; do style "$i"; done
  shot edited; m key Return; sleep 1
}
body() { # Edit/Delete Style, Body Style, Edit…, Italic, OK
  k shift+alt+e; sleep 1.5; m click 300 173; sleep 0.5; shot list; m click 396 352; sleep 1.5
  style 59; shot edited; m key Return; sleep 1
}
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type 'one two three'; sleep 0.4
  for c in "$@"; do eval "$c"; sleep 0.4; done
  unset M_LOG
  shot
  "$H/savedoc" "ST7 $name" "$OUT/$name.wn" > /dev/null
  m closeany
  echo "$name done"
}
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant opaque two 'k alt+i' 'make $BOLD' two 'cstyle 203'
variant tbold two 'k alt+i' 'make $TRANSPARENT $BOLD' two 'cstyle 203'
variant tplain two 'k alt+i' 'make $TRANSPARENT' two 'cstyle 203'
variant tunder two 'k alt+i; m submenu 336 9 380 75 460 155' 'make $TRANSPARENT $OUTLINE' two 'cstyle 203'
variant tstrike two 'k alt+b' 'make $TRANSPARENT $STRIKE' two 'cstyle 203'
variant toff two 'k alt+i' 'make $TRANSPARENT $BOLD' two 'cstyle 203' two 'cstyle 187'
variant twice two 'k alt+b' 'make $TRANSPARENT $BOLD' two 'cstyle 203'
variant edit two 'k alt+i' 'make $TRANSPARENT $BOLD' two 'cstyle 203' 'edit $ITALIC'
variant editopaque two 'k alt+i' 'make $TRANSPARENT $BOLD' two 'cstyle 203' 'edit $OPAQUE'
variant editplain two 'k alt+i' 'make $TRANSPARENT $BOLD' two 'cstyle 203' 'edit $PLAIN'
variant twiceplain two 'k alt+b' 'make $TRANSPARENT $BOLD' two 'cstyle 203' 'edit $PLAIN'
variant ohand 'make $BOLD' two 'cstyle 203' 'k alt+i' 'cstyle 187'
variant osize 'make $BOLD' two 'cstyle 203' 'm menu 293 9 330 107' 'cstyle 187'
variant thand 'make $TRANSPARENT $BOLD' two 'cstyle 203' 'k alt+i' 'cstyle 187'
variant ooff two 'k alt+i' 'make $BOLD' two 'cstyle 203' 'cstyle 187'
variant tpara two 'k alt+i' 'make $TRANSPARENT $BOLD' two 'cstyle 203' 'pstyle 219'
variant opara 'make $BOLD' two 'cstyle 203' 'k alt+i' 'pstyle 219'
variant tselect two 'k alt+i' 'make $TRANSPARENT $BOLD' 'k alt+a' 'cstyle 203'
variant nostyle two 'k alt+b' 'cstyle 187'
variant tover 'make $ITALIC' two 'cstyle 203' 'WORD=82 make $TRANSPARENT $BOLD' two 'cstyle 219'
variant oover 'make $ITALIC' two 'cstyle 203' 'm menu 293 9 330 107' 'WORD=82 make $BOLD' two 'cstyle 219'
variant tpitalic 'make $TRANSPARENT $BOLD' 'm click 200 72' 'k shift+alt+y; sleep 1; style 59; shot para; m key Return'
variant tbody 'make $TRANSPARENT $BOLD' body
variant obody 'make $BOLD' body
"$H/wn" stop > /dev/null

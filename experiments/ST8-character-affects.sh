#!/bin/bash
# ST8: the Affects boxes in the dialog of a character style based on none, which a paragraph
# style's dialog does not have, and undoing what the style dialogs did. Each variant types "one
# two three", makes "two" italic and 24 points by hand, does what is listed and saves the
# document ($WRITETHEN_LAB/docs/ST8/<variant>.wn), with photos ST8-<variant>[-…].
#
#   nosize      New…: Bold, the Size box cleared; applied to "two"
#   nostyle     New…: 18 points, the Style box cleared; applied to "two"
#   nochars     New…: Bold, all five boxes cleared; applied to "two"
#   cleared     New…: the Size box cleared first, then Size ▸ 18; applied to "two"
#   nosizeoff   as nosize, then No Character Style on "two"
#   editbox     as nosize; Edit/Delete Style: the Size box checked again
#   editclear   New…: Bold, applied to "two"; Edit/Delete Style: the Size box cleared, 18 points
#   based       as nosize; a second style based on it (made on "one"), applied to "two"
#   addsize     as nosize, then Add to Style with "two", still 24 points, selected
#   addboth     as nosize, "two" made italic, then Add to Style
#   addsame     New…: Bold, on "three", then Add to Style
#   addruler    the same with the paragraph centred before Add to Style
#   addthin     New…: Transparent and Bold, on "three", made not bold; Add to Style
#   addtrans    New…: Transparent and Bold, applied to "two", which stays italic; Add to Style
#   addundo     as nosize, "two" made italic, Add to Style, then ⌘Z
#   remove      as nosize, "two" made italic, then Character Styles ▸ Remove
#   premove     Paragraph Styles ▸ Remove
#   newundo     New…: Bold, on "three", then ⌘Z
#   newredo     the same and ⌘Z once more
#   pnewundo    Paragraph Styles ▸ New…: Bold, then ⌘Z
#   editundo    Edit/Delete Style: Body Style italic, then ⌘Z
#   delundo     New…: Bold, on "three"; Edit/Delete Style: Delete, then ⌘Z
#   editnew     Edit/Delete Style: Body Style 18 points; then New…: Bold, on "three"
#   editmany    Edit/Delete Style on Body Style five times, 18 and 24 points in turn
#   editsmall   Edit/Delete Style: Body Style 10 points
#   editgrown   Edit/Delete Style: Body Style 24 points, then 10
#   delnew      New…: Bold, on "three"; deleted; New…: Italic, on "one"
#   footnumber  a footnote; Edit/Delete Style: Footnote Number Style's Super/Sub cleared
#   footsize    a footnote; Edit/Delete Style: Footnote Number Style made 18 points
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ST8
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.25; done; }
size() { m menu 293 9 330 "$1"; sleep 0.4; }            # 91: 18 points, 107: 24
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 1.5; }  # 139 New…, 187 none, 203 the first
shot() { m move 790 590; sleep 0.3; m shot "ST8-$name${1:+-$1}" > /dev/null; }
edit_menu() { m hold 90 9 "ST8-$name-$1" > /dev/null; sleep 0.3; }
word() { m dclick "$1" 72; sleep 0.4; }
two() { word 108; }
bold() { m menu 336 9 380 91; sleep 0.4; }              # in the Character Style dialog
pstyle_item() { m menu 336 9 380 "$1"; sleep 0.4; }     # in the Paragraph Style dialog
box() { m click 238 "$1"; sleep 0.4; }                  # 276 Font, 292 Size, 308 Style, 324, 340
ok() { shot dialog; m key Return; sleep 1; }
list() { # list Y: Edit/Delete Style, the row at Y chosen
  k shift+alt+e; sleep 1.5; m click 300 "$1"; sleep 0.5; shot list
}
edit() { list "$1"; m click 396 352; sleep 1.5; }       # and Edit…
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type 'one two three'; sleep 0.4
  two; k alt+i; size 107
  for c in "$@"; do eval "$c"; sleep 0.4; done
  unset M_LOG
  shot
  "$H/savedoc" "ST8 $name" "$OUT/$name.wn" > /dev/null
  m closeany
  echo "$name done"
}
# The words with "two" at 24 points: "three" further to the right, all lower.
THREE='m dclick 165 80; sleep 0.4'
TWO='m dclick 118 78; sleep 0.4'
ONE='m dclick 82 82; sleep 0.4'
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
NOSIZE='eval "$THREE"; cstyle 139; bold; box 292; ok; eval "$TWO"; cstyle 203'
variant nosize "$NOSIZE"
variant nostyle 'eval "$THREE"; cstyle 139; size 91; box 308; ok' "$TWO" 'cstyle 203'
variant nochars 'eval "$THREE"; cstyle 139; bold; for y in 276 292 308 324 340; do box $y; done; ok' "$TWO" 'cstyle 203'
variant cleared 'eval "$THREE"; cstyle 139; box 292; size 91; ok' "$TWO" 'cstyle 203'
variant nosizeoff "$NOSIZE" "$TWO" 'cstyle 187'
variant editbox "$NOSIZE" 'edit 269; box 292; ok'
variant editclear 'eval "$THREE"; cstyle 139; bold; ok' "$TWO" 'cstyle 203' 'edit 269; size 91; box 292; ok'
variant based "$NOSIZE" 'eval "$ONE"; cstyle 139; m pick 347 251 347 283; ok' "$TWO" 'cstyle 219'
variant addsize "$NOSIZE" "$TWO" 'k shift+alt+z; edit_menu menu'
variant addboth "$NOSIZE" "$TWO" 'k alt+i; k shift+alt+z'
variant addsame 'eval "$THREE"; cstyle 139; bold; ok' 'k shift+alt+z'
variant addruler 'eval "$THREE"; cstyle 139; bold; ok' 'm click 300 30; sleep 0.4; m click 139 53; sleep 0.6; shot centred' 'm dclick 351 166; sleep 0.4; shot chosen; k shift+alt+z'
variant addthin 'eval "$THREE"; cstyle 139; m menu 336 9 380 43; bold; ok' 'k alt+b; k shift+alt+z'
variant addtrans 'eval "$THREE"; cstyle 139; m menu 336 9 380 43; bold; ok' "$TWO" 'cstyle 203' 'k shift+alt+z'
variant addundo "$NOSIZE" "$TWO" 'k alt+i; k shift+alt+z; k alt+z; edit_menu after'
variant remove "$NOSIZE" "$TWO" 'k alt+i; cstyle 155; edit_menu menu'
variant premove 'm submenu 200 9 240 123 410 139; sleep 1; edit_menu menu'
variant newundo 'eval "$THREE"; cstyle 139; bold; ok; edit_menu menu; k alt+z; edit_menu after'
variant newredo 'eval "$THREE"; cstyle 139; bold; ok; k alt+z; sleep 0.5; k alt+z; edit_menu after'
variant pnewundo 'k shift+alt+y; sleep 1; pstyle_item 43; ok; edit_menu menu; k alt+z; edit_menu after'
variant editundo 'edit 173; pstyle_item 59; ok; edit_menu menu; k alt+z; edit_menu after'
variant delundo 'eval "$THREE"; cstyle 139; bold; ok; list 269; m click 324 352; sleep 1; shot alert; edit_menu menu; k alt+z; edit_menu after'
variant editnew 'edit 173; m menu 293 9 330 91; ok' 'm dclick 180 80; sleep 0.4; cstyle 139; bold; ok'
variant editmany 'for y in 91 107 91 107 91; do edit 173; m menu 293 9 330 "$y"; ok; done'
variant editsmall 'edit 173; m menu 293 9 330 43; ok'
variant editgrown 'for y in 107 43; do edit 173; m menu 293 9 330 "$y"; ok; done'
variant delnew 'eval "$THREE"; cstyle 139; bold; ok; list 269; m click 324 352; sleep 1' 'eval "$ONE"; cstyle 139; m menu 336 9 380 107; ok'
variant footnumber 'm click 300 80; k shift+alt+n; m type Note; sleep 0.4; edit 262; box 298; ok'
variant footsize 'm click 300 80; k shift+alt+n; m type Note; sleep 0.4; edit 262; size 91; ok'
"$H/wn" stop > /dev/null

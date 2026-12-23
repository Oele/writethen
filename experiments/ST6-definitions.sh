#!/bin/bash
# ST6: how the style dialogs word a definition (spec/dialogs.md). Nothing is saved: photos only,
# taken after each change while the dialog is open.
#
#   chars    the Paragraph Style dialog (New…): each item of the Style menu and Underline
#            submenu, some together, sizes, fonts, raised and lowered text (ST6-chars-<step>)
#   transparent  the Character Style dialog, whose Style menu has Opaque and Transparent above
#            the others, 48 pixels lower: Transparent with some styles, Opaque again
#   colors   the Paragraph Style dialog: each of the palette's 88 colours
#            (ST6-color-<row>-<column>)
#   based    the Paragraph Style dialog based on Body Style: boxes of both columns checked
#   paras    the Paragraph Style dialog: the ruler's alignments, spacings, margins and tab stops
#            (ST6-paras-<step>), the definition scrolled down where it is longer
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
: "${WRITETHEN_LAB:?}"
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.25; done; }
style() { m menu 336 9 380 "$1"; sleep 0.3; }
under() { m submenu 336 9 380 75 460 "$1"; sleep 0.3; }
size() { m menu 293 9 320 "$1"; sleep 0.3; }
font() { m menu 252 9 290 "$1"; sleep 0.3; }
pstyle() { m submenu 200 9 240 123 410 123; sleep 1.5; }
cstyle() { m submenu 200 9 240 139 410 139; sleep 1.5; }
x() { python3 -c "print(round(1 + 72 * $1))"; }   # ruler x for a position in inches
step() { # step NAME COMMAND...: does it, then takes the photo
  local n=$1; shift
  "$@"; sleep 0.5
  m move 790 590; sleep 0.3; m shot "ST6-$v-$n" > /dev/null
}
scrolled() { m click 613 340; sleep 0.3; m click 613 340; sleep 0.3; m click 613 340; sleep 0.5; m move 790 590; sleep 0.3; m shot "ST6-$v-$1-end" > /dev/null; }
finish() { m key alt+period; sleep 1; m closeany; echo "$v done"; }

transparent() {
  m new; m type Alpha; sleep 0.3; cstyle
  step start true
  step transparent style 43
  step bold style 91
  step italic style 107
  step outline style 139
  step single m submenu 336 9 380 123 460 123
  step dotted m submenu 336 9 380 123 460 219
  step strike style 203
  step super style 267
  m hold 336 9 "ST6-$v-menu" > /dev/null; sleep 0.3
  step boldoff style 91
  step plain style 75
  step opaque style 31
  step opaquebold style 91
  finish
}
chars() {
  m new; m type Alpha; sleep 0.3; pstyle
  step bold style 43
  step bolditalic style 59
  step single under 75
  step outline style 91
  step shadow style 107
  step condense style 123
  step extend style 139
  step strike style 155
  step plain style 31
  step strikeonly style 155
  style 31
  step double under 91
  step thick under 107
  step gray under 123
  step charcoal under 139
  step dashed under 155
  step dotted under 171
  style 31
  step super style 219
  step superplus style 219
  step raised k alt+h
  step none style 235
  step sub style 251
  step lowered k alt+l alt+l
  style 235
  step size24 size 107
  step font font 155
  step larger k alt+k
  finish
}
based() {
  m new; m type Alpha; sleep 0.3; pstyle
  step body m pick 383 272 383 304
  step size m click 238 314
  step left m click 334 298
  step both m click 334 346
  step spacing m click 334 362
  step nochar m click 238 314
  finish
}
colors() {
  local r c
  v=color
  m new; m type Alpha; sleep 0.3; pstyle
  for r in $(seq 0 10); do for c in $(seq 0 7); do step "$r-$c" m color "$r" "$c"; done; done
  finish
}
paras() {
  m new; m type Alpha; sleep 0.3; pstyle
  step start true
  scrolled start
  step justify m click 110 53
  step center m click 139 53
  step right m click 168 53
  step space1 m click 356 53
  step space2 m click 378 53
  step space2 m click 378 53
  step fixed m click 442 53
  step left125 m drag 73 36 "$(x 1.25)" 36
  step first1125 m drag "$(x 1.25)" 41 "$(x 1.125)" 41
  step first175 m drag "$(x 1.125)" 41 "$(x 1.75)" 41
  step right7 m drag "$(x 7.5)" 36 "$(x 7)" 36
  step tabs m drag 251 53 "$(x 3)" 36
  m drag 278 53 "$(x 4)" 36; sleep 0.4
  step tabs2 m drag 299 53 "$(x 5.0625)" 36
  scrolled tabs2
  for t in 1.5 2 3 4 5.0625 6; do m drag "$(x $t)" 36 "$(x $t)" 100; sleep 0.4; done
  step notabs true
  scrolled notabs
  finish
}
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
for v in ${*:-chars transparent based colors paras}; do "$v"; done
"$H/wn" stop > /dev/null

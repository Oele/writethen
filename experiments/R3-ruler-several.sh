#!/bin/bash
# R3: the ruler on three paragraphs of which the second, "Bravo", has a ruler of its own; what
# Shift and Command do beyond R1. "Alpha", "Bravo" and "Charlie" are typed, Bravo's ruler is
# changed, everything selected with the ruler active, and something dragged or clicked. Log,
# document and screenshots as in R2. Each variant after a fresh boot.
#   What Shift compares (the left margin from 1 to 1.5 inches; Bravo has):
#     shtab       one tab more
#     shalign     another alignment
#     shspace     a line spacing one point larger
#     shfixed     Fixed line spacing
#     shfirst     its first line half an inch further in
#     shright     its right margin half an inch further in
#     shsame      nothing of its own
#   Command (Bravo's margin elsewhere):
#     cmdpast     its left margin at 5 inches, the drag 3 inches to the right
#     cmdoff      its left margin at 0, the drag half an inch to the left
#     cmdright    its right margin half an inch further in, the right margin dragged out half an inch
#     cmdfirst    its first line half an inch further in, the first line dragged half an inch
#     cmdtab      its first tab at 1.75 inches, the first tab dragged from 1.5 to 1.25 inches
#   Shift with a tab and with a button, Command with a button:
#     shtabdrag   Bravo centred; the first tab dragged with Shift
#     shbutton    Bravo with a tab more; a click with Shift on right alignment
#     cmdspace    Bravo's spacing 3 points larger; a click with Command on the button for more
#   No key:
#     plainfirst  its first line half an inch further in, the left margin dragged half an inch
#     plaintab    its first tab at 1.75 inches, the first tab dragged from 1.5 to 1.25 inches
#     plainnew    Bravo with a tab more; a new tab from its well
#     plainspace  Bravo's spacing 3 points larger; a click on the button for more
#     plainoff    Bravo with a tab more; the first tab dragged off the ruler
#     plainpast   Bravo's right margin half an inch further in; the left margin dragged past both
#   Command with a margin past the other one, all three alike:
#     cmdself     the left margin dragged to 560
#     cmdswap     Bravo's left margin at 2 inches; the left margin dragged to 560
#     cmdhang     Bravo's first line half an inch further out; the left margin dragged 0.75 inch out
#   A button held as long as a drag takes, without and with Command:
#     hold        all alike; the button for more spacing
#     cmdalign    Bravo centred; right alignment with Command
#     cmdfixed    Bravo's spacing 3 points larger; Fixed/Flexible with Command
#   What goes along without a key:
#     plainmore   Bravo Fixed; the button for more spacing
#     plainfixed  Bravo's spacing 3 points larger; Fixed/Flexible
#     plainflip   Bravo Fixed; Fixed/Flexible
#     plainvalue  Bravo Fixed and 3 points larger; 30 in the "Line spacing:" dialog
#     plainsame   Bravo centred; left alignment, which Alpha has
#     plainstay   Bravo's left margin at 2 inches; the left margin moved one pixel, back to its place
#   Others:
#     both        Bravo's left margin at 2 inches; the drag with Shift and Command
#     undo        the same with Command, then Command-Z
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/R3
m() { "$H/m" "$@"; }

ONLY=" $* "
variant() { # name, then Bravo's changes, "--", the steps with everything selected
  local c
  name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type Alpha; m key Return; m type Bravo; m key Return; m type Charlie; sleep 0.5
  m click 150 88; sleep 0.5; m click 73 36; sleep 0.8
  for c in "$@"; do
    if [ "$c" = -- ]; then c='m key alt+a; sleep 0.8; m shot "R3-$name-before" > /dev/null'; fi
    eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.6
  done
  unset M_LOG
  m move 790 590; sleep 0.4; m shot "R3-$name" > /dev/null
  m click 400 300; sleep 0.5
  "$H/savedoc" "R3 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
LEFT='m drag 73 36 109 36'
variant shtab 'm drag 227 53 289 36' -- "$LEFT shift"
variant shalign 'm click 139 53' -- "$LEFT shift"
variant shspace 'm click 378 53' -- "$LEFT shift"
variant shfixed 'm click 442 53' -- "$LEFT shift"
variant shfirst 'm drag 73 41 109 41' -- "$LEFT shift"
variant shright 'm drag 541 36 505 36' -- "$LEFT shift"
variant shsame -- "$LEFT shift"
variant cmdpast 'm drag 73 36 361 36' -- 'm drag 73 36 289 36 alt'
variant cmdoff 'm drag 73 36 1 36' -- 'm drag 73 36 37 36 alt'
variant cmdright 'm drag 541 36 505 36' -- 'm drag 541 36 577 36 alt'
variant cmdfirst 'm drag 73 41 109 41' -- 'm drag 73 41 109 41 alt'
variant cmdtab 'm drag 109 36 127 36' -- 'm drag 109 36 91 36 alt'
variant shtabdrag 'm click 139 53' -- 'm drag 109 36 91 36 shift'
variant shbutton 'm drag 227 53 289 36' -- 'm sclick 168 53'
variant cmdspace 'm click 378 53' 'm click 378 53' 'm click 378 53' -- 'm drag 378 53 378 53 alt'
variant plainfirst 'm drag 73 41 109 41' -- "$LEFT"
variant plaintab 'm drag 109 36 127 36' -- 'm drag 109 36 91 36'
variant plainnew 'm drag 227 53 289 36' -- 'm drag 227 53 325 36'
variant plainspace 'm click 378 53' 'm click 378 53' 'm click 378 53' -- 'm click 378 53'
variant plainoff 'm drag 227 53 289 36' -- 'm drag 109 36 109 120'
variant plainpast 'm drag 541 36 505 36' -- 'm drag 73 36 560 36'
variant cmdself -- 'm drag 73 36 560 36 alt'
variant cmdswap 'm drag 73 36 145 36' -- 'm drag 73 36 560 36 alt'
variant cmdhang 'm drag 73 41 37 41' -- 'm drag 73 36 19 36 alt'
variant hold -- 'm drag 378 53 378 53'
variant cmdalign 'm click 139 53' -- 'm drag 168 53 168 53 alt'
variant cmdfixed 'm click 378 53' 'm click 378 53' 'm click 378 53' -- 'm drag 442 53 442 53 alt'
variant plainmore 'm click 442 53' -- 'm click 378 53'
variant plainfixed 'm click 378 53' 'm click 378 53' 'm click 378 53' -- 'm click 442 53'
variant plainflip 'm click 442 53' -- 'm click 442 53'
variant plainvalue 'm click 442 53' 'm click 378 53' 'm click 378 53' 'm click 378 53' -- 'm click 405 53' 'm type 30' 'm key Return'
variant plainsame 'm click 139 53' -- 'm click 80 53'
variant plainstay 'm drag 73 36 145 36' -- 'm drag 73 36 74 36'
variant both 'm drag 73 36 145 36' -- "$LEFT shift+alt"
variant undo 'm drag 73 36 145 36' -- "$LEFT alt" 'm key alt+z'
"$H/wn" stop > /dev/null

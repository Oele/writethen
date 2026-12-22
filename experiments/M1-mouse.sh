#!/bin/bash
# M1: where a click puts the insertion point, and what double and triple clicks, Shift-clicks
# and drags select.
#
# Each variant is a new document with K2's text: a paragraph that wraps over seven lines in
# Geneva 12 and "Golf hotel india." after it. Line k's text is at y 67+16k to 78+16k; the
# paper's left edge is at screen x 1, so the text starts at x 73. Then the variant's mouse
# actions, then "#" is typed (replacing a selection), and the text is saved with line breaks to
# $WRITETHEN_LAB/docs/M1/<variant>.txt. Give variant names as arguments to run only those.
#
# Positions on the first line (screen x of character edges): "w" of "brown" 156-167, "m" of
# "jumps" 215-226, the space after "quick" 132-136, the comma after "dog" 350-354, "known"
# 478-510 followed by a space to 514. On the fourth line, "12,345" runs from 441 to 485.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/M1
m() { "$H/m" "$@"; }

TEXT='The quick brown fox jumps over the lazy dog, while seven well-known wizards quietly hex the jovial boxer; meanwhile a sphinx of black quartz judges my vow (and five boxing wizards jump quickly over 12,345 hazy mountains). Pack my box with five dozen liquor jugs, then grab every last waltzing nymph for quick jigs and vex the bad fjord: "How razorback-jumping frogs can level six piqued gymnasts!" Amazingly few discotheques provide jukeboxes.'

ONLY=" $* "
variant() { # name, then mouse commands, each one m command as a string
  local name=$1 c; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"   # the actions, for the core's replay tests
  m type "$TEXT"; m key Return; m type 'Golf hotel india.'; sleep 0.5
  for c in "$@"; do eval "m $c"; sleep 0.5; done
  m move 790 590; sleep 0.2
  m type '#'; sleep 0.3
  unset M_LOG
  "$H/savedoc" "M1 $name" "$OUT/$name.txt" textlb > /dev/null
  m discard   # saved only as Text, so the document itself is unsaved
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close   # the untitled document WriteNow opens with: every variant starts from no window

# Single clicks inside characters, around their middles and edges.
variant w156 'click 156 72'
variant w157 'click 157 72'
variant w161 'click 161 72'
variant w162 'click 162 72'
variant w163 'click 163 72'
variant w166 'click 166 72'
variant m220 'click 220 72'
variant m221 'click 221 72'
# Beside the text.
variant end530 'click 530 72'
variant end600 'click 600 72'
variant left30 'click 30 88'
variant lastend 'click 400 184'
variant below 'click 300 300'
# Between the first and the second line.
variant gap80 'click 161 80'
variant gap81 'click 161 81'
variant gap82 'click 161 82'
# Double and triple clicks.
variant dbrown 'dclick 150 72'
variant dknown 'dclick 490 72'
variant dwell 'dclick 450 72'
variant dhyphen 'dclick 467 72'
variant dspace 'dclick 134 72'
variant dcomma 'dclick 352 72'
variant ddigits 'dclick 445 120'
variant dcomma2 'dclick 459 120'
variant tline2 'tclick 200 88'
# Extending.
variant shift 'click 161 72' 'sclick 200 104'
variant shiftback 'click 200 104' 'sclick 161 72'
variant drag 'drag 161 72 200 104'
variant ddrag 'ddrag 150 72 320 72'
variant dshift 'dclick 150 72' 'sclick 320 72'
variant shiftshrink 'click 161 72' 'sclick 200 104' 'sclick 300 72'
"$H/wn" stop > /dev/null

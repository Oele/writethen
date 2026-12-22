#!/bin/bash
# E1: which formatting text gets when it is typed, and which ruler a paragraph keeps when two
# are joined. Each variant builds a small document with the keyboard, saved as WriteNow and RTF
# to $WRITETHEN_LAB/docs/E1/<variant>.{wn,rtf}. Give variant names as arguments to run only
# those.
#
#   joinback   "Alpha bravo." centred, "Charlie delta." right-aligned; Delete at the start of
#              the second paragraph joins them
#   joinfwd    the same, forward delete at the end of the first paragraph
#   split      Return in the middle of a centred paragraph
#   afterbold  "Alpha bravo charlie." with "bravo" bold; "X" typed right after "bravo"
#   beforebold the same, "Y" typed right before "bravo"
#   replace    the same, "bravo" selected with Shift-Option-Left and replaced by "Z"
#   emptied    "Alpha " plain and "bravo" bold, all selected and deleted, then "Z" typed
#   firstbold  "bravo" bold at the start of the paragraph, "W" typed at the very start
#   mixed      the same as replace, but " bravo" (a plain space first) replaced by "Z"
#   ruler1     "Alpha bravo." centred, one click into the text afterwards, then "#"
#   ruler2     the same with two clicks into the text
#
# Ruler: a click at (73, 36) activates it for the paragraph with the insertion point; then
# centre at (139, 53), right at (168, 53). The first run showed that a click into the text then
# only makes the ruler inactive and leaves the insertion point at the start of the paragraph
# (ruler1 checks this); a second click at (400, 300) puts it at the end of the text.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/E1
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.25; done; }
align() { m click 73 36; sleep 0.8; m click "$1" 53; sleep 0.5; m click 400 300; sleep 0.5; m click 400 300; sleep 0.5; }
twopara() { m type 'Alpha bravo.'; align 139; m key Return; m type 'Charlie delta.'; align 168; }
boldword() { m type 'Alpha '; k alt+b; m type bravo; k alt+b; m type ' charlie.'; sleep 0.3; }

ONLY=" $* "
variant() {
  local name=$1 c; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"   # the actions, for the core's replay tests
  for c in "$@"; do eval "$c"; sleep 0.3; done
  m move 790 590; sleep 0.3; m shot "E1-$name" > /dev/null
  unset M_LOG
  "$H/savedoc" "E1 $name" "$OUT/$name.wn" > /dev/null
  "$H/savedoc" "E1 $name r" "$OUT/$name.rtf" rtf > /dev/null
  m close
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close

variant joinback twopara 'k alt+Left BackSpace'
variant joinfwd twopara 'k alt+Left Left Delete'
variant split "m type 'Alpha bravo charlie.'" 'align 139' 'k super+Left super+Left Return'
variant afterbold boldword 'k alt+Left super+Right super+Right' 'm type X'
variant beforebold boldword 'k alt+Left super+Right Right' 'm type Y'
variant replace boldword 'k alt+Left super+Right super+Right shift+super+Left' 'm type Z'
variant emptied "m type 'Alpha '" 'k alt+b' 'm type bravo' 'k alt+a BackSpace' 'm type Z'
variant firstbold 'k alt+b' 'm type bravo' 'k alt+b' "m type ' charlie.'" 'k alt+Left' 'm type W'
variant mixed boldword 'k alt+Left super+Right shift+super+Right' 'm type Z'
variant ruler1 "m type 'Alpha bravo.'" 'm click 73 36' 'sleep 0.8' 'm click 139 53' 'sleep 0.5' 'm click 400 300' 'sleep 0.5' "m type '#'"
variant ruler2 "m type 'Alpha bravo.'" 'align 139' "m type '#'"
"$H/wn" stop > /dev/null

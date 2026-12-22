#!/bin/bash
# K2: the keyboard questions K1 left open: what Option-Up and Option-Down do, what
# Option-Delete does, and Up and Down inside a paragraph of several lines.
#
# Each variant is a new document with two paragraphs: a long one that wraps over seven lines
# in Geneva 12 (L1's text), and "Golf hotel india.". The insertion point ends after "india.".
# Then the variant's keys are pressed and "#" is typed; the text is saved with line breaks to
# $WRITETHEN_LAB/docs/K2/<variant>.txt, so where "#" lands is seen line by line. Give variant
# names as arguments to run only those.
#
# Keys: alt = Command, super = Option.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/K2
m() { "$H/m" "$@"; }
keys() { local k; for k in "$@"; do m key "$k"; sleep 0.25; done; }

TEXT='The quick brown fox jumps over the lazy dog, while seven well-known wizards quietly hex the jovial boxer; meanwhile a sphinx of black quartz judges my vow (and five boxing wizards jump quickly over 12,345 hazy mountains). Pack my box with five dozen liquor jugs, then grab every last waltzing nymph for quick jigs and vex the bad fjord: "How razorback-jumping frogs can level six piqued gymnasts!" Amazingly few discotheques provide jukeboxes.'

ONLY=" $* "
variant() { # name, then the keys
  local name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"   # the actions, for the core's replay tests
  m type "$TEXT"; m key Return; m type 'Golf hotel india.'; sleep 0.5
  keys "$@"
  m type '#'; sleep 0.3
  unset M_LOG
  "$H/savedoc" "K2 $name" "$OUT/$name.txt" textlb > /dev/null
  m discard   # saved only as Text, so the document itself is unsaved
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close   # the untitled document WriteNow opens with: every variant starts from no window

variant up Up
variant up2 Up Up
variant up4 Up Up Up Up
variant optup super+Up
variant optup2 super+Up super+Up
variant optup3 super+Up super+Up super+Up
variant optdown super+Up super+Up super+Down
variant top alt+Up
variant topoptdown alt+Up super+Down
variant topoptdown2 alt+Up super+Down super+Down
variant topleftoptdown alt+Up alt+Left super+Down
variant optdel alt+Up alt+Left super+Right super+BackSpace
variant optdelmid alt+Up alt+Left super+Right super+Right Left Left super+BackSpace
variant ctrlup ctrl+Up
variant pageup Prior
"$H/wn" stop > /dev/null

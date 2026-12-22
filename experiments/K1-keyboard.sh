#!/bin/bash
# K1: where the arrow keys, with and without modifiers, put the insertion point, and what they
# select with Shift.
#
# Each variant is a new document with three paragraphs,
#     "Alpha bravo charlie." / "Delta echo foxtrot." / "Golf hotel india."
# typed so that the insertion point ends after "india.". Then the variant's keys are pressed and
# "#" is typed: it lands where the insertion point was, or replaces what was selected. The text
# is saved as Text to $WRITETHEN_LAB/docs/K1/<variant>.txt. Give variant names as arguments to
# run only those.
#
# Keys: alt = Command, super = Option.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/K1
m() { "$H/m" "$@"; }
keys() { local k; for k in "$@"; do m key "$k"; sleep 0.25; done; }

ONLY=" $* "
variant() { # name, then the keys
  local name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"   # the actions, for the core's replay tests
  m type 'Alpha bravo charlie.'; m key Return; m type 'Delta echo foxtrot.'; m key Return
  m type 'Golf hotel india.'; sleep 0.3
  keys "$@"
  m type '#'; sleep 0.3
  unset M_LOG
  "$H/savedoc" "K1 $name" "$OUT/$name.txt" text > /dev/null
  m discard   # saved only as Text, so the document itself is unsaved
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close   # the untitled document WriteNow opens with: every variant starts from no window

variant none
variant left3 Left Left Left
variant up Up
variant up2 Up Up
variant up3 Up Up Up
variant upright Up Right
variant updown Up Up Down
variant optleft super+Left
variant optleft2 super+Left super+Left
variant optleft4 super+Left super+Left super+Left super+Left
variant optright super+Left super+Left super+Right
variant cmdleft alt+Left
variant cmdright alt+Left alt+Right
variant cmdup alt+Up
variant cmddown alt+Up alt+Down
variant optup super+Up
variant optdown alt+Up super+Down
variant home Home
variant end alt+Up End
variant shleft3 shift+Left shift+Left shift+Left
variant shup shift+Up
variant shoptleft shift+super+Left
variant shoptleft2 shift+super+Left shift+super+Left
variant shcmdleft shift+alt+Left
variant shcmdup shift+alt+Up
variant shleftright shift+Left shift+Left shift+Right
variant leftaftersel shift+super+Left Left
variant rightaftersel shift+super+Left Right
variant backspace BackSpace BackSpace
variant optbackspace super+BackSpace
variant fwddelete alt+Up Delete Delete
"$H/wn" stop > /dev/null

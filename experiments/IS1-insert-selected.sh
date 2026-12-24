#!/bin/bash
# IS1: Format ▸ Insert New Header, Footer and Footnote with text selected (spec/editing.md, "Headers,
# footers and notes"). Each variant starts from a fresh WriteNow, types "one two three", selects "two",
# is photographed after each step (IS1-<v>-1, -2, …), logged and saved as docs/IS1/<v>.wn. After the
# command comes "Own", then "x" in the text again (⌘D).
#   note, head, foot   the three commands
#   noteback           the same selected from its end to its start
#   notetwo            the end of a paragraph and the start of the next
#   notemark           a word with a note in it
#   notecell           in a table's cell
#   noteundo           ⌘Z at once, then "x"; headundo the same with a header
#   page, date         Insert Page #, and a date, with the word selected
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/IS1
m() { "$H/m" "$@"; }
ONLY=" $* "
step() { n=$((n + 1)); (unset M_LOG; m move 790 590; sleep 0.4; m shot "IS1-$name-$n" > /dev/null); }
variant() {
  local step; name=$1 n=0; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for step in "$@"; do eval "$step"; sleep 0.5; done
  unset M_LOG
  "$H/savedoc" "IS1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
RIGHT='shift+Right shift+Right shift+Right'
WORD="m type 'one two three'; m key alt+Up; m key Right Right Right Right; m key $RIGHT; step"
OWN='step; m type Own; m key alt+d; sleep 1; step; m type x; step'
variant note "$WORD" "m key alt+shift+n; sleep 1; $OWN"
variant head "$WORD" "m key alt+shift+h; sleep 1; $OWN"
variant foot "$WORD" "m key alt+shift+f; sleep 1; $OWN"
variant noteback "m type 'one two three'; m key alt+Up; m key Right Right Right Right Right Right Right; m key shift+Left shift+Left shift+Left; step" "m key alt+shift+n; sleep 1; $OWN"
variant notetwo "m type 'one two'; m key Return; m type 'three four'; m key alt+Up; m key alt+Left; m key Right Right Right Right; m key $RIGHT $RIGHT $RIGHT; step" "m key alt+shift+n; sleep 1; $OWN"
variant notemark 'm type "one two"; m key alt+shift+n; sleep 1; m type First; m key alt+d; sleep 1' "m type ' three'; m key alt+Up; m key Right Right Right Right; m key $RIGHT shift+Right; step" "m key alt+shift+n; sleep 1; $OWN"
variant notecell 'm type zero; m key Return; m key alt+shift+t; sleep 1; m key Return; sleep 1.5' "m type 'one two three'; m key Left Left Left Left Left Left; m key shift+Left shift+Left shift+Left; step" "m key alt+shift+n; sleep 1; $OWN"
variant noteundo "$WORD" 'm key alt+shift+n; sleep 1; m key alt+z; sleep 1; step; m type x; step'
variant headundo "$WORD" 'm key alt+shift+h; sleep 1; m key alt+z; sleep 1; step; m type x; step'
variant page "$WORD" 'm menu 139 9 160 139; sleep 0.5; m type x; step'
variant date "$WORD" 'm menu 139 9 160 155; sleep 1.5; m key Return; sleep 1; m type x; step'
"$H/wn" stop > /dev/null

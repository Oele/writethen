#!/bin/bash
# SP1: Edit ▸ Check Spelling… Each variant in a new document of one boot: a text typed, ⌘↑ to
# its start, ⌘E, then clicks in the Check Spelling window, photographed after each
# (SP1-<v>-1, -2, …). Logged (docs/SP1/<v>.log).
#   check      "The quikc brown fox jmps over the lazzy dog. Teh end.", Check six times
#   ignore     the same text with "quikc" twice, Check, Ignore, Check …
#   learn      "Smorf and smorf like SMORF.", Check, Learn, Check, Check
#   forget     "Smorf again", Check (known now?), then "smorf" selected, Forget, Check
#   middle     check's text with the insertion point after "over": where does it begin, and
#              does it go round?
#   selected   check's text with "over the lazzy" selected
#   twice      "It is is the the end.": are doubled words shown?
#   kinds      "HTML ABCD McFoo 3rd x2 don't isn't dont co-op re-do e.g. A.B."
#   parts      "well-knwon and/orr one,twoo", and "mis" soft hyphen "take"
#   return     check's text, Return instead of Check: is Check the default button?
#   clean      "The quick brown fox.": what does it say at the end?
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/SP1
m() { "$H/m" "$@"; }
ONLY=" $* "
n=0
step() { n=$((n + 1)); m move 790 590; sleep 0.4; m shot "SP1-$name-$n" > /dev/null; }
variant() {
  local c; name=$1; n=0; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.3; done
  unset M_LOG
  # The Check Spelling window closes with ⌘W, then the document.
  m key alt+w; sleep 1; m closeany || true
  echo "$name done"
}
mkdir -p "$OUT"
TEXT='m type "The quikc brown fox jmps over the lazzy dog. Teh end."'
OPEN='m key alt+Up; m key alt+e; sleep 2; step'
CHECK='m click 201 56; sleep 1.5; step'
IGNORE='m click 260 56; sleep 1.5; step'
LEARN='m click 319 56; sleep 1.5; step'
FORGET='m click 378 56; sleep 1.5; step'
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
variant check "$TEXT" "$OPEN" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK"
variant ignore 'm type "A quikc fox and a quikc dog jmps."' "$OPEN" "$CHECK" "$IGNORE" "$CHECK" "$IGNORE" "$CHECK"
variant learn 'm type "Smorf and smorf like SMORF."' "$OPEN" "$CHECK" "$LEARN" "$CHECK" "$CHECK"
variant forget 'm type "Smorf again"' "$OPEN" "$CHECK" "$FORGET" "$CHECK" "$CHECK"
variant middle "$TEXT" 'm key alt+Up' 'for i in 1 2 3 4 5; do m key super+Right; done' 'm key alt+e; sleep 2; step' "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK"
variant selected "$TEXT" 'm key alt+Up' 'for i in 1 2 3 4; do m key super+Right; done' 'for i in 1 2 3; do m key super+shift+Right; done' 'm key alt+e; sleep 2; step' "$CHECK" "$CHECK" "$CHECK"
variant twice 'm type "It is is the the end."' "$OPEN" "$CHECK" "$CHECK" "$CHECK"
variant kinds "m type \"HTML ABCD McFoo 3rd x2 don't isn't dont co-op re-do e.g. A.B.\"" "$OPEN" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK"
variant parts 'm type "well-knwon and/orr one,twoo mis"' 'm key alt+minus' 'm type take' "$OPEN" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK"
variant return "$TEXT" "$OPEN" 'm key Return; sleep 1.5; step' 'm key Return; sleep 1.5; step'
variant clean 'm type "The quick brown fox."' "$OPEN" "$CHECK" "$CHECK"
"$H/wn" stop > /dev/null

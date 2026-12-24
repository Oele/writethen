#!/bin/bash
# K9: which way a typed quotation mark curls, and the keys at a wrapped line's end (spec/keyboard.md). Each
# variant once after a fresh boot, logged (docs/K9/<v>.log), photographed (K9-<v>) and saved (<v>.wn).
#   nested    marks within marks: "'a' 'b'" '"c" "d"'
#   signs     "x" and 'x' after each of ( [ { < / - = + * : . , _ & @ # $ % ^ ~ |
#   digits    5'6", '90s, rock 'n' roll, 3" 4'
#   tab       after a tab, an em dash, an en dash and a non-breaking space
#   edited    a mark typed before a word, behind one and in one that are there already
#   end       a wrapped paragraph, ⌘→ on its first line, "#"; endtwice: ⌘→ twice; endstart: ⌘→, ⌘←
#   last      two lines, ↓ on the last one, "#"; first: ↑ on the first
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/K9
m() { "$H/m" "$@"; }
ONLY=" $* "
mkdir -p "$OUT"
variant() {
  local step; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for step in "$@"; do eval "$step"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "K9-$name" > /dev/null
  "$H/savedoc" "K9 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
variant nested "m type \"\\\"'a' 'b'\\\" '\\\"c\\\" \\\"d\\\"' \\\"\\\"e\\\"\\\" ''f''\""
variant signs 'for c in "(" "[" "{" "<" "/" "-" "=" "+" "*" ":" "." "," "_" "&" "@" "#" "$" "%" "^" "~" "|"; do m type "$c\"x\" $c'"'"'x'"'"'"; m key Return; done'
variant digits "m type \"5'6\\\", '90s, rock 'n' roll, 3\\\" 4'\""
variant tab "m key Tab; m type \"\\\"a\\\"\"; m key super+shift+minus; m type \"\\\"b\\\"\"; m key super+minus; m type \"\\\"c\\\"\"; m key super+space; m type \"\\\"d\\\"\""
variant edited 'm type "one two three"; m key super+Left; m type "\""; m key Left Left; m type "\""; m key Left Left Left; m type "\""'
LONG='m type "Alpha bravo charlie delta echo foxtrot golf hotel india juliet kilo lima mike november oscar papa quebec romeo sierra tango."; m key alt+Up; sleep 0.5'
variant end "$LONG" 'm key alt+Right; m type "#"'
variant endtwice "$LONG" 'm key alt+Right; m key alt+Right; m type "#"'
variant endstart "$LONG" 'm key alt+Right; m key alt+Left; m type "#"'
variant last 'm type "alpha bravo"; m key Return; m type "charlie delta"; m key alt+Left; m key Down; m type "#"'
variant first 'm type "alpha bravo"; m key Return; m type "charlie delta"; m key alt+Left; m key Up; m key Right Right Up; m type "#"'
"$H/wn" stop > /dev/null

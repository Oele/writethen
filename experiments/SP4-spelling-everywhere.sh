#!/bin/bash
# SP4: what SP1 to SP3 left open about Edit ▸ Check Spelling… (spec/spelling.md). Each variant starts
# from a fresh WriteNow, types its text and works in the window (photographed after each step,
# SP4-<v>-1, -2, …); logged and saved as docs/SP4/<v>.wn.
#   heads      a misspelled word in the text, two headers, a footer and two notes: Check seven times
#   cells      one in a header, in a cell of a table in it, in a note and in a cell there: six times
#   closed     Ignore, the window closed and opened again, Check
#   notesall   two notes, all selected (⌘A), then ⌘E, and Check twice
#   chosen     a table with a misspelled word in a cell, all cells chosen, ⌘E, Check
#   beyond     the first of two misspelled words selected with the word after it, ⌘E, Check twice
#   forgetword a word the dictionary has: Forget, then Check, twice
#   forgetnew  the same, once, then the word in a new document; Learn, Check
#   forgetguess  a word forgotten that is a guess for the wrong word before it: Check
#   guessundo  a guess for a word in a note, from the text; the window closed, ⌘Z
#   rightfirst "quikc" selected with the right word before it, ⌘E, Check
#   rightone   a right word selected, ⌘E, a click on the second of the words it offers, ⌘Z
#   rightpart  a part of a right word selected, ⌘E; rightend: a right word and a full stop
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/SP4
m() { "$H/m" "$@"; }
ONLY=" $* "
step() { n=$((n + 1)); (unset M_LOG; m move 790 590; sleep 0.4; m shot "SP4-$name-$n" > /dev/null); }
variant() {
  local step; name=$1 n=0; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for step in "$@"; do eval "$step"; sleep 0.5; done
  m key alt+w; sleep 1
  unset M_LOG
  "$H/savedoc" "SP4 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
OPEN='m key alt+e; sleep 2; step'
CHECK='m click 201 56; sleep 1.5; step'
IGNORE='m click 260 56; sleep 1.5; step'
FORGET='m click 378 56; sleep 1.5; step'
GUESS='m click 192 85; sleep 1.5; step'
D='m key alt+d; sleep 1'
TABLE='m key Return; m key alt+shift+t; sleep 1; m key Return; sleep 1.5'
mkdir -p "$OUT"
variant heads 'm type Onne; m key alt+shift+h; sleep 1; m type Twwo' "$D" 'm key alt+shift+f; sleep 1; m type Threee' "$D" 'm key alt+shift+n; sleep 1; m type Fourr' "$D" \
  'm click 300 560; m type " and"; m key alt+shift+h; sleep 1; m type Fivve' "$D" 'm click 300 560; m key alt+shift+n; sleep 1; m type Sixx' "$D" 'step; m key alt+Up' "$OPEN" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK"
variant cells 'm type and; m key alt+shift+h; sleep 1; m type Twwo' "$TABLE" 'm type Threee' "$D" 'm key alt+shift+n; sleep 1; m type Fourr' "$TABLE" 'm type Fivve' "$D" 'step; m key alt+Up' "$OPEN" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK"
variant closed 'm type "A quikc fox and a quikc dog."; m key alt+Up' "$OPEN" "$CHECK" "$IGNORE" 'm key alt+w; sleep 1' "$OPEN" "$CHECK"
variant notesall 'm type and; m key alt+shift+n; sleep 1; m type "One quikc"' "$D" 'm type " end"; m key alt+shift+n; sleep 1; m type "Two jmps"; m key alt+a' "$OPEN" "$CHECK" "$CHECK"
variant chosen 'm type "quikc and"' "$TABLE" 'm type "in"; m key Tab; m type jmps; sleep 0.5; m drag 120 91 400 112; sleep 1; step' "$OPEN" "$CHECK"
variant beyond 'm type "quikc brown jmps"; m key alt+Up; m key super+shift+Right super+shift+Right; step' "$OPEN" "$CHECK" "$CHECK"
variant forgetword 'm type "house and house and mouse"; m key alt+Up' "$OPEN" "$FORGET" "$CHECK" "$CHECK"
LEARN='m click 320 56; sleep 1.5; step'
variant forgetnew 'm type "house and mouse"; m key alt+Up' "$OPEN" "$FORGET" 'm key alt+w; sleep 1; m key alt+n; sleep 1.5; m type "A house."; m key alt+Up' "$OPEN" "$CHECK" "$LEARN" "$CHECK"
variant forgetguess 'm type "A hous, a house"; m key super+Left' "$OPEN" "$FORGET" 'm key alt+w; sleep 1; m key alt+Up' "$OPEN" "$CHECK"
variant guessundo 'm type and; m key alt+shift+n; sleep 1; m type "One quikc"' "$D" 'm key alt+Up' "$OPEN" "$CHECK" "$GUESS" 'm key alt+w; sleep 1; m key alt+z; sleep 1; step'
variant rightfirst 'm type "The brown quikc fox jmps."; m key alt+Up; m key super+shift+Right super+shift+Right super+shift+Right; step' "$OPEN" "$CHECK"
variant rightone 'm type "The brown quikc fox"; m key alt+Up; m key Right Right Right Right; m key shift+Right shift+Right shift+Right shift+Right shift+Right; step' "$OPEN" 'm click 240 85; sleep 1.5; step' 'm key alt+w; sleep 1; m key alt+z; sleep 1; step'
variant rightpart 'm type "The brown fox"; m key alt+Up; m key Right Right Right Right Right; m key shift+Right shift+Right; step' "$OPEN"
variant rightend 'm type "A brown. Fox"; m key alt+Up; m key Right Right; m key shift+Right shift+Right shift+Right shift+Right shift+Right shift+Right; step' "$OPEN" "$CHECK"
"$H/wn" stop > /dev/null

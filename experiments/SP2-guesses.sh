#!/bin/bash
# SP2: which guesses Check Spelling gives, and in which order. Per variant a new document of one
# boot with misspelled words, ⌘↑, ⌘E, then Check for each word, photographed (SP2-<v>-1 is
# before the first). Logged (docs/SP2/<v>.log).
#   replace  words with a wrong letter: which letters are tried, in which order
#   insert   words with a letter too few, too many, or two letters swapped
#   common   common misspellings, some with two mistakes
#   sound    words spelled as they sound, words run together, long ones
#   letters  short words, capitals, apostrophes
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/SP2
m() { "$H/m" "$@"; }
ONLY=" $* "
n=0
step() { n=$((n + 1)); m move 790 590; sleep 0.4; m shot "SP2-$name-$n" > /dev/null; }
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
CHECK='m click 201 56; sleep 1.5; step'
# words WORD…: types them on a line, opens the window and checks each.
words() {
  local w
  m type "$*"; m key alt+Up; m key alt+e; sleep 2; step
  for w in "$@"; do eval "$CHECK"; done
}
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
variant replace 'words xat bxt baj xell thxn xoot stxck'
variant insert 'words ct bll hte cta caat bbat sttop tabel wrds'
variant common 'words recieve seperate definately accomodate occured wierd embarass neccessary tomorow seperatly beleive exsistance'
variant sound 'words fone enuf kwick fisical nite thequick alot internationl responsability'
variant letters "words zx qw Xat XAT doesnt cant dogz im teh Teh TEH"
"$H/wn" stop > /dev/null

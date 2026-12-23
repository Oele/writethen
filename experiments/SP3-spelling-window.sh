#!/bin/bash
# SP3: the rest of the Check Spelling window. Each variant in a new document of one boot,
# photographed after each step (SP3-<v>-1, -2, …), logged and saved (docs/SP3/<v>).
#   guess      "The quikc brown jmps here.", Check, a click on the guess "quick"
#   guessoff   the same with "Check after replace" off
#   guessundo  as guess, then the window closed, the Edit menu held open and ⌘Z
#   guesscap   "Quikc and QUIKC run.", Check, the guess, the guess
#   abbrev     "e.g. A.B. U.S.A. Mr. etc. i.e. p.m. Inc. vs."
#   quotes     apostrophes and quotes: "dog's dogs' it's o'clock 'quoted' "quoted" John's"
#   marks      "word/wrod (wrod) wrod; a_wrod wrod's $5 100% x@y.com 1990s"
#   stories    a misspelled word in the text, a header, a footnote and a table's cell
#   forget     a double click on "quick" in the text, which brings the document's window to the
#              front: the clicks on Forget and Check after it fall in the document
#   load       Load…
#   ignored    Ignore, then the word in a new document
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/SP3
m() { "$H/m" "$@"; }
ONLY=" $* "
n=0
step() { n=$((n + 1)); m move 790 590; sleep 0.4; m shot "SP3-$name-$n" > /dev/null; }
variant() {
  local c; name=$1; n=0; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.3; done
  unset M_LOG
  # The Check Spelling window closes with ⌘W, then the document.
  if [ "$name" != guessundo ]; then m key alt+w; sleep 1; fi
  "$H/savedoc" "SP3 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  m closeany || true
  echo "$name done"
}
OPEN='m key alt+Up; m key alt+e; sleep 2; step'
CHECK='m click 201 56; sleep 1.5; step'
IGNORE='m click 260 56; sleep 1.5; step'
FORGET='m click 378 56; sleep 1.5; step'
GUESS='m click 192 85; sleep 1.5; step'
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
RUN='m type "The quikc brown jmps here."'
variant guess "$RUN" "$OPEN" "$CHECK" "$GUESS" "$GUESS"
variant guessoff "$RUN" "$OPEN" 'm click 482 56; sleep 0.8' "$CHECK" "$GUESS" "$CHECK" 'm click 482 56; sleep 0.8; step'
variant guessundo "$RUN" "$OPEN" "$CHECK" "$GUESS" 'm key alt+w; sleep 1' \
  'm hold 90 9 SP3-guessundo-menu > /dev/null' 'm key alt+z; sleep 1; step'
variant guesscap 'm type "Quikc and QUIKC run."' "$OPEN" "$CHECK" "$GUESS" "$GUESS"
variant abbrev 'm type "e.g. A.B. U.S.A. Mr. etc. i.e. p.m. Inc. vs."' "$OPEN" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK"
variant quotes "m type \"dog's dogs' it's o'clock 'quoted' \\\"quoted\\\" John's\"" "$OPEN" "$CHECK" "$CHECK" "$CHECK"
variant marks "m type \"word/wrod (wrod) wrod; a_wrod wrod's \\\$5 100% x@y.com 1990s\"" "$OPEN" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK"
STORIES='m type "Onne "; m key shift+alt+h; sleep 1.5; m type Twwo; m key alt+d; sleep 1.5; m key shift+alt+n; sleep 1.5; m type Threee; m key alt+d; sleep 1.5; m key alt+Down; m key Return; m key alt+shift+t; sleep 1; m key Return; sleep 1.5; m type Fourr; sleep 0.5; step'
variant stories "$STORIES" "$OPEN" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK" "$CHECK"
variant forget 'm type "The quick brown fox."' "$OPEN" 'm dclick 110 72; sleep 0.8; step' "$FORGET" "$CHECK" "$CHECK"
variant load 'm type "The quick brown fox."' "$OPEN" 'm click 437 56; sleep 2; step' 'm key alt+period; sleep 1'
variant ignored 'm type "A quikc fox."' "$OPEN" "$CHECK" "$IGNORE" 'm key alt+w; sleep 1; m new; m type "Two quikc foxes."; m key alt+e; sleep 2; step' "$CHECK"
"$H/wn" stop > /dev/null

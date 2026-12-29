#!/bin/bash
# HB1: do the header's and footer's bands get lower again when text goes?
#
# In a new document, with "Body" in the text and then in its header (⇧⌘H) or footer (⇧⌘F), which start with
# four empty paragraphs:
#   headshort   the header's text all selected, "x" typed
#   headempty   the same with Backspace
#   footshort   the footer's, "x" typed
#   headmore    Return three times in the header
#   headback    the same, then Backspace four times
#   undone      headshort, then ⌘Z
#   allheads    two headers, all selected, "x" typed
#   headtwo     headmore, then a second header right after it, with "x" alone
#   headtwoback headtwo, then "y" alone in the first
#   headbig     "x" in Geneva 24 instead of the header's text
#   tallshort   headmore, a column break and "Next" in the text, and there a second header, "x"
#   shorttall   the same with headshort first and three Returns in the second
#   bothshort   tallshort, then "y" alone in the first header
#   markgone    headshort, then the marker deleted from the text (and the alert's OK)
#   setupsame   headshort, back to the text, and File ▸ Page Setup's OK with nothing changed
#   setupwide   the same with landscape paper
#   setupon     the same with Set Header/Footer Height on
#   setupoff    the same with that on, OK, and off again, OK
# Then back to the text (⌘D). Each once after a fresh boot, photographed (HB1-<v>) and saved
# (docs/HB1/<v>.wn), the actions logged (<v>.log).
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/HB1
m() { "$H/m" "$@"; }
ONLY=" $* "
mkdir -p "$OUT"
HEAD='m click 300 560; m key alt+shift+h; sleep 1.5'
FOOT='m click 300 560; m key alt+shift+f; sleep 1.5'
BACK='m key alt+d; sleep 1.5'
ALL='m key alt+a; sleep 0.5'
variant() {
  local name=$1 step; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type Body; sleep 0.3
  for step in "$@" "$BACK"; do eval "$step"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "HB1-$name" > /dev/null
  "$H/savedoc" "HB1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
variant headshort "$HEAD" "$ALL" 'm type x'
variant headempty "$HEAD" "$ALL" 'm key BackSpace'
variant footshort "$FOOT" "$ALL" 'm type x'
variant headmore "$HEAD" 'm key Return Return Return'
variant headback "$HEAD" 'm key Return Return Return' 'm key BackSpace BackSpace BackSpace BackSpace'
variant undone "$HEAD" "$ALL" 'm type x' 'm key alt+z'
# With two of them ⌘A selects both, and typing is refused: "You cannot delete or replace a selection that
# spans more than one header, footer, or footnote." (allheads, photographed). So Backspace here.
ONE='m key BackSpace BackSpace BackSpace; m type x'
UP='m key Up Up; sleep 0.5; m key BackSpace BackSpace BackSpace BackSpace BackSpace BackSpace; m type y'
AGAIN="$BACK; m click 300 560; m key Return; $HEAD"
NEXT="$BACK; m click 300 560; m key alt+shift+b; m type Next; $HEAD"
variant allheads "$HEAD" "$AGAIN" "$ALL" 'm type x; sleep 1; m shot HB1-allheads-1 > /dev/null; m key Return; sleep 0.5'
variant headtwo "$HEAD" 'm key Return Return Return' "$AGAIN" "$ONE"
variant headtwoback "$HEAD" 'm key Return Return Return' "$AGAIN" "$ONE" "$UP"
variant tallshort "$HEAD" 'm key Return Return Return' "$NEXT" "$ONE"
variant shorttall "$HEAD" "$ALL" 'm type x' "$NEXT" 'm key Return Return Return'
variant bothshort "$HEAD" 'm key Return Return Return' "$NEXT" "$ONE" "$UP"
variant markgone "$HEAD" "$ALL" 'm type x' "$BACK" 'm key BackSpace; sleep 1; m key Return; sleep 1'
variant headbig "$HEAD" "$ALL" 'm type x' "$ALL" 'm key alt+k alt+k alt+k'
# The LaserWriter 8 Page Setup dialog (P17); an alert after it, that the column is narrower, has OK as its default.
PAGE='m key alt+shift+u; sleep 3'
DONE='m move 790 590; sleep 0.3; m shot "HB1-$name-setup" > /dev/null; m click 603 44; sleep 3'
variant setupsame "$HEAD" "$ALL" 'm type x' "$BACK" "$PAGE" "$DONE"
variant setupwide "$HEAD" "$ALL" 'm type x' "$BACK" "$PAGE" 'm click 427 159' "$DONE"
variant setupon "$HEAD" "$ALL" 'm type x' "$BACK" "$PAGE" 'm click 165 264' "$DONE"
variant setupoff "$HEAD" "$ALL" 'm type x' "$BACK" "$PAGE" 'm click 165 264' "$DONE" "$PAGE" 'm click 165 264' "$DONE"
"$H/wn" stop > /dev/null

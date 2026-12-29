#!/bin/bash
# MG6: merging where parts of a document meet. Set up as MG1; kept in docs/MG6. Six people, a name each.
#   labels       a table whose first row has «Name»«NEXT» in four cells and «Name» in the fifth, and "End «Name»"
#                below it: the last sheet lacks four records
#   labelsfull   the same with five people, so that no NEXT lacks a record
#   headlate     the header "To «Name»" comes in on the letter's second page
#   footlate     the same with a footer
#   notedata     the data document has a footnote behind the first name, the letter two of its own
#   notename     the footnote is behind the field's name
#   headinclude  INCLUDE in the header, of a document that has a header of its own
#   headplain    of one that has none
#   noteinclude  INCLUDE in a footnote, of a document with a footnote
#   importold    no merge: Body Style at 18 point, "Alpha", and Import Styles… of a document saved as WriteNow 2.2 by
#                O1, photographed in the dialog (MG6-importold-list) and after it (-after)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
MG=MG6
. "$HERE/experiments/MG-common"
SIX='Name\nAnn\nBob\nCas\nDee\nEve\nFay'
LQ='m key super+backslash' RQ='m key super+shift+backslash'
NAME="$LQ; m type Name; $RQ" NEXT="$LQ; m type NEXT; $RQ"
late() { m key alt+Down; m key alt+shift+b; m type Second; m key "$1"; sleep 1.5; m key alt+a; m type 'To '; eval "$NAME"; m key alt+d; sleep 1.5; }
labels=("$NAME; $NEXT; m key Tab" "$NAME; $NEXT; m key Tab" "$NAME; $NEXT; m key Tab" "$NAME; $NEXT; m key Tab"
  "$NAME; sleep 1; m shot MG6-\$name-letter > /dev/null")
FIRST='m key alt+Up; m key Down; sleep 1; m key alt+shift+t; sleep 1; m key Return; sleep 2'
variant labels '«DATA data»\nEnd «Name»' "$SIX" "$FIRST" "${labels[@]}" merge 'sleep 60'
variant labelsfull '«DATA data»\nEnd «Name»' 'Name\nAnn\nBob\nCas\nDee\nEve' "$FIRST" "${labels[@]}" merge 'sleep 20'
variant headlate '«DATA data»Dear «Name»' "$SIX" 'late alt+shift+h; m shot MG6-headlate-letter > /dev/null' merge
variant footlate '«DATA data»Dear «Name»' "$SIX" 'late alt+shift+f' merge
variant notedata '«DATA data»Dear «Name»^own\nBye^Second' 'Name\nAnn^n1\nBob'
variant notename '«DATA data»Dear «Name»^own\nBye^Second' 'Name^n1\nAnn\nBob'
INCLUDE="$LQ; m type 'INCLUDE extra'; $RQ"
# "Text containing header, footer, or footnote definitions cannot be inserted…" (I1) has an OK; the merge goes on then.
OK='m shot MG6-$name-alert > /dev/null; m key Return; sleep 3'
HEAD="m key alt+Down; m key alt+shift+h; sleep 1.5; m key alt+a; $INCLUDE; m key alt+d; sleep 1.5"
EXTRA=Extra EXTRA_OPTIONS='--odd-header Own' variant headinclude 'Dear Ann' '' "$HEAD" merge "$OK"
EXTRA=Extra variant headplain 'Dear Ann' '' "$HEAD" merge
EXTRA='Extra^own' variant noteinclude 'Dear Ann^«INCLUDE extra»' '' merge "$OK"
EXTRA=lab:docs/O1/F1-size24.wn2 EXTRA_TYPE='nX^d' variant importold 'Alpha' '' \
  'm key shift+alt+e; sleep 2; m click 260 173; sleep 0.5; m click 396 352; sleep 2; m menu 293 9 320 91; m key Return; sleep 1.5' \
  'm menu 200 9 240 203; sleep 3; m shot MG6-importold-list > /dev/null; m type extra; sleep 1; m key Return; sleep 3; m shot MG6-importold-after > /dev/null'
"$H/wn" stop > /dev/null

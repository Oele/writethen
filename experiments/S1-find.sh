#!/bin/bash
# S1: Find/Replace. Each variant types TEXT in a new document, places the insertion point or
# selection, opens Edit > Find/Replace (Command-F), sets the fields and check boxes, clicks
# buttons, goes back to the document and types "@", which replaces what Find selected or
# shows where the insertion point is; the text is saved to $WRITETHEN_LAB/docs/S1/<variant>.txt
# and the screen before that to shots/S1-<variant>. The check boxes and fields keep
# their state between uses, so the script tracks them. Give variant names as arguments to run
# only those.
#
# TEXT is "catalog Cat cat CAT cat." (offsets: catalog 0, Cat 8, cat 12, CAT 16, cat 20).
#
#   start      from the start, find "cat"
#   twice      from the start, Find twice
#   word       Whole Word, from the start
#   case       Match Case, find "Cat" from the start
#   caseword   Match Case and Whole Word, find "cat" from the start
#   back       Find Backward, from the end
#   backcase   Find Backward and Match Case, find "CAT" from the end
#   end        from the end, without Wrap Around
#   wrap       from the end, with Wrap Around
#   atmatch    the insertion point just before "Cat" (offset 8)
#   sel        "catalog" selected
#   none       "xyz", which is not in the text, from the start
#   all        Replace All "cat" with "dog"
#   allword    Replace All with Whole Word
#   allcase    Replace All with Match Case
#   one        Find, then Replace
#   thenfind   Find, then Replace, then Find
#   nosel      Replace with nothing found or selected yet
#
# The window (at the bottom of the screen; from a screenshot): fields Find text and Replace
# with, buttons and check boxes below them.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
PY=${WRITETHEN_PYTHON:-python3}
OUT=${WRITETHEN_LAB:?}/docs/S1
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.25; done; }
look() { "$PY" "$H/look" "$@"; }
TEXT='catalog Cat cat CAT cat.'
FINDFIELD=518 REPLACEFIELD=542
FIND="209 570" REPLACE="293 570" THENFIND="425 570" ALL="568 570"
declare -A BOX=([back]="189 592" [wrap]="313 592" [word]="426 592" [case]="534 592")
declare -A STATE=([back]=0 [wrap]=0 [word]=0 [case]=0)
FRAME="174 490 175 595"   # the window's left edge

open_find() { k alt+f; look wait-dark $FRAME 90 10; sleep 0.5; }
field() { # field Y TEXT: replace a field's text
  m click 615 "$1"; sleep 0.2
  m key $(printf "BackSpace %.0s" $(seq 1 20)); sleep 0.2
  if [ -n "$2" ]; then m type "$2"; sleep 0.2; fi
}
opts() { # opts NAME...: exactly these check boxes on
  local b want
  for b in back wrap word case; do
    want=0; [[ " $* " == *" $b "* ]] && want=1
    if [ "${STATE[$b]}" != "$want" ]; then m click ${BOX[$b]}; sleep 0.3; STATE[$b]=$want; fi
  done
}
# When nothing is found WriteNow says "Text not found." in an alert (left edge at x 214),
# which is photographed (S1-<variant>-alert) and closed with its OK.
press() {
  m click $1; sleep 1
  if [ "$(look dark 214 185 215 295)" -ge 90 ]; then
    m move 790 590; sleep 0.3; m shot "S1-$name-alert" > /dev/null; m key Return; sleep 0.8
  fi
}
# Back to the document without moving its selection: a click on its title bar (the window
# stays open behind it). Command-W would close whichever window is in front.
finish() { m move 790 590; sleep 0.3; m shot "S1-$name" > /dev/null; m click 560 50; sleep 0.8; m type '@'; sleep 0.3; }
top() { k alt+Up; }
bottom() { k alt+Down; }

ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type "$TEXT"; sleep 0.3
  for c in "$@"; do eval "$c"; sleep 0.3; done
  finish
  unset M_LOG
  "$H/savedoc" "S1 $name" "$OUT/$name.txt" text > /dev/null
  m discard
  echo "$name done"
}
find_() { # find_ TEXT [OPTION...]: set the fields and boxes, click Find
  local text=$1; shift
  open_find; field $FINDFIELD "$text"; opts "$@"; press "$FIND"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close

variant start top 'find_ cat'
variant twice top 'find_ cat' 'press "$FIND"'
variant word top 'find_ cat word'
variant case top 'find_ Cat case'
variant caseword top 'find_ cat case word'
variant back bottom 'find_ cat back'
variant backcase bottom 'find_ CAT back case'
variant end bottom 'find_ cat'
variant wrap bottom 'find_ cat wrap'
variant atmatch top 'k Right Right Right Right Right Right Right Right' 'find_ cat'
variant sel top 'k shift+Right shift+Right shift+Right shift+Right shift+Right shift+Right shift+Right' 'find_ cat'
variant none top 'find_ xyz'
variant all top 'open_find' 'field $FINDFIELD cat' 'field $REPLACEFIELD dog' 'opts' 'press "$ALL"'
variant allword top 'open_find' 'field $FINDFIELD cat' 'field $REPLACEFIELD dog' 'opts word' 'press "$ALL"'
variant allcase top 'open_find' 'field $FINDFIELD cat' 'field $REPLACEFIELD dog' 'opts case' 'press "$ALL"'
variant one top 'open_find' 'field $FINDFIELD cat' 'field $REPLACEFIELD dog' 'opts' 'press "$FIND"' 'press "$REPLACE"'
variant thenfind top 'open_find' 'field $FINDFIELD cat' 'field $REPLACEFIELD dog' 'opts' 'press "$FIND"' 'press "$THENFIND"'
variant nosel top 'open_find' 'field $FINDFIELD cat' 'field $REPLACEFIELD dog' 'opts' 'press "$REPLACE"'
"$H/wn" stop > /dev/null

#!/bin/bash
# S2: what S1 left open about Find/Replace (spec/find.md). Each variant types a text of its own
# in a new document and works as in S1; the document is saved as text and as a WriteNow document
# to $WRITETHEN_LAB/docs/S2/<variant>.txt and .wn, with photos S2-<variant>[-…]. The first
# variant needs the window unused, so WriteNow is started for it. Give variant names to run only
# those.
#
#   unused     Find Again (Command-G) before anything was looked for: the Edit menu, then the key
#   again      Find "cat", the document to the front, Command-G twice
#   againback  the same with Find Backward from the end, Command-G once
#   againend   Command-G after the last match
#   againopen  Command-G while the Find/Replace window is in front
#   overlap    "aa" in "aaaaa b", Find twice: where the next search starts
#   mismatch   "log" selected with the mouse, Replace with "cat" to find
#   mismatchf  "log" selected, Replace, then Find
#   middle     Replace All with the insertion point in the middle
#   selected   Replace All with "Cat cat" selected
#   nothing    Replace All of a text that is not there
#   allback    Replace All with Find Backward on
#   empty      Replace All with nothing to replace with
#   emptyfind  Find with an empty Find text
#   words      Replace All with Whole Word among apostrophes, hyphens, digits and underscores
#   lines      three paragraphs: Find from the first one, then Replace All
#   bold       "cat" with its first, last or all letters bold, Replace All
#   undo       after Replace, and after Replace All: the Edit menu; then Undo
#   note       a match in a footnote: Find from the body, twice
#   notefront  Find with the insertion point in the footnote
#   cell       a match in a table's cell: the insertion point ends up in its third cell
#   cellbody   the same from the text above the table, three times, then Replace All
#   docnote    a match in a footnote, in Document View: Find from the body three times
#   docall     the same, Replace All
#   notes      two footnotes, in Footnote View: Find from the first one, twice, then Replace All
#   header     a header with a match, in Header/Footer View: Find, twice, then Replace All
#   accent     Replace All "e with acute" in "e-acute E-acute e E"
#   accente    Replace All "e" in the same
#   quotes     Replace All with Whole Word among single quotes
#   single     Replace All with one match: the alert's words
#   accentcase as accente, with Match Case
#   accento, accentc, accentn, accenta  Replace All "o", "c", "n", "a" with "x" among o with
#              diaeresis, o with stroke, c with cedilla, n with tilde, the ligature ae and a with
#              ring
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
PY=${WRITETHEN_PYTHON:-python3}
OUT=${WRITETHEN_LAB:?}/docs/S2
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.25; done; }
look() { "$PY" "$H/look" "$@"; }
TEXT='catalog Cat cat CAT cat.'
FINDFIELD=518 REPLACEFIELD=542
FIND="209 570" REPLACE="293 570" THENFIND="425 570" ALL="568 570"
declare -A BOX=([back]="189 592" [wrap]="313 592" [word]="426 592" [case]="534 592")
declare -A STATE=([back]=0 [wrap]=0 [word]=0 [case]=0)
FRAME="174 490 175 595"   # the window's left edge

shot() { m move 790 590; sleep 0.3; m shot "S2-$name${1:+-$1}" > /dev/null; }
open_find() { k alt+f; look wait-dark $FRAME 90 10; sleep 0.5; }
field() { # field Y TEXT: replace a field's text
  m click 615 "$1"; sleep 0.6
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
# An alert (left edge at x 214) is photographed and closed with its OK.
alert() {
  sleep 1
  if [ "$(look dark 214 185 215 295)" -ge 90 ]; then shot "alert$1"; m key Return; sleep 0.8; fi
}
press() { m click $1; alert "${2:-}"; }
again() { k alt+g; alert "${1:-}"; }
front() { m click 560 50; sleep 0.8; }     # the document's title bar
editmenu() { m hold 90 9 "S2-$name-$1" > /dev/null; sleep 0.3; }
top() { k alt+Up; }
bottom() { k alt+Down; }
words() { open_find; field $FINDFIELD "$1"; field $REPLACEFIELD "$2"; shift 2; opts "$@"; }

ONLY=" $* "
variant() { # variant NAME TEXT COMMAND...; END is typed at the end where the insertion point is
  local c text; name=$1 text=$2; shift 2
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  if [ -n "$text" ]; then m type "$text"; sleep 0.3; fi
  for c in "$@"; do eval "$c"; sleep 0.3; done
  shot; front; m type '@'; sleep 0.3
  unset M_LOG
  shot done
  "$H/savedoc" "S2 $name" "$OUT/$name.wn" > /dev/null
  "$H/savedoc" "S2 $name t" "$OUT/$name.txt" text > /dev/null || true
  m discard
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
SEL_LOG='k alt+Up Right Right Right Right shift+Right shift+Right shift+Right'
variant unused "$TEXT" top 'editmenu menu' 'again'
variant again "$TEXT" top 'words cat dog' 'press "$FIND"' front 'again 1' 'again 2'
variant againback "$TEXT" bottom 'words cat dog back' 'press "$FIND"' front again
variant againend "$TEXT" bottom 'words cat dog' 'press "$FIND" 1' front 'again 2'
variant againopen "$TEXT" top 'words cat dog' 'press "$FIND"' again
variant overlap 'aaaaa b' top 'words aa dog' 'press "$FIND"' 'press "$FIND"'
variant mismatch "$TEXT" "$SEL_LOG" 'words cat dog' 'press "$REPLACE"'
variant mismatchf "$TEXT" "$SEL_LOG" 'words cat dog' 'press "$THENFIND"'
variant middle "$TEXT" top 'k alt+Up Right Right Right Right Right Right Right Right Right Right' 'words cat dog' 'press "$ALL"'
variant selected "$TEXT" top 'k Right Right Right Right Right Right Right Right shift+Right shift+Right shift+Right shift+Right shift+Right shift+Right shift+Right' 'words cat dog' 'press "$ALL"'
variant nothing "$TEXT" top 'k Right Right' 'words xyz dog' 'press "$ALL"'
variant allback "$TEXT" top 'k Right Right Right Right Right Right Right Right Right Right' 'words cat dog back' 'press "$ALL"'
variant empty "$TEXT" top 'words cat ""' 'press "$ALL"'
variant emptyfind "$TEXT" top 'words "" dog' 'press "$FIND"'
variant words "cat's cat-tail cat_x cat9 9cat cat. (cat) cat,cat cat/cat" top 'words cat dog word' 'press "$ALL"'
variant lines 'one cat' 'm key Return; m type "two cat"; m key Return; m type "three cat"' top 'words cat dog' 'press "$FIND" 1' 'press "$FIND" 2' 'shot second' 'press "$ALL"'
variant bold 'cat ' 'k alt+b; m type cat; k alt+b; m type " "; k alt+b; m type c; k alt+b; m type "at ca"; k alt+b; m type t; k alt+b; m type " end"' top 'words cat dogs' 'press "$ALL"'
variant undo "$TEXT" top 'words cat dog' 'press "$FIND"' 'press "$REPLACE"' front 'editmenu replace' 'k alt+z; shot undone' 'words cat dog' 'press "$ALL"' front 'editmenu all' 'k alt+z' 'editmenu redo'
variant note 'cat body cat' 'k shift+alt+n; m type "cat note"; sleep 0.5' 'm click 300 200; sleep 0.5' top 'words cat dog' 'press "$FIND"' 'press "$FIND" 1' 'shot second' 'press "$FIND" 2' 'shot third'
variant notefront 'cat body cat' 'k shift+alt+n; m type "cat note cat"; sleep 0.5; k alt+Up' 'words cat dog' 'press "$FIND"' 'shot first' 'press "$FIND" 1' 'shot second' 'press "$ALL" 2'
variant cell 'cat above' 'm key Return; k shift+alt+t; sleep 1; m key Return; sleep 1.5; m type "cat in cell"' 'm click 300 92; sleep 0.5' top 'words cat dog' 'press "$FIND"' 'press "$FIND" 1' 'shot second' 'press "$ALL" 2'
THREE='press "$FIND"; shot 1; press "$FIND" 2; shot 2; press "$FIND" 3; shot 3'
variant cellbody 'cat above' 'm key Return; k shift+alt+t; sleep 1; m key Return; sleep 1.5; m type "cat in cell"' 'm click 100 72; sleep 0.5' top 'shot start' 'words cat dog' "$THREE" 'press "$ALL" 4'
variant docnote 'cat body cat' 'k shift+alt+n; m type "cat note"; sleep 0.5' 'k alt+d; sleep 1' top 'shot start' 'words cat dog' "$THREE"
variant docall 'cat body cat' 'k shift+alt+n; m type "cat note"; sleep 0.5' 'k alt+d; sleep 1' top 'words cat dog' 'press "$ALL"'
variant notes 'cat body' 'k shift+alt+n; m type "cat one"; sleep 0.5; k alt+d; sleep 1; m type " two"; k shift+alt+n; m type "cat two"; sleep 0.5' 'k alt+Up alt+Up alt+Up; shot start' 'words cat dog' "$THREE" 'press "$ALL" 4'
variant header 'cat body' 'k shift+alt+h; sleep 1; m type "cat head cat"' top 'shot start' 'words cat dog' "$THREE" 'press "$ALL" 4'
ACUTE='k super+e; m key e; m type " "; k super+e; m key shift+E; m type " e E"'
variant accent '' "$ACUTE" top 'open_find; field $REPLACEFIELD x; opts; field $FINDFIELD ""; k super+e; m key e; sleep 0.3' 'press "$ALL"'
variant accente '' "$ACUTE" top 'words e x' 'press "$ALL"'
variant quotes "'cat' x'cat cat' cat's don't" top 'words cat dog word' 'press "$ALL"'
variant single 'one cat here' top 'words cat dog' 'press "$ALL"'
variant accentcase '' "$ACUTE" top 'words e x case' 'press "$ALL"'
MORE='k super+u; m key o; m type " o "; k super+o; m type " "; k super+c; m type " c "; k super+n; m key n; m type " n "; k super+apostrophe; m type " ae a "; k super+a; m type " a"'
variant accento '' "$MORE" top 'words o x' 'press "$ALL"'
variant accentc '' "$MORE" top 'words c x' 'press "$ALL"'
variant accentn '' "$MORE" top 'words n x' 'press "$ALL"'
variant accenta '' "$MORE" top 'words a x' 'press "$ALL"'
"$H/wn" stop > /dev/null

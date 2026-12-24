#!/bin/bash
# S3: what S1 and S2 left open about Find/Replace (spec/find.md): several headers, footers and notes,
# tables in them, going round, signs that are not what is typed, and Undo. Each variant starts from a
# fresh WriteNow, types its text, works in the window (photographed after each step, S3-<v>-1, -2, …),
# clicks the document's title bar and types "@"; logged and saved as docs/S3/<v>.wn. "cat" is looked
# for and "dog" put in its place where nothing else is said.
#   heads      "cat" in the text, in two headers and a footer: Find five times with Wrap Around, from
#              the second header; Replace All
#   headsback  the same backward, three times
#   bodywrap   "cat" in the text, a header and a note: Find from the text with Wrap Around, three times
#   notewrap   "cat" in the text and two notes: from the second note, three times
#   notecell, headcell   "cat" in a note (header) and in a cell of a table in it: three times, Replace All
#   cellwrap   "cat" above a table and in its first cell: from the cell with Wrap Around, three times
#   cellback   the same from the text below, backward, three times
#   chosen     the same with all the cells of a new table chosen, twice
#   wrapself   one match, Wrap Around, Find twice
#   backwrap   from the text's start, backward with Wrap Around
#   boldone, boldlast   "cat" with only its first, or its last letter bold: Find, Replace
#   boldundo   as boldone, then ⌘Z
#   notesundo, cellundo   Replace All in two notes, above a table and in it, then ⌘Z
#   thenundo   Replace, then Find twice; ⌘Z twice
#   pieces, piecesrep    all of two notes selected (⌘A): Find; Replace
#   apos       "don't" typed in the field, in a text that has it with the curly apostrophe typing makes
#   aposcurly  the curly one in the field
#   aposin     "cat" replaced with "don't"
#   quotes     "cat" with its quotation marks in the field
#   aposcase, quotescase   apos and quotes with Match Case
#   guillemets, lowquotes  "«cat»" and "„cat‚" with the straight marks in the field
#   curlyfor   the curly closing one in the field, for a text with an opening one
#   findnext   ⌘F twice more while the window is in front, where the menu has Find Next
#   sharps, sharpfind    "ss" in "straße strasse"; "ß" in the same
#   liga, ligafi   "oe" in "cœur coeur"; "fi" in "ﬁn fin"
#   hard, soft, notein, pagein   "one two" with a hard space; "mistake" with a soft hyphen in it;
#              "cattail" with a note's reference in it; "1" for a page number
#   notefind   "house was" with a note's reference after "house": Find, Replace
#   notebehind, softbehind   "cat" before a reference, "mis" before a soft hyphen: Replace All
#   headin     "cattail" with a header's marker in it: Replace All
#   hardcase, softcase, notecase   hard, soft and notein with Match Case
#   tabfind, retfind   a tab, and a paragraph's end, copied from the text and pasted in the field
#   signs      a tab, a return, a soft hyphen, a page break, a page number, a note's reference and "^",
#              all copied and pasted in the field; signs2 a column break, a date and a hard space
#   caret      "^T" typed in the field, for a tab; caretlow "^t"; caretsign "^" for a "^"
#   caretput   "," replaced with "^T" typed; caretputr with "^R", caretputp with "^P"
#   caretr, caretp   "^R" and "^P" typed in the field, for a paragraph's end
#   caretx     "^x" typed in the field, for "^x" and "x"; caretput2 "," replaced with "^^" and "^x"
#   caretword, caretback   "one^R" with Whole Word; "^R" with Find Backward from the end: Replace
#   caretlast  "e^R" for the last paragraph, which has no return behind it
#   retcell    "^R" with a table between two paragraphs; retbreak with a page break
#   numberin, numberfind   "cattail" with a page number in it; "1" for the page number alone
#   far        K4's 80 lines: Find "Line 60", then "Line 10" with Wrap Around: where the window goes
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
PY=${WRITETHEN_PYTHON:-python3}
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/S3
SHARED=$LAB/shared/S3
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.25; done; }
look() { "$PY" "$H/look" "$@"; }
FINDFIELD=518 REPLACEFIELD=542
FIND="209 570" REPLACE="293 570" THENFIND="425 570" ALL="568 570"
declare -A BOX=([back]="189 592" [wrap]="313 592" [word]="426 592" [case]="534 592")
shot() { n=$((n + 1)); m move 790 590; sleep 0.4; (unset M_LOG; m shot "S3-$name-$n" > /dev/null); }
press() { # a button, its alert photographed and closed, the document photographed
  m click $1; sleep 1
  if [ "$(look dark 214 185 215 295)" -ge 90 ]; then shot; (unset M_LOG; m key Return); sleep 0.8; fi
  shot
}
field() { # field Y TEXT: a field's text
  m click 615 "$1"; sleep 0.6
  m key $(printf "BackSpace %.0s" $(seq 1 20)); sleep 0.2
  if [ -n "$2" ]; then m type "$2"; sleep 0.2; fi
}
window() { k alt+f; look wait-dark 174 490 175 595 90 10; sleep 0.5; }
words() { # words FIND REPLACE [BOX]...
  local b; window; field $FINDFIELD "$1"; field $REPLACEFIELD "$2"; shift 2
  for b in "$@"; do m click ${BOX[$b]}; sleep 0.3; done
}
front() { m click 560 50; sleep 0.8; }
ONLY=" $* "
variant() {
  local step; name=$1 n=0; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for step in "$@"; do eval "$step"; sleep 0.5; done
  front; m type '@'; sleep 0.3
  unset M_LOG; shot
  "$H/savedoc" "S3 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf"
THRICE='press "$FIND"; press "$FIND"; press "$FIND"'
TOP='k alt+Up'
D='k alt+d; sleep 1'
HEADS='m type "cat body"; k alt+shift+h; sleep 1; m type "cat one"; k alt+d; sleep 1; k alt+shift+f; sleep 1; m type "cat foot"; k alt+d; sleep 1; m click 300 560; m type " tail"; k alt+shift+h; sleep 1; m type "cat two"; shot'
NOTES='m type "cat body"; k alt+shift+n; sleep 1; m type "cat one"; k alt+d; sleep 1; m type " tail"; k alt+shift+n; sleep 1; m type "cat two"; shot'
TABLE='m key Return; k alt+shift+t; sleep 1; m key Return; sleep 1.5'
CELL='m type "cat in cell"; sleep 0.3; shot'
variant heads "$HEADS" 'words cat dog wrap' "$THRICE" "$THRICE" 'press "$ALL"'
variant headsback "$HEADS" 'words cat dog back wrap' "$THRICE"
variant bodywrap 'm type "cat body"; k alt+shift+h; sleep 1; m type "cat one"; k alt+d; sleep 1; k alt+shift+n; sleep 1; m type "cat note"; k alt+d; sleep 1' "$TOP" 'words cat dog wrap' "$THRICE"
variant notewrap "$NOTES" 'words cat dog wrap' "$THRICE"
variant notecell 'm type body; k alt+shift+n; sleep 1; m type "cat above"' "$TABLE" "$CELL" 'words cat dog wrap' "$THRICE" 'press "$ALL"'
variant headcell 'm type body; k alt+shift+h; sleep 1; m type "cat above"' "$TABLE" "$CELL" 'words cat dog wrap' "$THRICE" 'press "$ALL"'
variant cellwrap 'm type "cat above"' "$TABLE" "$CELL" 'words cat dog wrap' "$THRICE"
variant cellback 'm type "cat above"' "$TABLE" "$CELL" 'm click 300 480; m type below; shot' 'words cat dog back' "$THRICE"
variant chosen 'm type "cat above cat"' "$TABLE" 'shot; words cat dog wrap' 'press "$FIND"; press "$FIND"'
variant wrapself 'm type "one cat two"' 'words cat dog wrap' 'press "$FIND"; press "$FIND"'
variant backwrap 'm type "one cat two cat end"' "$TOP" 'words cat dog back wrap' 'press "$FIND"; press "$FIND"'
variant boldone 'm type "one "; k alt+b; m type c; k alt+b; m type "at end"' "$TOP" 'words cat dog' 'press "$FIND"; press "$REPLACE"'
variant boldlast 'm type "one ca"; k alt+b; m type t; k alt+b; m type " end"' "$TOP" 'words cat dog' 'press "$FIND"; press "$REPLACE"'
variant boldundo 'm type "one "; k alt+b; m type c; k alt+b; m type "at end"' "$TOP" 'words cat dog' 'press "$FIND"; press "$REPLACE"' 'front; k alt+z; shot'
variant notesundo "$NOTES" 'words cat dog' 'press "$ALL"' 'front; k alt+z; shot'
variant cellundo 'm type "cat above"' "$TABLE" "$CELL" 'words cat dog' 'press "$ALL"' 'front; k alt+z; shot'
variant thenundo 'm type "cat cat cat"' "$TOP" 'words cat dog' 'press "$FIND"; press "$THENFIND"; press "$THENFIND"' 'front; k alt+z; shot; k alt+z; shot'
variant pieces "$NOTES" 'k alt+a' 'words cat dog' 'press "$FIND"; press "$FIND"'
variant piecesrep "$NOTES" 'k alt+a' 'words cat dog' 'press "$REPLACE"'
variant apos 'm type "I don'"'t and can't"'"' "$TOP" 'words "don'"'t"'" dog' 'press "$ALL"'
variant aposcurly 'm type "I don'"'t and can't"'"' "$TOP" 'words don dog; m click 615 $FINDFIELD; sleep 0.5; k End; k super+shift+bracketright; m type t; shot' 'press "$ALL"'
variant aposin 'm type "one cat two"' "$TOP" 'words cat "don'"'t"'"' 'press "$ALL"'
variant quotes "m type 'a \"cat\" here'" "$TOP" "words '\"cat\"' dog" 'press "$ALL"'
variant aposcase 'm type "I don'"'t and can't"'"' "$TOP" 'words "don'"'t"'" dog case' 'press "$ALL"'
variant quotescase "m type 'a \"cat\" here'" "$TOP" "words '\"cat\"' dog case" 'press "$ALL"'
variant guillemets 'm type "a "; k super+backslash; m type cat; k super+shift+backslash; m type " here"' "$TOP" "words '\"cat\"' dog" 'press "$ALL"'
variant lowquotes 'm type "a "; k super+shift+w; m type cat; k super+shift+0; m type " here"' "$TOP" "words '\"cat' dog" 'press "$ALL"' "words \"cat'\" dog" 'press "$ALL"'
variant curlyfor "m type \"a 'cat' here\"" "$TOP" 'words don dog; m click 615 $FINDFIELD; sleep 0.5; k BackSpace BackSpace BackSpace; k super+shift+bracketright; m type cat; shot' 'press "$ALL"'
variant findnext 'm type "cat cat cat"' "$TOP" 'words cat dog' 'k alt+f; sleep 1; shot; k alt+f; sleep 1; shot'
SHARPS='m type stra; k super+s; m type "e strasse"'
variant sharps "$SHARPS" "$TOP" 'words ss x' 'press "$ALL"'
variant sharpfind "$SHARPS" "$TOP" 'words "" x; m click 615 $FINDFIELD; sleep 0.5; k super+s; shot' 'press "$ALL"'
variant liga 'm type c; k super+q; m type "ur coeur"' "$TOP" 'words oe x' 'press "$ALL"'
variant ligafi 'k super+shift+5; m type "n fin"' "$TOP" 'words fi x' 'press "$ALL"'
variant hard 'm type one; k super+space; m type "two one two"' "$TOP" 'words "one two" x' 'press "$ALL"'
variant soft 'm type mis; k alt+minus; m type "take mistake"' "$TOP" 'words mistake x' 'press "$ALL"'
variant notein 'm type cat; k alt+shift+n; sleep 1; m type Note; k alt+d; sleep 1; m type "tail cattail"' "$TOP" 'words cattail x' 'press "$ALL"'
NOTE='k alt+shift+n; sleep 1; m type Note; k alt+d; sleep 1'
variant notefind "m type 'the house'; $NOTE; m type ' was'" "$TOP" 'words "house was" x' 'press "$FIND"; press "$REPLACE"'
variant notebehind "m type cat; $NOTE; m type ' end'" "$TOP" 'words cat dog' 'press "$ALL"'
variant softbehind 'm type mis; k alt+minus; m type "take"' "$TOP" 'words mis x' 'press "$ALL"'
variant headin 'm type cat; k alt+shift+h; sleep 1; m type Head; k alt+d; sleep 1; m type "tail cattail"' "$TOP" 'words cattail x' 'press "$ALL"'
variant hardcase 'm type one; k super+space; m type "two one two"' "$TOP" 'words "one two" x case' 'press "$ALL"'
variant softcase 'm type mis; k alt+minus; m type "take mistake"' "$TOP" 'words mistake x case' 'press "$ALL"'
variant notecase "m type cat; $NOTE; m type 'tail cattail'" "$TOP" 'words cattail x case' 'press "$ALL"'
variant pagein 'm type "Page "; m menu 139 9 160 139; sleep 0.5; m type " of 1"' "$TOP" 'words 1 x' 'press "$ALL"'
PASTED='m click 615 $FINDFIELD; sleep 0.5; k alt+v; shot'
variant tabfind 'm type one; m key Tab; m type "two one"; m key Tab; m type two' "$TOP" 'k Right Right Right shift+Right alt+c' "$TOP" 'words "" x' "$PASTED" 'press "$ALL"'
START='k alt+Up; k alt+Left'
COPIED="$START; m key alt+a; k alt+c; $START"
variant retfind 'm type one; m key Return; m type two; m key Return; m type three' "$START" 'k Right Right Right shift+Right alt+c' "$START" 'words "" x' "$PASTED" 'press "$ALL"'
LINES='m type "one,two"; m key Return; m type "three,four"; m key Return; m type five'
variant signs "m type a; m key Tab; m type b; m key Return; m type c; k alt+minus; m type d; k alt+shift+b; sleep 0.5; m type e; m menu 139 9 160 139; sleep 0.5; m type f; $NOTE; m type 'g^h'" "$COPIED" 'words "" x' "$PASTED" 'press "$FIND"'
variant signs2 "m type a; m menu 139 9 160 251; sleep 1; m type b; k super+space; m type c; m menu 139 9 160 155; sleep 1.5; m key Return; sleep 1; m type d" "$COPIED" 'words "" x' "$PASTED" 'press "$FIND"'
variant caret 'm type one; m key Tab; m type "two^Tthree^t"' "$START" 'words ^T x' 'press "$ALL"'
variant caretlow 'm type one; m key Tab; m type "two^Tthree^t"' "$START" 'words ^t x' 'press "$ALL"'
variant caretsign 'm type "one^two^^three"' "$START" 'words ^ x' 'press "$ALL"'
variant caretput "$LINES" "$START" 'words , ^T' 'press "$ALL"'
variant caretputr "$LINES" "$START" 'words , ^R' 'press "$ALL"'
variant caretputp "$LINES" "$START" 'words , ^P' 'press "$ALL"'
variant caretr "$LINES" "$START" 'words ^R x' 'press "$ALL"'
variant caretp "$LINES" "$START" 'words ^P x' 'press "$ALL"'
variant caretx 'm type "one^xtwo^Xthree x"' "$START" 'words ^x -' 'press "$ALL"'
variant caretput2 'm type "one,two,three"' "$START" 'words , a^^b^xc' 'press "$ALL"'
variant caretword "$LINES" "$START" 'words two^R x word' 'press "$ALL"'
variant caretback "$LINES" 'words ^R x back' 'press "$FIND"; press "$REPLACE"'
variant caretlast "m type one; m key Return; m type the" "$START" 'words e^R x' 'press "$ALL"'
variant retcell "m type one; $TABLE; m type cell; m click 300 480; m type two" "$START" 'words ^R x' 'press "$FIND"; press "$FIND"; press "$ALL"'
variant retbreak "m type one; k alt+shift+b; sleep 1; m type two; m key Return; m type three" 'k alt+Up; k alt+Up; k alt+Left' 'words ^R x' 'press "$ALL"'
variant numberin 'm type "cat"; m menu 139 9 160 139; sleep 0.5; m type "tail cattail"' "$START" 'words cattail x' 'press "$ALL"'
variant numberfind 'm type "a "; m menu 139 9 160 139; sleep 0.5; m type " b"' "$START" 'words 1 x' 'press "$FIND"'
name=far n=0
if [ "$ONLY" = "  " ] || [[ "$ONLY" == *" far "* ]]; then
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$LAB/sources/K4/long" "$SHARED/far"; printf 'nX^2nX^n\001\000' > "$SHARED/.finf/far"
  head -c 22 /dev/zero >> "$SHARED/.finf/far"
  "$H/opendoc" "Unix:S3:far"; sleep 3
  export M_LOG=$OUT/far.log; : > "$M_LOG"
  words "Line 60" x wrap; press "$FIND"; press "$FIND"; field $FINDFIELD "Line 10"; press "$FIND"; front; shot
  unset M_LOG
  echo "far done"
fi
"$H/wn" stop > /dev/null

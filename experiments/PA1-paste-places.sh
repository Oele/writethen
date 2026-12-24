#!/bin/bash
# PA1: pasting into headers, footers, notes and cells what they may not hold: a table, a footnote, a
# header's marker, breaks; and what becomes of paragraphs' rulers and styles there. Each variant once
# after a fresh boot: the source typed (or one of E10's opened), copied, the insertion point put after it
# and a new header, footer or note made there (or a cell clicked), Paste, a picture (PA1-<v>-pasted), "#"
# typed, a picture (-typed), Document View and a last one (PA1-<v>); logged (docs/PA1/<v>.log) and saved
# (<v>.wn).
#   table-head table-foot table-note      "above", a table of 2 by 2 with "one" and "two", "below"
#   note-head note-foot note-note         "Alpha" with a footnote, "Note one", and " bravo"
#   head-head head-note head-cell         "Body" with a header, "Head"
#   break-head break-note break-cell      "Alpha", a page break, "Bravo"
#   column-head column-note column-cell   the same with a column break
#   mark-head mark-note   a page number, a date and a soft hyphen between words
#   rulers-head rulers-note rulers-cell   E10's rulers, all of it
#   part-head part-note part-cell         in that from "Al|pha" to "Char|lie"
#   usual-head usual-cell usual-note      E10's usual (a style of its own and Header Style)
#   notetwo-text notetwo-head             a note of two paragraphs, without its number, pasted at the end
#                                         of the text and in a header, after "Own"
#   head-text foot-text                   two paragraphs of a header (a footer), the second on the right,
#                                         pasted at the end of the text
#   notenum-text notenum-note             all of a note with its number, pasted in the text; in another note
#   table-new note-new head-new           the sources above, pasted in a new document
#   tablenote-head                        a table with a footnote in a cell, into a header
#   cell-head cell-note                   as table-head and table-note, then a click in the table's cell "two"
#   intable-head                          "Alpha" pasted over a table that was pasted into the header
#   break-where column-where   no Paste: where a click below "Bravo" after a break goes (-1, -2 before it)
#   break-left  the same with the click under "Alpha", at x 80
#   break-all   the same, with a picture after Select All (-1) and after Copy (-2), and no click
#   over-all over-tail over-end over-mid   in E10's rulers "x" typed over all the text; from the start of
#              "Bravo two" to the text's end; to the end of "Charlie three"; into it
#   over-enddrag over-endleft   over-end with a drag; the same with a Shift-click in left-aligned paragraphs
#   gone-all gone-tail gone-end gone-mid   the same with Delete
# Several cells chosen, as they are in a new table, and no "#":
#   tabs-22 tabs-33 tabs-24   "a", a tab, "b" and so on, three lines of two, in 2 by 2, 3 by 3, 2 columns by 4
#   tabs-row tabs-column      in 3 by 3 with the first two cells of a row chosen, or of a column
#   tabs-low                  in 3 by 3 with the last four cells chosen
#   tabs-one                  one cell chosen
#   lines-22 word-22          four lines without tabs; one word
#   marks-22                  three lines of two with a tab at each end, the second line empty, in 3 by 3
#   note-22                   "Alpha" with a footnote, a tab, "bravo"
#   tabs-joined               in 3 by 3 with the first two cells joined, all chosen
#   cells-1 cells-2 cells-3   in a table of 3 by 3, "A1" to "C3": A1 to B2 copied and pasted over B2 to C3; over
#                             all nine; all nine over A1 to B2
#   rich-22                   "Alpha", bold, centred; "Bravo", 18 points, right-aligned
#   usual-noteown rulers-noteown   in a note after "Own"
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/PA1
SHARED=$LAB/shared/PA1
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; (unset M_LOG; m shot "PA1-$name$1" > /dev/null); }
mkdir -p "$OUT" "$SHARED/.finf"
open() {
  local l
  rm -f "$SHARED"/* "$SHARED"/.finf/*
  for l in l m; do
    cp "$LAB/sources/E10/$1" "$SHARED/$l"
    printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$l"
    head -c 22 /dev/zero >> "$SHARED/.finf/$l"
  done
  m close
  (unset M_LOG; "$H/opendoc" "Unix:PA1:l" > /dev/null) || echo "$name: opendoc"
  printf 'opendoc\t%s\n' "$1" >> "$M_LOG"; sleep 2
}
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.6; done
  step -pasted; case $name in *-[0-9]*|tabs-*) ;; *) m type '#'; sleep 0.8; step -typed ;; esac
  m key alt+d; sleep 1.5
  unset M_LOG
  step ''
  "$H/savedoc" "PA1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
COPY='m key alt+a; sleep 0.5; m key alt+c; sleep 1'
PASTE='m key alt+v; sleep 1.5'
END='m click 300 560; sleep 0.8'
HEAD="$END; m key alt+shift+h; sleep 1.5"
FOOT="$END; m key alt+shift+f; sleep 1.5"
NOTE="$END; m key alt+shift+n; sleep 1.5"
BACK='m key alt+d; sleep 1.5'
CELL="$END; m key Return; m key alt+shift+t; sleep 1.5; m dclick 368 331; m type 2; m key Tab; m type 2; m key Return; sleep 1; m key Left; sleep 0.5"
FRESH='m new; printf "new\t\n" >> "$M_LOG"; sleep 1'
TABLE='m type above; m key Return; m key alt+shift+t; sleep 1.5; m dclick 368 331; m type 2; m key Tab; m type 2; m key Return; sleep 1; m type one; m key Tab; sleep 0.3; m type two; m click 300 500; m type below'
NOTED='m type Alpha; m key alt+shift+n; sleep 1.5; m type "Note one"; m key alt+d; sleep 1.5; m type " bravo"'
HEADED='m type Body; m key alt+shift+h; sleep 1.5; m type Head; m key alt+d; sleep 1.5'
BROKEN='m type Alpha; m key alt+shift+b; sleep 1; m type Bravo'
COLUMN='m type Alpha; m menu 135 9 180 251; sleep 1; m type Bravo'
MARKS='m type "Page "; m menu 135 9 180 139; sleep 1; m type ", "; m menu 135 9 180 155; sleep 1.5; m key Return; sleep 1; m type " co"; m key alt+minus; m type op'
PART='m drag 85 72 492 104; sleep 0.5; m key alt+c; sleep 1'
variant table-head "$TABLE" "$COPY" "$HEAD" "$PASTE"
variant table-foot "$TABLE" "$COPY" "$FOOT" "$PASTE"
variant table-note "$TABLE" "$COPY" "$NOTE" "$PASTE"
variant note-head "$NOTED" "$COPY" "$HEAD" "$PASTE"
variant note-foot "$NOTED" "$COPY" "$FOOT" "$PASTE"
variant note-note "$NOTED" "$COPY" "$NOTE" "$PASTE"
variant head-head "$HEADED" "$COPY" "$HEAD" "$PASTE"
variant head-note "$HEADED" "$COPY" "$NOTE" "$PASTE"
variant head-cell "$HEADED" "$COPY" "$CELL" "$PASTE"
variant break-head "$BROKEN" "$COPY" "$HEAD" "$PASTE"
variant break-note "$BROKEN" "$COPY" "$NOTE" "$PASTE"
variant break-cell "$BROKEN" "$COPY" 'm key Right' 'm key Return' 'm key alt+shift+t; sleep 1.5; m dclick 368 331; m type 2; m key Tab; m type 2; m key Return; sleep 1; m key Left; sleep 0.5' "$PASTE"
variant column-head "$COLUMN" "$COPY" "$HEAD" "$PASTE"
variant column-note "$COLUMN" "$COPY" "$NOTE" "$PASTE"
variant column-cell "$COLUMN" "$COPY" "$CELL" "$PASTE"
variant mark-head "$MARKS" "$COPY" "$HEAD" "$PASTE"
variant mark-note "$MARKS" "$COPY" "$NOTE" "$PASTE"
variant rulers-head 'open rulers' "$COPY" "$HEAD" "$PASTE"
variant rulers-note 'open rulers' "$COPY" "$NOTE" "$PASTE"
variant rulers-cell 'open rulers' "$COPY" "$CELL" "$PASTE"
variant part-head 'open rulers' "$PART" "$HEAD" "$PASTE"
variant part-note 'open rulers' "$PART" "$NOTE" "$PASTE"
variant part-cell 'open rulers' "$PART" "$CELL" "$PASTE"
variant usual-head 'open usual' "$COPY" "$HEAD" "$PASTE"
variant usual-cell 'open usual' "$COPY" "$CELL" "$PASTE"
variant break-where "$BROKEN; step -1" "$COPY; step -2" "$END"
ABOVE='m type Alpha; m key Return; m type Bravo; m key Return; m type Charlie; m key Return; m type Delta'
variant over-all 'open rulers' 'm key alt+a' 'm type x'
variant over-tail 'open rulers' 'm click 270 88' 'm sclick 600 136' 'm type x'
variant over-end 'open rulers' 'm click 270 88' 'm sclick 600 104' 'm type x'
variant over-enddrag 'open rulers' 'm drag 270 88 600 104' 'm type x'
variant over-endleft "$ABOVE" 'm click 40 88' 'm sclick 400 104' 'm type x'
variant over-mid 'open rulers' 'm click 270 88' 'm sclick 490 104' 'm type x'
variant gone-all 'open rulers' 'm key alt+a' 'm key BackSpace'
variant gone-tail 'open rulers' 'm click 270 88' 'm sclick 600 136' 'm key BackSpace'
variant gone-end 'open rulers' 'm click 270 88' 'm sclick 600 104' 'm key BackSpace'
variant gone-mid 'open rulers' 'm click 270 88' 'm sclick 490 104' 'm key BackSpace'
variant break-left "$BROKEN" 'm key alt+a; sleep 1' 'm click 80 560'
variant break-all "$BROKEN" 'm key alt+a; sleep 1; step -1; m key alt+c; sleep 1; step -2'
variant column-where "$COLUMN; step -1" "$COPY; step -2" "$END"
TABS='for r in "a b" "c d" "e f"; do m type "${r% *}"; m key Tab; m type "${r#* }"; m key Return; done; m key BackSpace; sleep 0.5'
# A table of $1 columns by $2 rows after the text, all its cells chosen.
cells() { eval "$END"; m key Return; m key alt+shift+t; sleep 1.5; m dclick 368 331; m type "$1"; m key Tab; m type "$2"; m key Return; sleep 1.5; step -table; }
variant tabs-22 "$TABS" "$COPY" 'cells 2 2' "$PASTE"
variant tabs-33 "$TABS" "$COPY" 'cells 3 3' "$PASTE"
variant tabs-24 "$TABS" "$COPY" 'cells 2 4' "$PASTE"
variant tabs-row "$TABS" "$COPY" 'cells 3 3' 'm drag 120 139 250 139; sleep 0.8' "$PASTE"
variant tabs-column "$TABS" "$COPY" 'cells 3 3' 'm drag 120 139 120 160; sleep 0.8' "$PASTE"
variant tabs-low "$TABS" "$COPY" 'cells 3 3' 'm drag 250 160 400 181; sleep 0.8' "$PASTE"
variant tabs-one "$TABS" "$COPY" 'cells 3 3' 'm click 120 139; sleep 0.8' "$PASTE"
variant lines-22 'm type one; m key Return; m type two; m key Return; m type three; m key Return; m type four' "$COPY" 'cells 2 2' "$PASTE"
variant word-22 'm type "Alpha bravo"' "$COPY" 'cells 2 2' "$PASTE"
variant marks-22 'm key Tab; m type a; m key Tab; m type b; m key Tab; m key Return; m key Return; m key Tab; m type c; m key Tab; m type d; m key Tab' "$COPY" 'cells 3 3' "$PASTE"
variant note-22 'm type Alpha; m key alt+shift+n; sleep 1.5; m type "Note one"; m key alt+d; sleep 1.5; m key Tab; m type bravo' "$COPY" 'cells 2 2' "$PASTE"
variant rich-22 'm key alt+b; m type Alpha; m key alt+shift+c; m key Return; m key alt+b; m menu 293 9 320 91; m type Bravo; m key alt+shift+r; sleep 0.8' "$COPY" 'cells 2 2' "$PASTE"
variant usual-note 'open usual' "$COPY" "$NOTE" "$PASTE"
variant usual-noteown 'open usual' "$COPY" "$NOTE" 'm type Own' "$PASTE"
variant rulers-noteown 'open rulers' "$COPY" "$NOTE" 'm type Own' "$PASTE"
TWONOTES='m type Alpha; m key alt+shift+n; sleep 1.5; m type "Note one"; m key Return; m type two; m key Up; m key alt+Left; m key Right; sleep 0.5; m key alt+shift+Down; m key shift+alt+Right; sleep 0.5; step -chosen; m key alt+c; sleep 1; m key alt+d; sleep 1.5'
variant notetwo-text "$TWONOTES" "$END" "$PASTE"
variant notetwo-head "$TWONOTES" "$HEAD" 'm type Own' "$PASTE"
variant tabs-joined "$TABS" "$COPY" 'cells 3 3' 'm drag 120 139 250 139; sleep 0.8; m click 471 248; sleep 1; step -taped; m drag 120 139 440 181; sleep 0.8; step -chosen' "$PASTE"
NINE='m key alt+shift+t; sleep 1; m dclick 368 331; m type 3; m key Tab; m type 3; m key Return; sleep 1; for c in A1 B1 C1 A2 B2 C2 A3 B3; do m type "$c"; m key Tab; done; m type C3; sleep 0.5'
variant cells-1 "$NINE" 'm drag 120 91 300 112; sleep 0.5; m key alt+c; sleep 1' 'm drag 300 112 420 133; sleep 0.5; step -chosen' "$PASTE"
variant cells-2 "$NINE" 'm drag 120 91 300 112; sleep 0.5; m key alt+c; sleep 1' 'm drag 120 91 420 133; sleep 0.5; step -chosen' "$PASTE"
variant cells-3 "$NINE" 'm drag 120 91 420 133; sleep 0.5; m key alt+c; sleep 1' 'm drag 120 91 300 112; sleep 0.5; step -chosen' "$PASTE"
TWO='m type "Head one"; m key Return; m type two; m key alt+shift+r; sleep 1; m key Up; m key alt+Left; sleep 0.5; m key alt+shift+Down; m key shift+alt+Right; sleep 0.5; step -chosen; m key alt+c; sleep 1'
variant head-text 'm type Body' "$HEAD" "$TWO" "$BACK" "$END" "$PASTE"
variant foot-text 'm type Body' "$FOOT" "$TWO" "$BACK" "$END" "$PASTE"
variant notenum-text 'm type Alpha' "$NOTE" 'm type "Note one"' "$COPY" "$BACK" "$END" "$PASTE"
variant notenum-note 'm type Alpha' "$NOTE" 'm type "Note one"' "$COPY" "$BACK" "$NOTE" "$PASTE"
variant table-new "$TABLE" "$COPY" "$FRESH" "$PASTE"
variant note-new "$NOTED" "$COPY" "$FRESH" "$PASTE"
variant head-new "$HEADED" "$COPY" "$FRESH" "$PASTE"
variant tablenote-head "$TABLE" 'm click 200 112; m key alt+shift+n; sleep 1.5; m type "Note one"; m key alt+d; sleep 1.5' 'm click 300 560' "$COPY" "$HEAD" "$PASTE"
variant cell-head "$TABLE" "$COPY" "$HEAD" "$PASTE" 'm click 350 140; sleep 0.5'
variant cell-note "$TABLE" "$COPY" "$NOTE" "$PASTE" 'm click 350 78; sleep 0.5'
variant intable-head "$TABLE" "$COPY" "$HEAD" "$PASTE" 'm key alt+a; sleep 0.5' 'm type x; sleep 1; step -asked; m key Return; sleep 1'
"$H/wn" stop > /dev/null

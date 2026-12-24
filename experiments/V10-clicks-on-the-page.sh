#!/bin/bash
# V10: headers, footers and notes in Document View, and what else the views' controls do. Each variant
# starts from a fresh WriteNow with a new document of the lines "Alpha" and "bravo" with a header
# ("Head"), a footer ("Foot") and a note ("Note one", behind "bravo"), in Document View with the insertion
# point behind the note's reference:
#   headone, headtwo, headdrag   scrolled to the top (Home), a click, a double click on the header's
#                    text, a drag from it to the main text
#   footone, foottwo   scrolled to the end (End), the same on the footer's text
#   noteone, notetwo   the same on the note's
#   footfrom, notefrom   as footone and noteone, with the insertion point before "Alpha" first
#   headleft, headblank, noteblank   a double click on the header's first letter, left of it, right of the note
#   footleft, footword, footlow, footfoot   double clicks left of the footer's text, on its first letter, on its
#                    third line, and as foottwo, with the insertion point before "Alpha" first
#   headother, noteother   "Alpha" with the header "First" or the note "One", a page break, or a line end, "bravo"
#                    with the header "More" or the note "Two": a double click on the first from behind the second
#   refdouble        a double click on the note's reference in the text
#   neither          in Header/Footer View both of the header's boxes unchecked, first Even, then Odd
#   neitherback      the same, then Even checked again
#   boxundo          Even unchecked, then ⌘Z
#   boxtype          in the footer's text, "x" typed after a click in the header's Even box
#   preview, previewnote   Print Preview from the Header/Footer and the Footnote view, and ⌘. back
#   goto2, goto6     100 lines with Starting Page Number 5 (P14 start5): Go to Page… 2, and 6
#   gotoshown        the same, Go to Page… on the second page: the number it proposes
# "#" is typed after a click. Logged and saved as docs/V10/<v>.wn, but for goto and preview. Photographed
# before the last step (V10-<v>-1), after it (V10-<v>-2). Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/V10
SHARED=$LAB/shared/V10
SOURCE=$LAB/sources/P14/start5
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf"
ONLY=" $* "
DOC='m type Alpha; m key Return; m type bravo; m key alt+shift+n; sleep 1; m type "Note one"; m key alt+d; sleep 1; m key alt+Up; m key alt+Left; m key alt+shift+h; sleep 1; m type Head; m key alt+d; sleep 1; m key alt+shift+f; sleep 1; m type Foot; m key alt+d; sleep 1; m click 200 90'
shot() { m move 790 590; sleep 0.4; (unset M_LOG; m shot "V10-$name$1" > /dev/null); }
wanted() { [ "$ONLY" = "  " ] || [[ "$ONLY" == *" $1 "* ]]; }
variant() {
  local step last save=1; name=$1; shift
  if [ "$1" = nosave ]; then save=; shift; fi
  wanted "$name" || return 0
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  last=${*: -1}
  for step in "${@:1:$#-1}"; do eval "$step"; sleep 0.8; done
  shot -1; eval "$last"; sleep 0.8; shot -2
  unset M_LOG
  [ -z "$save" ] || "$H/savedoc" "V10 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
pages() {
  name=$1; shift
  wanted "$name" || return 0
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCE" "$SHARED/$name"; printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$name"
  head -c 22 /dev/zero >> "$SHARED/.finf/$name"
  "$H/opendoc" "Unix:V10:$name"; sleep 3
  for step in "$@"; do eval "$step"; sleep 1; done
  shot -1
  echo "$name done"
}
TOP='m key Home; sleep 1' END='m key End; sleep 1' SHARP='m type "#"'
HEAD='320 116' FOOT='306 516' NOTE='100 494'
variant headone "$DOC" "$TOP" "m click $HEAD" "$SHARP"
variant headtwo "$DOC" "$TOP" "m dclick $HEAD" "$SHARP"
variant headdrag "$DOC" "$TOP" "m drag $HEAD 90 170" "$SHARP"
variant footone "$DOC" "$END" "m click $FOOT" "$SHARP"
variant foottwo "$DOC" "$END" "m dclick $FOOT" "$SHARP"
variant noteone "$DOC" "$END" "m click $NOTE" "$SHARP"
variant notetwo "$DOC" "$END" "m dclick $NOTE" "$SHARP"
START='m click 74 72; sleep 0.5'
variant footfrom "$DOC" "$START" "$END" "m click $FOOT" "$SHARP"
variant notefrom "$DOC" "$START" "$END" "m click $NOTE" "$SHARP"
variant headleft "$DOC" "$TOP" 'm dclick 295 116' "$SHARP"
variant headblank "$DOC" "$TOP" 'm dclick 120 116' "$SHARP"
variant noteblank "$DOC" "$END" 'm dclick 300 494' "$SHARP"
variant footleft "$DOC" "$END" 'm dclick 120 516' "$SHARP"
variant footword "$DOC" "$END" 'm dclick 296 516' "$SHARP"
variant footlow "$DOC" "$END" 'm dclick 306 548' "$SHARP"
variant footfoot "$DOC" "$START" "$END" "m dclick $FOOT" "$SHARP"
variant headother 'm type Alpha; m key alt+shift+h; sleep 1; m type First; m key alt+d; sleep 1; m key alt+shift+b; sleep 1; m type bravo; m key alt+shift+h; sleep 1; m type More; m key alt+d; sleep 1' "$TOP" "m dclick $HEAD" "$SHARP"
variant noteother 'm type Alpha; m key alt+shift+n; sleep 1; m type One; m key alt+d; sleep 1; m key Return; m type bravo; m key alt+shift+n; sleep 1; m type Two; m key alt+d; sleep 1' "$END" 'm dclick 90 476' "$SHARP"
variant refdouble "$DOC" 'm dclick 107 90' "$SHARP"
HF='m menu 382 9 382 43; sleep 1' EVEN='m click 120 134' ODD='m click 178 134'
variant neither "$DOC" "$HF" "$EVEN" "$ODD"
variant neitherback "$DOC" "$HF" "$EVEN; sleep 0.5; $ODD" "$EVEN"
variant boxundo "$DOC" "$HF" "$EVEN" 'm key alt+z'
variant boxtype "$DOC" "$HF" 'm click 306 175' "$EVEN" 'm type x'
variant preview nosave "$DOC" "$HF" 'm key alt+shift+p; sleep 2' 'm key alt+period; sleep 1'
variant previewnote nosave "$DOC" 'm menu 382 9 382 59; sleep 1' 'm key alt+shift+p; sleep 2' 'm key alt+period; sleep 1'
pages goto2 'm key alt+shift+g' 'm type 2' 'm key Return'
pages goto6 'm key alt+shift+g' 'm type 6' 'm key Return'
pages gotoshown 'm key Next' 'm key Next' 'm key alt+shift+g'
"$H/wn" stop > /dev/null

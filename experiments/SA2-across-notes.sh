#!/bin/bash
# SA2: keys and commands across headers or notes, after SA1.
#
# A new document "Alpha bravo" with two notes, "Note one" after "Alpha" and "Second" at the end, in Footnote
# View; or with two headers, "Head" and "More". Each once after a fresh boot, a picture before the last step
# in SA2-<v>-1 and one of the end in SA2-<v>:
#   right word       the end of the first note, → or ⌥→, "#"
#   left             before the second note's number, ←, "#"
#   top bottom       the end of the second and the first note, ⌘↑ or ⌘↓, "#"
#   end              the first note, ⌘→, "#"
#   shiftright       the end of the first note, Shift-→ four times, ⌘B
#   shiftdown        in "one", Shift-↓, ⌘B
#   shiftup          in "Second", Shift-↑, ⌘B
#   shiftbottom      in "one", Shift-⌘↓, ⌘B
#   backstart        before the second note's number, Backspace, "#"
#   delend           the end of the first note, ⌦, "#"
#   headback         before the first line of the second header, Backspace, "#"
#   headend          the end of the first header, ⌦, "#"
#   headright        the end of the first header, →, "#"
#   paste hyphen case table   Select All in the notes; "one" copied before and ⌘V, ⌘-, ⇧⌘W and Return, ⇧⌘T
#   style            the ruler of a right-aligned paragraph copied from the text (⌘1), Select All in the
#                    notes, ⌘2
#   undo             Select All, ⌘B, ⌘Z, ⌘I
#   undotext         Select All, ⌘B, ⌘D, ⌘Z
#   headfoot         a header "Head" and a footer "Foot", Select All, ⌘B
#   triple           a triple click in "one" and a Shift-click in "Second", ⌘B
#   word2            a double click on "Note" and a Shift-click in "Second", ⌘B
#   lastempty        to compare, in the main text: "one" and Return, Select All, ⌘B
#   lastright        the end of the last note, →, "#"; lastdel the same with ⌦
# Logged (docs/SA2/<v>.log) and saved (<v>.wn). Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/SA2
m() { "$H/m" "$@"; }
ONLY=" $* "
mkdir -p "$OUT"
NOTES='m type Alpha; m key alt+shift+n; sleep 1; m type "Note one"; m key alt+d; sleep 1; m click 300 560; m type " bravo"; m key alt+shift+n; sleep 1; m type Second'
HEADS='m type Alpha; m key alt+shift+h; sleep 1; m type Head; m key alt+d; sleep 1; m click 300 560; m type " bravo"; m key alt+shift+h; sleep 1; m type More'
ALL='m key alt+a'
shot() { m move 790 590; sleep 0.4; (unset M_LOG; m shot "SA2-$name$1" > /dev/null); }
variant() {
  local step last; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  last=${*: -1}
  for step in "${@:1:$#-1}"; do eval "$step"; sleep 0.8; done
  shot -1; eval "$last"; sleep 0.8; shot -2
  # An alert's button, not logged.
  if [ "${ALERT:-}" ]; then (unset M_LOG; m key Return); sleep 0.5; fi
  unset M_LOG
  shot ''
  "$H/savedoc" "SA2 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
FIRST='m click 300 72' SECOND='m click 300 94' ONE='m click 110 72'
SHARP='m type "#"' BOLD='m key alt+b'
variant right "$NOTES" "$FIRST" 'm key Right' "$SHARP"
variant word "$NOTES" "$FIRST" 'm key super+Right' "$SHARP"
variant left "$NOTES" "$SECOND; m key alt+Left; sleep 0.5" 'm key Left' "$SHARP"
variant top "$NOTES" "$SECOND" 'm key alt+Up' "$SHARP"
variant bottom "$NOTES" "$FIRST" 'm key alt+Down' "$SHARP"
variant end "$NOTES" "$ONE" 'm key alt+Right' "$SHARP"
variant shiftright "$NOTES" "$FIRST" 'for i in 1 2 3 4; do m key shift+Right; sleep 0.2; done' "$BOLD"
variant shiftdown "$NOTES" "$ONE" 'm key shift+Down' "$BOLD"
variant shiftup "$NOTES" 'm click 95 94' 'm key shift+Up' "$BOLD"
variant shiftbottom "$NOTES" "$ONE" 'm key shift+alt+Down' "$BOLD"
variant backstart "$NOTES" "$SECOND; m key alt+Left" 'm key BackSpace' "$SHARP"
variant delend "$NOTES" "$FIRST" 'm key Delete' "$SHARP"
variant headback "$HEADS" 'm click 300 160' 'm key BackSpace' "$SHARP"
variant headend "$HEADS" 'm click 500 118' 'm key Delete' "$SHARP"
variant headright "$HEADS" 'm click 500 118' 'm key Right' "$SHARP"
variant paste "$NOTES" 'm dclick 110 72' 'm key alt+c' "$ALL" 'm key alt+v'
variant hyphen "$NOTES" "$ALL" 'm key alt+minus'
variant case "$NOTES" "$ALL" 'm key shift+alt+w; sleep 1' 'm key Return'
variant table "$NOTES" "$ALL" 'm key alt+shift+t; sleep 1' 'm key Return'
variant style "$NOTES" 'm key alt+d; sleep 1' 'm key alt+shift+r' 'm key alt+1' 'm menu 382 9 382 59; sleep 1' "$ALL" 'm key alt+2'
variant undo "$NOTES" "$ALL" "$BOLD" 'm key alt+z' 'm key alt+i'
variant undotext "$NOTES" "$ALL" "$BOLD" 'm key alt+d; sleep 1' 'm key alt+z; sleep 1'
variant headfoot 'm type Alpha; m key alt+shift+h; sleep 1; m type Head; m key alt+d; sleep 1; m key alt+shift+f; sleep 1; m type Foot' "$ALL" "$BOLD"
variant triple "$NOTES" 'm tclick 110 72' 'm sclick 95 94' "$BOLD"
variant word2 "$NOTES" 'm dclick 85 72' 'm sclick 95 94' "$BOLD"
variant lastempty 'm type one; m key Return' "$ALL" "$BOLD"
variant lastright "$NOTES" "$SECOND" 'm key Right' "$SHARP"
variant lastdel "$NOTES" "$SECOND" 'm key Delete' "$SHARP"
"$H/wn" stop > /dev/null

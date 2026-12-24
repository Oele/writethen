#!/bin/bash
# TH2: where the insertion point is when View ▸ Header/Footer View or Footnote View comes back, by typing "x"
# there. Each variant once after a fresh boot in a new document "Alpha".
#
#   head-end     a header "one two", ⌘D, the view, "x"
#   head-mid     the same with ← four times before ⌘D
#   head-click   the header "one", Return, "two", a click after "one", ⌘D, the view, "x"
#   heads        two headers, "First" and "Second", ⌘D, the view, "x"
#   heads-first  the same with a click in "First" before ⌘D
#   headfoot     a header "Head" and a footer "Foot" with ← twice in it, ⌘D, the view, "x"
#   note-mid     a note "one two", ← four times, ⌘D, Footnote View, "x"
#   notes-first  two notes, "First" and "Second", a click in "First", ⌘D, the view, "x"
#   between      a header "one two" with ← four times and a note "Note" with ← twice; then Header/Footer View
#                from the notes, "x", Footnote View, "y"
#   typed        head-mid, but with "Bravo" typed in the text before the view comes back
# In these the insertion point in the text is behind every marker. Then with it elsewhere: "Alpha", a note "First",
# "Bravo", a note "Second" and "Charlie":
#   at-start at-between at-end   before "Alpha", in "Bravo", at the end; the view, "x"
#   at-all       ⌘A, the view, "x"
#   at-back      in "Bravo", the view and ⌘D, "y"
#   start-back   before "Alpha", the view and ⌘D, "y"
#   other-back   before "Alpha", the view, a click in the second note, ⌘D, "y"
#   far-back     note "First" in the first of 60 lines, "Second" behind the last; a click in "First", ⌘D,
#                photographed, "y"
# and the same with headers:
#   heads-back   at the end, the view, a click in "First", ⌘D, "y"
#   heads-start heads-between    a header "First" and a header "Second"
#   mixed-start mixed-between    a footer "Foot" and a header "Head"
#   many-new     30 notes in a row, "1" to "30", and one more, photographed as it opens
#   many-start many-mid many-end the 30 notes, the insertion point before, in the middle and at the end, the view, "x"
# Logged (docs/TH2/<v>.log), photographed (TH2-<v>-1 before, TH2-<v> after ⌘D) and saved (<v>.wn). Give variant
# names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/TH2
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; (unset M_LOG; m shot "TH2-$name$1" > /dev/null); }
mkdir -p "$OUT"
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.6; done
  step -1
  m key alt+d; sleep 1.5
  unset M_LOG
  step ''
  "$H/savedoc" "TH2 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
END='m click 300 560; sleep 0.8'
HEAD="$END; m key alt+shift+h; sleep 1.5"
FOOT="$END; m key alt+shift+f; sleep 1.5"
NOTE="$END; m key alt+shift+n; sleep 1.5"
BACK='m key alt+d; sleep 1.5'
HEADS='m menu 382 9 382 43; sleep 1.5'
NOTES='m menu 382 9 382 59; sleep 1.5'
left() { local i; for i in $(seq "$1"); do printf 'm key Left; sleep 0.2; '; done; }
A='m type Alpha'
variant head-end "$A" "$HEAD" 'm type "one two"' "$BACK" "$HEADS" 'm type x'
variant head-mid "$A" "$HEAD" 'm type "one two"' "$(left 4)" "$BACK" "$HEADS" 'm type x'
variant head-click "$A" "$HEAD" 'm type one; m key Return; m type two' 'm click 330 121' "$BACK" "$HEADS" 'm type x'
variant heads "$A" "$HEAD" 'm type First' "$BACK" "$HEAD" 'm type Second' "$BACK" "$HEADS" 'm type x'
variant heads-first "$A" "$HEAD" 'm type First' "$BACK" "$HEAD" 'm type Second' 'm click 300 115' "$BACK" "$HEADS" 'm type x'
variant headfoot "$A" "$HEAD" 'm type Head' "$BACK" "$FOOT" 'm type Foot' "$(left 2)" "$BACK" "$HEADS" 'm type x'
variant note-mid "$A" "$NOTE" 'm type "one two"' "$(left 4)" "$BACK" "$NOTES" 'm type x'
variant notes-first "$A" "$NOTE" 'm type First' "$BACK" "$NOTE" 'm type Second' 'm click 100 68' "$BACK" "$NOTES" 'm type x'
variant between "$A" "$HEAD" 'm type "one two"' "$(left 4)" "$BACK" "$NOTE" 'm type Note' "$(left 2)" "$HEADS" 'm type x' "$NOTES" 'm type y'
variant typed "$A" "$HEAD" 'm type "one two"' "$(left 4)" "$BACK" 'm type Bravo' "$HEADS" 'm type x'
note() { echo "m key alt+shift+n; sleep 1; m type $1; sleep 0.3; m key alt+d; sleep 1"; }
band() { echo "m key alt+shift+$1; sleep 1; m type $2; sleep 0.3; m key alt+d; sleep 1"; }
TWO="m type Alpha; $(note First); m type Bravo; $(note Second); m type Charlie"
start='m click 60 78; sleep 0.8' between='m click 128 78; sleep 0.8'
variant at-start "$TWO" "$start" "$NOTES" 'm type x'
variant at-between "$TWO" "$between" "$NOTES" 'm type x'
variant at-end "$TWO" "$NOTES" 'm type x'
variant at-all "$TWO" 'm key alt+a; sleep 0.5' "$NOTES" 'm type x'
variant at-back "$TWO" "$between" "$NOTES" "$BACK" 'm type y'
variant start-back "$TWO" "$start" "$NOTES" "$BACK" 'm type y'
variant other-back "$TWO" "$start" "$NOTES" 'm click 100 94' "$BACK" 'm type y'
variant far-back "m type Alpha; $(note First); for i in \$(seq 2 60); do m key Return; m type \"\$i\"; done; $(note Second)" "$NOTES" \
  'm click 100 68' "$BACK; step -2" 'm type y'
TWO="m type Alpha; $(band h First); m type Bravo; $(band h Second); m type Charlie"
variant heads-start "$TWO" "$start" "$HEADS" 'm type x'
variant heads-between "$TWO" "$between" "$HEADS" 'm type x'
variant heads-back "$TWO" "$HEADS" 'm click 300 115' "$BACK" 'm type y'
TWO="m type Alpha; $(band f Foot); m type Bravo; $(band h Head); m type Charlie"
variant mixed-start "$TWO" "$start" "$HEADS" 'm type x'
variant mixed-between "$TWO" "$between" "$HEADS" 'm type x'
MANY='m type a'; for i in $(seq 30); do MANY+="; $(note "$i")"; done
variant many-new "$MANY" 'm key alt+shift+n; sleep 1.5; step -2'
variant many-start "$MANY" 'm click 60 78; sleep 0.8' "$NOTES; step -2" 'm type x'
variant many-mid "$MANY" 'for i in $(seq 15); do m key Left; sleep 0.1; done' "$NOTES; step -2" 'm type x'
variant many-end "$MANY" "$NOTES; step -2" 'm type x'
"$H/wn" stop > /dev/null

#!/bin/bash
# G5: does a hidden marker get a line of its own where there is no room? The pictures are
# G1's: "box", 100 by 60 points, and "wide", 600 by 40. Each variant after a fresh boot, logged (docs/G5/<v>.log),
# photographed (G5-<v>) and saved (<v>.wn), whose index has the height of each line:
#   wide       the picture alone, Return, "below"
#   headwide   Insert New Header "Head", Document View; the same after its marker
#   footwide   the same with a footer
#   bothwide   the same with a header and a footer
#   headbox    the header and "box", which there is room for
#   spacewide  a space before "wide"
#   notewide   a footnote's reference before it, whose number shows
#   headend    headwide without the Return and what follows: the paragraph has no mark
#   wideend    wide without them
#   headshown  headwide, then View ▸ Show Markers
#   bothshown  bothwide, then the same
#   bigmark    the header put in with 24 points chosen, then 12 points and "text", Return, "below"
#   bigbox     the same with "box" before "text"
#   hanging    ten words of 5 letters, then 40 spaces, which hang over the right margin, and the header
#   hangboth   the same with a footer too, then "x"
#   fullshown  twelve words of 5 letters, 464 of the 468 points; a header's and a footer's marker behind the sixth; "below";
#              then View ▸ Show Markers, whose icons take 22
#   fullcut    the same, then the line's last letter deleted: there is room for the line without the icons
#   fullback   the same, then Hide Markers
#   fulljust, fullcentre, fullright  fullshown with "nnnnn nnnnn" before "below" in the same paragraph, justified, centred
#              and at the right
#   icontab    "aaa", a header's and a footer's marker, "bbb", Tab, "c", Tab, "d"; then Show Markers
#   iconnotes, iconpage, icondate, iconhyphen  a centred line with three notes, a page number, an updating date, a soft
#              hyphen; then Show Markers
#   fullnote   the line with six footnotes in it, shown: an icon is wider than a number of one digit
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/G5
SHARED=$LAB/shared/G5
m() { "$H/m" "$@"; }
view() { m key "$1"; sleep 1.5; }
ONLY=" $* "
mkdir -p "$OUT"
"$PY" "$H/testpict" "$SHARED"
insert() { # insert NAME: the picture from the shared volume, in the Insert dialog
  (unset M_LOG; OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Unix:G5:$1" > /dev/null)
  printf 'insert\t%s\n' "$1" >> "$M_LOG"; sleep 2
}
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "G5-$name" > /dev/null
  "$H/savedoc" "G5 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
size() { m menu 293 9 320 "$1"; sleep 0.3; }
HEAD=("view alt+shift+h" "m type Head" "view alt+d")
FOOT=("view alt+shift+f" "m type Foot" "view alt+d")
WIDE=("insert wide" "m key Return" "m type below")
variant wide "${WIDE[@]}"
variant headwide "${HEAD[@]}" "${WIDE[@]}"
variant footwide "${FOOT[@]}" "${WIDE[@]}"
variant bothwide "${HEAD[@]}" "${FOOT[@]}" "${WIDE[@]}"
variant headbox "${HEAD[@]}" "insert box" "m key Return" "m type below"
variant spacewide "m type ' '" "${WIDE[@]}"
variant notewide "view alt+shift+n" "m type Note" "view alt+d" "${WIDE[@]}"
variant headend "${HEAD[@]}" "insert wide"
variant wideend "insert wide"
variant headshown "${HEAD[@]}" "${WIDE[@]}" "view alt+y"
variant bothshown "${HEAD[@]}" "${FOOT[@]}" "${WIDE[@]}" "view alt+y"
variant bigmark "size 107" "${HEAD[@]}" "size 59" "m type text" "m key Return" "m type below"
variant bigbox "size 107" "${HEAD[@]}" "size 59" "insert box" "m type text" "m key Return" "m type below"
LINE=("for i in 1 2 3 4 5 6 7 8 9; do m type 'nnnnn '; done" "m type nnnnn" "m type '                                        '")
variant hanging "${LINE[@]}" "${HEAD[@]}"
variant hangboth "${LINE[@]}" "${HEAD[@]}" "${FOOT[@]}" "m type x"
FULL=("for i in 1 2 3 4 5 6 7 8 9 10 11; do m type 'nnnnn '; done" "m type nnnnn" "m key Return" "m type below" "m click 306 72")
variant fullshown "${FULL[@]}" "${HEAD[@]}" "${FOOT[@]}" "view alt+y"
variant fullcut "${FULL[@]}" "${HEAD[@]}" "${FOOT[@]}" "view alt+y" "m click 580 72" "m key BackSpace"
variant fullback "${FULL[@]}" "${HEAD[@]}" "${FOOT[@]}" "view alt+y" "m click 580 72" "m key BackSpace" "view alt+y"
TWO=("${FULL[@]:0:2}" "m type ' nnnnn nnnnn'" "m key Return" "m type below" "m click 306 72")
ALIGN='m click 300 24; sleep 1.5; m click'
variant fulljust "${TWO[@]}" "${HEAD[@]}" "${FOOT[@]}" "$ALIGN 110 53" "m shot G5-fulljust-hidden" "view alt+y"
variant fullcentre "${TWO[@]}" "${HEAD[@]}" "${FOOT[@]}" "$ALIGN 139 53" "m shot G5-fullcentre-hidden" "view alt+y"
variant fullright "${TWO[@]}" "${HEAD[@]}" "${FOOT[@]}" "$ALIGN 168 53" "m shot G5-fullright-hidden" "view alt+y"
variant fullnote "for i in 1 2 3 4 5 6; do m type 'nnnnn '; view alt+shift+n; m type N; view alt+d; done" "m type 'nnnnn nnnnn nnnnn nnnnn nnnnn'" "m key Return" "m type below" "m shot G5-fullnote-hidden" "view alt+y"
format() { m menu 135 9 180 "$1"; sleep 1; }
date() { format 155; m click 363 244; sleep 0.3; m key Return; sleep 1; }
hiddenshown() { m move 790 590; sleep 0.5; m shot "G5-$name-hidden" > /dev/null; view alt+y; }
variant icontab "m type 'aaa'" "${HEAD[@]}" "${FOOT[@]}" "m type 'bbb'" "m key Tab" "m type c" "m key Tab" "m type d" hiddenshown
variant iconnotes "for i in 1 2 3; do m type 'nnnnn '; view alt+shift+n; m type N; view alt+d; done" "m type ' nnnnn'" "$ALIGN 139 53" hiddenshown
variant iconpage "m type 'Page '" "format 139" "m type ' end'" "$ALIGN 139 53" hiddenshown
variant icondate "m type 'On '" date "m type ' end'" "$ALIGN 139 53" hiddenshown
variant iconhyphen "m type 'Alpha bra'" "m key alt+minus" "m type 'vo charlie'" "$ALIGN 139 53" hiddenshown
"$H/wn" stop > /dev/null

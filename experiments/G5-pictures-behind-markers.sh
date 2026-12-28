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
"$H/wn" stop > /dev/null

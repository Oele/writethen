#!/bin/bash
# P21: a picture that is higher than what is left of the page (spec/printing.md). Each variant opens P8's 100
# one-line paragraphs of 16 points (39 fill a page) in a fresh WriteNow and puts one of the harness's pictures
# before the text of a line with Insert Document/Graphic. It is photographed (P21-<v>-1; -2 a page further),
# printed ($WRITETHEN_LAB/docs/P21/<v>.ps) and saved (<v>.wn).
#   high25     "high", 200 by 300 points, in line 025: 247 points are left of the page
#   high35     the same in line 035: 87 are left
#   high10     the same in line 010, where it fits
#   box37      "box", 100 by 60, in line 037: 55 are left
#   two        "high" in line 025 and in line 026
#   three      "high" in lines 003, 004 and 005: together more than a page
#   threekept  as three, then lines 003 to 005 chosen and kept on the same page: one run
#   twokept    as threekept, with lines 003 and 004, which together have room on a page
#   loose      "high" in line 025, then Allow to Cross Page
#   looserun   "high" in lines 025, 026 and 027, all of them allowed to cross the page
#   loosebox   "box" in line 025, then Allow to Cross Page
#   loosethin  the same with "thin", 100 by 9
#   keptloose  as twokept, then Allow to Cross Page
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P21
SHARED=$LAB/shared/P21
m() { "$H/m" "$@"; }
ONLY=" $* "
mkdir -p "$OUT" "$SHARED/.finf"
"$PY" "$H/testpict" "$LAB/shared/G1"
step() { n=$((n + 1)); (unset M_LOG; m move 790 590; sleep 0.5; m shot "P21-$name-$n" > /dev/null); }
insert() { # insert NAME: the picture from the shared volume, in the Insert dialog
  (unset M_LOG; OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Unix:G1:$1" > /dev/null)
  printf 'insert\t%s\n' "$1" >> "$M_LOG"; sleep 2
}
to() { m key alt+Up; m key $(printf 'Down %.0s' $(seq 2 "$1")); sleep 0.5; m key alt+Left; sleep 0.3; } # to N: the start of line N
variant() {
  local step; name=$1 n=0; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$LAB/sources/P8/lines100" "$SHARED/$name"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$name"; head -c 22 /dev/zero >> "$SHARED/.finf/$name"
  "$H/opendoc" "Unix:P21:$name"; sleep 3
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for step in "$@"; do eval "$step"; sleep 0.5; done
  unset M_LOG; step; m key Next; sleep 1; step
  "$H/savedoc" "P21 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  if "$H/printps" "P21 $name.ps" "$OUT/$name.ps"; then echo "$name printed"; else echo "$name: no PostScript"; fi
}
variant high25 'to 25; insert high'
variant high35 'to 35; insert high'
variant high10 'to 10; insert high'
variant box37 'to 37; insert box'
variant two 'to 25; insert high' 'm key Down; m key alt+Left; insert high'
THREE='m key Down; m key alt+Left; insert high; m key Down; m key alt+Left; insert high'
# After the last insert the insertion point is behind the picture; ⇧↑ takes the lines above along.
variant threekept 'to 3; insert high' "$THREE" 'm key shift+Up shift+Up; sleep 0.5; step; m key alt+shift+k'
variant twokept 'to 3; insert high' 'm key Down; m key alt+Left; insert high' 'm key shift+Up; sleep 0.5; step; m key alt+shift+k'
variant keptloose 'to 3; insert high' 'm key Down; m key alt+Left; insert high' 'm key shift+Up; sleep 0.5; m key alt+shift+k; sleep 0.5; m key alt+shift+a'
variant loosebox 'to 25; insert box' 'm key alt+shift+a'
variant loosethin 'to 25; insert thin' 'm key alt+shift+a'
variant loose 'to 25; insert high' 'm key alt+shift+a'
variant looserun 'to 25; insert high' "$THREE" 'm key shift+Up shift+Up; sleep 0.5; m key alt+shift+a'
variant three 'to 3; insert high' 'm key Down; m key alt+Left; insert high' 'm key Down; m key alt+Left; insert high'
"$H/wn" stop > /dev/null

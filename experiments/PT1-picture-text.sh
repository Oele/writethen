#!/bin/bash
# PT1: text in a picture. Each variant is one of the pictures of experiments/pt-pictures.py: the fonts,
# faces, modes, sizes and spaces that a picture's text can have, and where it stands, and a photograph
# as QuickTime puts it in (WRITETHEN_PYTHON has to be a Python with PIL to make it). File ▸ Insert
# Document/Graphic… puts it in a freshly started WriteNow, in an empty document; it is photographed
# (PT1-<v>), saved (docs/PT1/<v>.wn, beside the picture itself as <v>.pict) and printed (<v>.ps).
# NAME+smaller and NAME+larger drag the picture's lower right corner before the last photograph, in
# by two fifths of it and out by a fifth. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/PT1
SHARED=$LAB/shared/PT1
m() { "$H/m" "$@"; }
mkdir -p "$OUT"
ALL=$("$PY" "$HERE/experiments/pt-pictures.py" "$SHARED")
# shellcheck disable=SC2086 # the names hold no spaces
[ $# -gt 0 ] || set -- $ALL fonts+smaller fonts+larger ratio+smaller extra+smaller
for v in "$@"; do
  name=${v%+*}
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Unix:PT1:$name" > /dev/null || echo "$v: not inserted"
  sleep 3; m move 790 590; sleep 0.5; m shot "PT1-$v" > /dev/null
  if [ "$v" != "$name" ]; then
    m shot "PT1-$v-before" > /dev/null
    read -r _ _ x y < <("$PY" "$HERE/experiments/pt-frame.py" "$LAB/shots/PT1-$v-before.png")
    ((x -= 4, y -= 4)); m dclick $((x - 200)) $((y - 100)); sleep 1
    if [ "${v#*+}" = smaller ]; then m drag "$x" "$y" $((x - 176)) $((y - 112)); else m drag "$x" "$y" $((x + 88)) $((y + 56)); fi
    sleep 2; m click 600 560; sleep 0.5; m move 790 590; sleep 0.5; m shot "PT1-$v" > /dev/null
  fi
  "$H/savedoc" "PT1 $v" "$OUT/$v.wn" > /dev/null || echo "$v: not saved"
  "$H/printps" "PT1 $v.ps" "$OUT/$v.ps" > /dev/null || echo "$v: not printed"
  cp "$SHARED/$name" "$OUT/$name.pict"
  echo "$v done"
done
"$H/wn" stop > /dev/null

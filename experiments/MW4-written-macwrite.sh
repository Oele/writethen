#!/bin/bash
# MW4: whether WriteNow opens what WriteThen writes as MacWrite. Each variant EXP/NAME is a document of an
# earlier experiment ($WRITETHEN_LAB/docs/EXP/NAME.wn, or NAME.mw for one of MW2's own files). WriteThen
# writes it as MacWrite (core/examples/wnrewrite, docs/MW4/EXP-NAME.mw): MW4_FILES=1 does that and runs
# nothing. That goes on a second disk (harness/mkdisk), is opened in a freshly started WriteNow,
# photographed (MW4-EXP-NAME) and saved as WriteNow (docs/MW4/EXP-NAME.wn). Give variants as arguments to
# run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
REWRITE=${WNREWRITE:-$HERE/target/release/examples/wnrewrite}
OUT=$LAB/docs/MW4
m() { "$H/m" "$@"; }
mkdir -p "$OUT"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk
ALL="F1/bolditalic F1/super F1/sub F1/twofonts F1/size24 F1/times F1/underdouble F2/align2 F2/align3 F2/align4
F2/first150 F2/left150 F2/right700 F2/tabcenter300 F2/tabright300 F2/tabdecimal300 F2/spacing2 F2/fixed
F3/twopara F3/pagebreak F3/columnbreak F3/keep F3/softhyphen F3/highchars F3/header F3/footer F3/footnote
F3/twonotes F3/pagenum F5/a4 F5/a4land F5/binding F5/columns2 F5/reduce75 F5/startpage5 F5/nofootnum F5/hfheight
F8/onepara F8/paras T1/midtext T1/cells X1/table X1/header X1/view X1/quotes LD1/three G1/resize G1/wide G2/two
G2/header H1/center MK1/headfoot MK1/datemarker V6/both V6/evenonly V6/pair ST1/papply CS1/capply P1/lines100
MW2/title MW2/icons MW2/bandpicture MW2/picturemargin MW2/spacingfonts MW2/breaks MW2/r01 MW2/r04 MW2/r07 MW2/r11"
for v in ${*:-$ALL}; do
  name=${v/\//-} from=$LAB/docs/$v.wn
  case $v in MW2/*) from=$LAB/docs/$v.mw;; esac
  if [ -n "${MW4_FILES:-}" ]; then "$REWRITE" --macwrite "$from" "$OUT/$name.mw"; continue; fi
  "$H/wn" stop > /dev/null
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$OUT/$name.mw=source:WORD:MACA"
  "$H/wn" start > /dev/null; m close
  if "$H/opendoc" Work:source; then
    sleep 4; m move 790 590; sleep 0.5; m shot "MW4-$name" > /dev/null
    "$H/savedoc" "MW4 $name" "$OUT/$name.wn" > /dev/null 2>&1 || { m shot "MW4-$name-unsaved" > /dev/null; echo "$name: not saved"; }
  else
    m shot "MW4-$name" > /dev/null; echo "$name: does not open"
  fi
  echo "$name done"
done
[ -n "${MW4_FILES:-}" ] || "$H/wn" stop > /dev/null

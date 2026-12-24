#!/bin/bash
# O3: whether WriteNow 4 opens what WriteThen writes as WriteNow 2.2, with the same content. Each
# variant EXP/NAME is a document of an earlier experiment ($WRITETHEN_LAB/docs/EXP/NAME.wn), and
# old/NAME a document of an older WriteNow (O2). WriteThen writes it as WriteNow 2.2
# (core/examples/wnrewrite, docs/O3/EXP-NAME.wn2); that goes onto a disk of its own, is opened
# with File > Open in a freshly started WriteNow, photographed (O3-EXP-NAME) and saved as WriteNow
# (docs/O3/EXP-NAME.back.wn). Give variants as arguments to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
REWRITE=${WNREWRITE:-$HERE/target/release/examples/wnrewrite}
OUT=$LAB/docs/O3
m() { "$H/m" "$@"; }
mkdir -p "$OUT"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk

ALL="F1/bolditalic F1/super F1/twofonts F2/right700 F2/tabdecimal300 F2/fixed F3/twopara F3/header
F3/footer F3/twonotes F3/pagebreak F3/columnbreak F3/keep F3/pagenum F3/softhyphen F3/highchars
F5/landscape F5/columns2 F5/binding F5/hfheight F5/startpage5 F5/footstart3 F5/a4 F5/reduce75
V6/evenonly V6/oddonly G2/two MK1/datemarker MK1/timemarker T1/midtext F8/onepara F8/paras
LD1/three LD1/bullet LD2/stops old/Example_2 old/Columnbo_info_WN old/Crossword_Puzzler_Manual old/BatchPrint_Manual"

"$H/wn" stop > /dev/null
for v in ${*:-$ALL}; do
  name=${v/\//-}
  case $v in old/*) from=$LAB/samples/$v;; *) from=$LAB/docs/$v.wn;; esac
  "$REWRITE" --older "$from" "$OUT/$name.wn2"
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$OUT/$name.wn2=source:nX^d"
  "$H/wn" start > /dev/null; m close
  if "$H/opendoc" Work:source; then
    sleep 3; m move 790 590; sleep 0.5; m shot "O3-$name" > /dev/null
    "$H/savedoc" "O3 doc" "$OUT/$name.back.wn" > /dev/null 2>&1 || echo "$name: not saved"
  else
    m shot "O3-$name" > /dev/null; echo "$name: does not open"
  fi
  "$H/wn" stop > /dev/null
  echo "$name done"
done

#!/bin/bash
# O1: what Save As… writes with the type WriteNow 2.2, and what WriteNow makes of such a file.
# Each variant EXP/NAME is a document an earlier experiment saved ($WRITETHEN_LAB/docs/EXP/NAME.wn).
# It goes onto a disk of its own (harness/mkdisk), is opened with File > Open in a freshly started
# WriteNow and saved onto Macintosh HD as WriteNow 2.2 (docs/O1/EXP-NAME.wn2). Then that file is
# opened, and what WriteNow shows of it is saved as WriteNow (docs/O1/EXP-NAME.back.wn).
# Pictures: O1-EXP-NAME-saved, the window after saving, with an alert if there was one, and
# O1-EXP-NAME-back, the 2.2 file opened. docs/O1/EXP-NAME.files lists the Mac's disk at that time.
# Give variants as arguments to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/O1
m() { "$H/m" "$@"; }
mkdir -p "$OUT"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk

ALL="F1/plain F1/bold F1/italic F1/underline F1/outline F1/shadow F1/condense F1/extend F1/strike
F1/bolditalic F1/super F1/sub F1/times F1/courier F1/twofonts F1/size24 F1/size9 F1/red F1/blue
F1/underdouble F1/underthick F1/undergray F1/undercharcoal F1/underdashed F1/underdotted
F2/align2 F2/align3 F2/align4 F2/first150 F2/left150 F2/right700 F2/fixed F2/spacing1 F2/spacing2
F2/tableft300 F2/tabcenter300 F2/tabright300 F2/tabdecimal300 F2/tabremove150
F3/twopara F3/secondruler F3/returnafter F3/inherit F3/tab F3/pagebreak F3/columnbreak F3/keep
F3/keepcross F3/header F3/footer F3/footnote F3/twonotes F3/headerstyle F3/highchars F3/pagenum
F3/softhyphen
F5/a4 F5/a4land F5/legal F5/b5 F5/landscape F5/reduce75 F5/columns2 F5/binding F5/alternate
F5/hfheight F5/footstart3 F5/nofootnum F5/startpage5 F5/fracwidths
MK1/datemarker MK1/timemarker MK1/headfoot MK2/keep3 MK2/keepall MK2/cbmarker V6/evenonly V6/oddonly
G1/resize G2/two G2/sup G2/header G2/pages H1/plain H2/mixed T1/cells T1/midtext T1/f7 X1/table X1/quotes
X1/breaks ST1/pnew ST1/pheader CS1/ctype ST8/based D3/reduced D3/ruler70 E6/leave E6/return L9/times F8/onepara
F8/paras K4/start"

"$H/wn" stop > /dev/null
for v in ${*:-$ALL}; do
  name=${v/\//-}
  [ -f "$LAB/docs/$v.wn" ] || { echo "$name: no such document"; continue; }
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$LAB/docs/$v.wn=source"
  "$H/wn" start > /dev/null; m close
  if "$H/opendoc" Work:source; then
    sleep 1
    if ! "$H/savedoc" "O1 doc" "$OUT/$name.wn2" wn22 > /dev/null 2>&1; then echo "$name: not saved as 2.2"; fi
    m move 790 590; sleep 0.5; m shot "O1-$name-saved" > /dev/null
    if "$H/opendoc" "Macintosh HD:O1 doc"; then
      sleep 2; m shot "O1-$name-back" > /dev/null
      "$PY" "$H/getfile" --list > "$OUT/$name.files"
      "$H/savedoc" "O1 back" "$OUT/$name.back.wn" > /dev/null 2>&1 || echo "$name: not opened again"
    else
      m shot "O1-$name-back" > /dev/null; echo "$name: the 2.2 file does not open"
    fi
  else
    m shot "O1-$name-saved" > /dev/null; echo "$name: the document does not open"
  fi
  "$H/wn" stop > /dev/null
  echo "$name done"
done

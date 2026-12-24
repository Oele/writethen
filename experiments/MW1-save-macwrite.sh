#!/bin/bash
# MW1: what File ▸ Save As… writes as MacWrite. Each variant is a document that WriteNow saved in an
# earlier experiment, EXPERIMENT/NAME: it is opened from a second disk (harness/mkdisk) in a freshly
# started WriteNow and saved with the type MacWrite. docs/MW1/<experiment>-<name>.mw is its data fork,
# .mw.rsrc its resource fork, and .txt its type and creator.
# docs/MWS has three documents that WriteThen wrote (core/examples/wnrewrite): title, which is title of
# MW2, whose header begins on the second page; many, a text of 4200 short lines; and long, one of 40 000
# characters without a line break.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/MW1
m() { "$H/m" "$@"; }
mkdir -p "$OUT"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk
all() { local d=$1 n; shift; for n in "$@"; do printf '%s ' "$d/$n"; done; }
ALL="$(all F1 plain bold italic underline outline shadow condense extend strike bolditalic super sub times courier \
  size24 size9 underdouble underthick undergray undercharcoal underdashed underdotted red blue twofonts)
$(all F2 plain align1 align2 align3 align4 left150 first150 right700 tableft300 tabcenter300 tabright300 \
  tabdecimal300 tabremove150 spacing1 spacing2 fixed)
$(all F3 twopara secondruler inherit returnafter tab pagebreak columnbreak keep keepcross softhyphen highchars \
  header footer footnote twonotes pagenum headerstyle)
$(all F5 a4 a4land binding columns2 control footstart3 fracwidths hfheight nofootnum reduce75 startpage5)
$(all X1 table date line page breaks hyphen quotes notes header view)
LD1/plain LD1/dot H1/inline H1/center G1/box G1/wide G1/resize G2/two G2/center G2/header V6/both V6/evenonly
V6/pair ST1/pnew ST1/papply CS1/capply T1/cells P1/lines100 P1/longpara MK1/headfoot
MW2/icons F8/onepara MWS/title MWS/many MWS/long"
# shellcheck disable=SC2086 # the names hold no spaces
[ $# -gt 0 ] || set -- $ALL
for v in "$@"; do
  name=${v/\//-} file=$LAB/docs/$v.wn
  [ -f "$file" ] || { echo "$v: no such file"; continue; }
  "$H/wn" stop > /dev/null
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$file=source"
  "$H/wn" start > /dev/null; m close
  if "$H/opendoc" Work:source; then
    sleep 4
    if ! "$H/savedoc" "MW1 $name" "$OUT/$name.mw" macwrite > "$OUT/$name.txt" 2>&1; then
      m move 790 590; sleep 0.5; m shot "MW1-$name-unsaved" > /dev/null; echo "$name: not saved"
    fi
    m move 790 590; sleep 0.5; m shot "MW1-$name" > /dev/null
  else
    m shot "MW1-$name" > /dev/null; echo "$name: does not open"
  fi
  echo "$name done"
done
"$H/wn" stop > /dev/null

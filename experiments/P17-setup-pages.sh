#!/bin/bash
# P17: what Page Setup's other settings do to the pages. Each variant opens a document that
# WriteThen wrote (40 paragraphs of 26 words, in Geneva 12 or Times 12) after a fresh boot,
# changes File ▸ Page Setup in the dialog (photographed before OK as P17-<v>, the window after
# it as P17-<v>-ok), prints to PostScript ($WRITETHEN_LAB/docs/P17/<v>.ps) and saves (<v>.wn):
#   bind       Binding Margins: left 0.5 in., right 0.25 in.
#   alternate  the same with Alternate on
#   bindcols   the same as bind with Number of Columns 2
#   landscape  Orientation: landscape
#   a4         Paper: A4
#   frac       Fractional Widths on
#   times      Times 12, nothing changed (a control)
#   fractimes  Times 12, Fractional Widths on
#   sethf      Set Header/Footer Height on, header 1.5 in., footer 0.5 in.
#   unsethf    the same, OK, then opened again and turned off
#   fixgrow    sethf's, then Insert New Header with eight lines
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P17
SHARED=$LAB/shared/P17
SOURCES=$LAB/sources/P17
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.2; done; }
fld() { m click "$1" "$2"; sleep 0.3; k BackSpace BackSpace BackSpace BackSpace BackSpace BackSpace; m type "$3"; sleep 0.3; }
# The LaserWriter 8 Page Setup dialog on the 800x600 screen (F5, P8).
HEADER="264 286"; FOOTER="264 310"; COLUMNS="545 196"; LEFT="463 240"; RIGHT="583 240"
SETHF="165 264"; ALTERNATE="502 222"; FRACTIONAL="386 264"; LANDSCAPE="427 159"; PAPER="385 65"
OK="603 44"
setup() { # setup NAME COMMAND...: the dialog, the changes, OK and the alert that may follow
  local shot=$1 c; shift
  k alt+shift+u; sleep 3
  for c in "$@"; do eval "$c"; sleep 0.4; done
  m move 790 590; sleep 0.3; m shot "P17-$shot" > /dev/null
  m click $OK; sleep 3
  # The alert that the column is narrower now (P8): its frame is a solid line at x 214.
  if [ "$("$PY" "$H/look" dark 214 150 215 330)" -ge 100 ]; then m key Return; sleep 1; fi
}
VARIANTS=${*:-bind alternate bindcols landscape a4 frac times fractimes sethf unsethf fixgrow}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" -c "
import sys
words = 'alpha bravo charlie delta echo foxtrot golf hotel india juliet kilo lima mike november oscar papa quebec romeo sierra tango uniform victor whiskey xray yankee zulu'.split()
lines = []
for i in range(40):
    k = i % 26
    lines.append(' '.join(['%02d' % (i + 1)] + words[k:] + words[:k]) + '.')
open(sys.argv[1], 'w').write('\n'.join(lines))" "$SOURCES/words.txt"
"$HERE/target/release/examples/wnrewrite" "$SOURCES/words.txt" "$SOURCES/geneva"
"$HERE/target/release/examples/wnrewrite" --font Times "$SOURCES/words.txt" "$SOURCES/times"

for v in $VARIANTS; do
  case $v in times|fractimes) source=times;; *) source=geneva;; esac
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$source" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P17:$v" > /dev/null; sleep 3
  case $v in
    bind) setup $v "fld $LEFT 0.5" "fld $RIGHT 0.25";;
    alternate) setup $v "fld $LEFT 0.5" "fld $RIGHT 0.25" "m click $ALTERNATE";;
    bindcols) setup $v "fld $COLUMNS 2" "fld $LEFT 0.5" "fld $RIGHT 0.25";;
    landscape) setup $v "m click $LANDSCAPE";;
    a4) setup $v "m drag $PAPER 385 99";;
    frac|fractimes) setup $v "m click $FRACTIONAL";;
    times) ;;
    sethf) setup $v "m click $SETHF" "fld $HEADER 1.5" "fld $FOOTER 0.5";;
    unsethf) setup $v-on "m click $SETHF" "fld $HEADER 1.5" "fld $FOOTER 0.5"
      setup $v "m click $SETHF";;
    fixgrow) setup $v "m click $SETHF" "fld $HEADER 1.5" "fld $FOOTER 0.5"
      m key shift+alt+h; sleep 1
      for i in 1 2 3 4 5 6 7; do m type "head $i"; m key Return; done
      m type 'head 8'; m key alt+d; sleep 1;;
  esac
  m move 790 590; sleep 0.3; m shot "P17-$v-ok" > /dev/null
  "$H/printps" "P17 $v.ps" "$OUT/$v.ps" > /dev/null || echo "$v: no PostScript"
  "$H/savedoc" "P17 $v" "$OUT/$v.wn" > /dev/null || echo "$v: not saved"
  echo "$v done"
done
"$H/wn" stop > /dev/null

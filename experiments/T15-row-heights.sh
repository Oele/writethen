#!/bin/bash
# T15: the heights of a table's rows when the text of a cell over one or several rows grows or
# shrinks, and when a cell is cut into rows. (T14 tall3cut, tallercut: what a cell needs more is
# shared by its rows after their heights.)
#
# Each variant starts from a fresh boot with a 3 by 3 table WriteThen made, opened: "above", A1 to
# C3, "below". Log, document and screenshots (T15-<variant>.png) as in the other experiments.
# Give variant names as arguments to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T15
SHARED=$LAB/shared/T15
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T15-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  if [ "$name" != fresh ]; then
    m close
    # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
    cp "$LAB/sources/T15/table3" "$SHARED/table3"
    printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
    "$H/opendoc" "Unix:T15:table3" > /dev/null; sleep 2
  fi
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T15-$name" > /dev/null
  "$H/savedoc" "T15 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$LAB/sources/T15"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
{
  printf 'type\tabove\nkey\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
  printf 'type\tC3\nclick\t300 560\ntype\tbelow\n'
} > "$LAB/sources/T15/table3.log"
"$HERE/target/release/examples/wnreplay" "$LAB/sources/T15/table3.log" "$LAB/sources/T15/table3"
TOOL='m click 471'
TAPE="$TOOL 245; sleep 1"
CUT="$TOOL 193; sleep 1"
RET="m key Return"
variant four 'm drag 120 91 300 112' "$TAPE" 'm type z'
variant fourback 'm drag 120 91 300 112' "$TAPE" 'm key Right' "$RET" 'm type y' 'step grown' 'm key BackSpace' 'm key BackSpace' 'm key BackSpace' 'm key BackSpace'
variant tall 'm click 300 91' "$RET" 'm type more' 'm drag 120 91 120 160' "$TAPE" 'm type z'
variant uneven 'm click 300 91' "$RET" 'm type more' 'm drag 120 91 120 112' "$TAPE" 'm key Right' "$RET" "$RET" "$RET" 'm type y' 'step grown' 'm drag 120 91 120 230' 'm type z'
variant beside 'm drag 120 91 300 112' "$TAPE" 'm click 420 91' "$RET" 'm type more'
variant besideback 'm drag 120 91 300 112' "$TAPE" 'm click 420 91' "$RET" 'm type more' "$RET" 'm type most' 'step grown' 'm key BackSpace' 'm key BackSpace' 'm key BackSpace' 'm key BackSpace' 'm key BackSpace'
variant besidefull 'm drag 120 91 300 112' "$TAPE" 'm click 420 91' "$RET" 'm type more' 'step grown' 'm key BackSpace' 'm key BackSpace' 'm key BackSpace' 'm key BackSpace' 'm key BackSpace'
variant shrinkpast 'm click 420 91' "$RET" 'm type more' 'm drag 120 91 300 122' "$TAPE" 'm key Right' "$RET" 'm type y' 'step grown' 'm drag 120 87 200 170' 'm type z'
variant cutshort 'm click 300 91' "$RET" 'm type more' "$RET" 'm type most' "$RET" 'm type last' 'm click 420 91' "$CUT"
variant cutlong 'm click 300 91' "$RET" 'm type more' "$RET" 'm type most' "$RET" 'm type last' "$CUT"
variant cutback 'm click 300 91' "$CUT" 'm type xy'
variant copied 'm drag 120 91 300 91' "$TAPE" 'm click 420 91' "$TOOL 115; sleep 1" 'm type x'
variant copiedbelow 'm click 300 91' "$RET" 'm type more' "$TOOL 115; sleep 1" 'm click 300 160' 'm type x'
variant remove 'm drag 120 91 120 112' "$TAPE" 'm key Right' "$RET" "$RET" "$RET" 'm type y' 'm click 420 91' "$TOOL 167; sleep 1.5"
variant addbeside 'm drag 120 91 120 112' "$TAPE" 'm click 420 91' "$TOOL 115; sleep 1"
variant addbesidelow 'm drag 120 91 120 112' "$TAPE" 'm click 420 112' "$TOOL 115; sleep 1"
variant delbeside 'm drag 120 91 120 112' "$TAPE" 'm click 420 112' "$TOOL 167; sleep 1.5"
variant choosebeside 'm drag 120 91 120 112' "$TAPE" 'm drag 420 91 120 100' 'step chosen' "$TOOL 115; sleep 1"
"$H/wn" stop > /dev/null

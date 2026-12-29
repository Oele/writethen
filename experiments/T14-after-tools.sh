#!/bin/bash
# T14: what the palette's tools leave chosen, after they worked and after their alerts, seen by
# typing "z" next (it empties the chosen cells and goes into the first); and how the rows share
# the height a joined cell needs.
#
# Each variant starts from a fresh boot with a 3 by 3 table WriteThen made, opened: "above", A1 to
# C3, "below". Log, document and screenshots (T14-<variant>.png) as in the other experiments.
# Give variant names as arguments to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T14
SHARED=$LAB/shared/T14
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T14-$name-$1" > /dev/null; }
style() { m pick 483 229 530 $((222 + 16 * ($1 - 1))); sleep 1; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  if [ "$name" != fresh ]; then
    m close
    # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
    cp "$LAB/sources/T14/table3" "$SHARED/table3"
    printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
    "$H/opendoc" "Unix:T14:table3" > /dev/null; sleep 2
  fi
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T14-$name" > /dev/null
  "$H/savedoc" "T14 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$LAB/sources/T14"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
{
  printf 'type\tabove\nkey\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
  printf 'type\tC3\nclick\t300 560\ntype\tbelow\n'
} > "$LAB/sources/T14/table3.log"
"$HERE/target/release/examples/wnreplay" "$LAB/sources/T14/table3.log" "$LAB/sources/T14/table3"
TOOL='m click 471'
variant toowide 'm click 200 112' "$TOOL 89; sleep 1.5; m key Return; sleep 1" 'step after' 'm type z'
variant rowcancel 'm drag 120 112 420 112' "$TOOL 167; sleep 1.5; step alert; m key alt+period; sleep 1" 'step after' 'm type z'
variant colcancel 'm drag 230 91 230 133' "$TOOL 141; sleep 1.5; m key alt+period; sleep 1" 'step after' 'm type z'
variant addrow 'm click 280 112' "$TOOL 115; sleep 1" 'step after' 'm type z'
variant delcol 'm click 280 112' "$TOOL 141; sleep 1" 'step after' 'm type z'
variant delrow 'm click 280 112' "$TOOL 167; sleep 1" 'step after' 'm type z'
variant delfirst 'm click 120 91' "$TOOL 167; sleep 1" 'step after' 'm type z'
variant cuth 'm click 280 112' "$TOOL 193; sleep 1" 'step after' 'm type z'
variant cutv 'm click 280 112' "$TOOL 219; sleep 1" 'step after' 'm type z'
variant tabend 'm click 500 133' 'm key Tab' 'step after' 'm type z' 'm key alt+z'
variant tabback 'm click 120 91' 'm key shift+Tab' 'step after' 'm type z'
variant tall 'm click 300 91' 'm key Return' 'm type more' 'm drag 120 91 120 160' "$TOOL 245; sleep 1" 'step joined' 'm key Right' 'm key Return' 'm key Return' 'm type y'
variant tallcut 'm drag 120 91 120 112' "$TOOL 245; sleep 1" "$TOOL 193; sleep 1" 'step after'
variant widecut 'm drag 120 91 300 91' "$TOOL 245; sleep 1" "$TOOL 219; sleep 1" 'step after'
variant tall3cut 'm drag 120 91 120 133' "$TOOL 245; sleep 1" "$TOOL 193; sleep 1" 'step after' "$TOOL 193; sleep 1" 'step again'
variant tallercut 'm drag 120 91 120 112' "$TOOL 245; sleep 1" 'm key Right' 'm key Return' 'm type four' 'm key Return' 'm type five' "$TOOL 193; sleep 1" 'step after'
variant wide3cut 'm drag 120 91 420 91' "$TOOL 245; sleep 1" "$TOOL 219; sleep 1" 'step after' "$TOOL 219; sleep 1" 'step again'
variant widetoo 'm click 120 91' "$TOOL 219; sleep 1" 'm drag 90 91 300 91' "$TOOL 245; sleep 1" 'step joined' "$TOOL 219; sleep 1" 'step after'
variant ell 'm drag 120 91 300 91' "$TOOL 245; sleep 1" 'm drag 120 122 120 143' 'step after' 'm drag 420 91 420 120' 'step beside' "$TOOL 245; sleep 1"
# One new cell alone: a row below C2 in what is left of the table without A and B, a column beside B3 in B3 and C3.
variant onecol 'm drag 120 91 300 91' "$TOOL 141; sleep 1" 'm click 120 112' "$TOOL 115; sleep 1" 'step after' 'm type z'
variant onerow 'm drag 120 91 120 112' "$TOOL 167; sleep 1" 'm click 120 91' "$TOOL 141; sleep 1" 'm click 120 91' "$TOOL 89; sleep 1" \
  'step after' 'm type z'
"$H/wn" stop > /dev/null

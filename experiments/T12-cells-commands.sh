#!/bin/bash
# T12: commands with several cells of a table chosen. T8 bold: Bold changed both cells. In
# documents that WriteThen makes and WriteNow opens (T5's: a table of A1 to C3 between "above"
# and "below"), a drag from A1 to B2, then, each variant after a fresh boot, logged
# (docs/T12/<v>.log), photographed (T12-<v>) and saved (<v>.wn):
#   center     the ruler activated and its centre button clicked
#   left150    the ruler activated and the left-margin marker dragged half an inch
#   font       Font ▸ Helvetica
#   case       Change Case…, Return (UPPERCASE; the texts typed "a1" and so on before it)
#   parastyle  Custom ▸ Paragraph Styles ▸ Header Style
#   return     Return
#   tab        Tab, then "z"
#   right      Right, then "z"
#   left       Left, then "z"
#   delete     the forward Delete key
#   paste      "above" copied first; Paste over the chosen cells
#   page       Format ▸ Insert Page #
#   note       Insert New Footnote, "n", Document View
#   clear      Edit ▸ Clear
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T12
SHARED=$LAB/shared/T12
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T12-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  m close
  # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
  cp "$LAB/sources/T12/table3" "$SHARED/table3"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
  "$H/opendoc" "Unix:T12:table3" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T12-$name" > /dev/null
  "$H/savedoc" "T12 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$LAB/sources/T12"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
{
  printf 'type\tabove\nkey\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
  printf 'type\tC3\nclick\t300 560\ntype\tbelow\n'
} > "$LAB/sources/T12/table3.log"
"$HERE/target/release/examples/wnreplay" "$LAB/sources/T12/table3.log" "$LAB/sources/T12/table3"
FOUR='m drag 120 91 300 112'
RULER='m click 100 36; sleep 0.8'          # the first click on the ruler only activates it
variant center "$FOUR" "$RULER" 'step ruler; m click 139 53; sleep 0.8' 'step center' 'm click 300 560'
variant left150 "$FOUR" "$RULER" 'm drag 77 36 113 36; sleep 0.8' 'm click 300 560'
variant font "$FOUR" 'm hold 252 9 T12-fontmenu > /dev/null; m menu 252 9 262 75; sleep 0.8'
variant case 'm drag 80 91 94 91' 'm type a1' 'm click 330 91' 'm type x' "$FOUR" 'm key shift+alt+w; sleep 1.2; m key Return; sleep 0.8'
variant parastyle "$FOUR" 'm submenu 200 9 240 123 400 219; sleep 1' 'step style'
variant return "$FOUR" 'm key Return'
variant tab "$FOUR" 'm key Tab' 'm type z'
variant right "$FOUR" 'm key Right' 'm type z'
variant left "$FOUR" 'm key Left' 'm type z'
variant delete "$FOUR" 'm key Delete'
variant paste 'm dclick 90 72' 'm key alt+c' "$FOUR" 'm key alt+v'
variant page "$FOUR" 'm menu 139 9 170 139; sleep 0.8'
variant note "$FOUR" 'm key shift+alt+n; sleep 0.8' 'step noted' 'm type n' 'm key alt+d'
variant clear "$FOUR" 'm menu 90 9 110 107; sleep 0.8'
"$H/wn" stop > /dev/null

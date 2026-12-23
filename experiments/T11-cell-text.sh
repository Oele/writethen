#!/bin/bash
# T11: selecting and copying the text of one table cell. T6 copy dragged past the end of A1's
# text, and what Paste put into another cell had an empty paragraph after it. In documents that
# WriteThen makes and WriteNow opens (T5's: a table of A1 to C3 between "above" and "below"),
# each variant after a fresh boot, logged (docs/T11/<v>.log), photographed (T11-<v>-selected
# before Copy, T11-<v>) and saved (<v>.wn):
#   past       a drag in A1 from before its text to well past it, Copy, a click after "C3", Paste
#   pastmain   the same, pasted after "below"
#   exact      a drag in A1 to just behind its last letter, Copy, after "C3", Paste
#   double     a double-click on A1, Copy, after "C3", Paste
#   triple     a triple-click on A1, Copy, after "C3", Paste
#   keys       a click at A1's end, Command-Shift-Left, Copy, after "C3", Paste
#   all        a click in A1, Select All, photographed, Copy, after "below", Paste
#   allcell    the same, pasted after "C3"
#   tab        a click in A1, Tab (B1's text selected), Copy, after "C3", Paste
#   maindrag   a drag past the end of "above" from its start, Copy, after "C3", Paste
#   header     a click after "C3", Insert New Header (T6 header)
#   styled     a drag in A1 past its text, Bold, then "z" typed over it
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T11
SHARED=$LAB/shared/T11
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T11-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  m close
  # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
  cp "$LAB/sources/T11/table3" "$SHARED/table3"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
  "$H/opendoc" "Unix:T11:table3" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T11-$name" > /dev/null
  "$H/savedoc" "T11 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$LAB/sources/T11"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
{
  printf 'type\tabove\nkey\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
  printf 'type\tC3\nclick\t300 560\ntype\tbelow\n'
} > "$LAB/sources/T11/table3.log"
"$HERE/target/release/examples/wnreplay" "$LAB/sources/T11/table3.log" "$LAB/sources/T11/table3"
COPY='step selected; m key alt+c'
INC3='m click 440 133; m key alt+v'
BELOW='m click 300 152; m key alt+v'
variant past 'm drag 78 91 200 91' "$COPY" "$INC3"
variant pastmain 'm drag 78 91 200 91' "$COPY" "$BELOW"
variant exact 'm drag 80 91 94 91' "$COPY" "$INC3"
variant double 'm dclick 86 91' "$COPY" "$INC3"
variant triple 'm tclick 86 91' "$COPY" "$INC3"
variant keys 'm click 200 91' 'm key alt+shift+Left' "$COPY" "$INC3"
variant all 'm click 200 91' 'm key alt+a' "$COPY" "$BELOW"
variant allcell 'm click 200 91' 'm key alt+a' "$COPY" "$INC3"
variant tab 'm click 200 91' 'm key Tab' "$COPY" "$INC3"
variant maindrag 'm drag 72 72 300 72' "$COPY" "$INC3"
variant header 'm click 440 133' 'm key shift+alt+h; sleep 1; step selected'
variant styled 'm drag 78 91 200 91' 'm key alt+b' 'step selected' 'm type z'
"$H/wn" stop > /dev/null

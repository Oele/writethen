#!/bin/bash
# L15: where the insertion point stands at the end of italic text, which keeps room after it
# (L12, L13). A document that WriteThen wrote has the lines "HIH HIH HIH" with the second word
# italic, and "HIH HIH" with the last word italic, in Geneva 12 and in Times 18; opened after a
# fresh boot. The insertion point goes to the start of the text, then right by one character at
# a time; its place is photographed after each step ($WRITETHEN_LAB/shots/L15-<n>.png), 38 in
# all.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
SHARED=$LAB/shared/L15
SOURCES=$LAB/sources/L15
m() { "$H/m" "$@"; }
mkdir -p "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
printf '%s' 'Geneva 12|HIH <italic|HIH> HIH
Geneva 12|HIH <italic|HIH>
Times 18|HIH <italic|HIH> HIH
Times 18|HIH <italic|HIH>' > "$SOURCES/lines.txt"
"$HERE/target/release/examples/wnrewrite" --marks "$SOURCES/lines.txt" "$SOURCES/lines"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
cp "$SOURCES/lines" "$SHARED/lines"
printf 'nX^2nX^n\001\000' > "$SHARED/.finf/lines"; head -c 22 /dev/zero >> "$SHARED/.finf/lines"
"$H/opendoc" "Unix:L15:lines" > /dev/null; sleep 3
m click 74 72; sleep 0.5; m move 790 590; sleep 0.5
for n in $(seq -w 0 37); do
  # The insertion point blinks: two photographs, half a period apart.
  m shot "L15-$n-a" > /dev/null; sleep 0.53; m shot "L15-$n-b" > /dev/null
  m key Right; sleep 0.3
done
"$H/wn" stop > /dev/null

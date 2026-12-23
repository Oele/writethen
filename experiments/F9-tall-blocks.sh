#!/bin/bash
# F9: how tall a block of the main text may be (L14: a document whose text WriteThen wrote as
# one block about 32 000 pixels tall did not open: "That operation can't be completed because a
# resulting paragraph would be too tall"). Documents that WriteThen wrote, of N paragraphs of
# one line of Geneva 12 (16 pixels), opened after a fresh boot and saved as text and as WriteNow
# ($WRITETHEN_LAB/docs/F9/<v>.{txt,wn}). When these ran, WriteThen wrote the text in one block;
# since then it cuts it at 16 384 pixels (the cut variants).
#   lines<N>   N paragraphs: 2000 (32 000 pixels), 2040, 2047 (32 752), 2048 (32 768), 2060, 2500
#   typed      lines2040 opened, then 20 more paragraphs pasted at the end: does WriteNow split
#              the block, or refuse?
#   cut2500 cut9000   2500 and 9000 paragraphs (40 000 and 144 000 pixels) in the blocks
#              WriteThen makes now
#   one2100    one paragraph of 2100 lines (words of 78 "x", one a line)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/F9
SHARED=$LAB/shared/F9
SOURCES=$LAB/sources/F9
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
for v in ${*:-lines2000 lines2040 lines2047 lines2048 lines2060 lines2500 typed one2100 cut2500 cut9000}; do
  "$PY" -c "
import sys
v = sys.argv[1]
if v == 'one2100':
    print(' '.join(['x' * 60] * 2100), end='')
else:
    n = 2040 if v == 'typed' else int(v[-4:])
    print('\n'.join('%04d' % i for i in range(n)), end='')" "$v" > "$SOURCES/$v.txt"
  "$HERE/target/release/examples/wnrewrite" "$SOURCES/$v.txt" "$SOURCES/$v"
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  if [ "$v" = typed ]; then
    for i in $(seq 1 20); do m type "more $i"; m key Return; done
    m key alt+a; sleep 0.5; m key alt+c; sleep 1
  fi
  [ "$v" = typed ] || m close
  cp "$SOURCES/$v" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:F9:$v" > /dev/null; sleep 5
  if [ "$v" = typed ]; then
    m key alt+Down; sleep 2; m key End; sleep 1; m key alt+v; sleep 3
  fi
  m move 790 590; sleep 0.3; m shot "F9-$v" > /dev/null
  "$H/savedoc" "F9 $v t" "$OUT/$v.txt" text > /dev/null 2>&1 || echo "$v: no text"
  "$H/savedoc" "F9 $v" "$OUT/$v.wn" > /dev/null 2>&1 || echo "$v: not saved"
  echo "$v done"
done
"$H/wn" stop > /dev/null

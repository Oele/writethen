#!/bin/bash
# F8: how WriteNow stores a long text. L12's documents, written by WriteThen with their whole
# text in one block of 46 and 102 KB, did not open ("Unexpected error #-21 occurred while
# reading or writing the disk"); L11's of 29 KB did. It was not the block's size but a field at
# the end of the root, the room for the chain, which WriteThen always wrote as 32 KB
# (spec/file-format.md, 0x1d6); with it filled in all of these open.
# In WriteNow, each variant in a new document, saved as $WRITETHEN_LAB/docs/F8/<v>.wn:
#   paras      a paragraph of 800 characters, doubled six times with Select All, Copy, Paste
#   parasmore  the same doubled seven times
#   onepara    800 characters without a Return, doubled six times: one paragraph
#   edited     paras, then "#" typed at the start of the text, saved again under a new name
# Opened: documents that WriteThen wrote with their text in one block of about so many bytes,
# (30000 to 40000; one<n>) saved as text by WriteNow if they open (one<n>.txt).
#   againparas againonepara   paras' and onepara's files opened again, so that WriteNow reads
#              what it wrote
#   pages40000 WriteThen's 40000 with a page break every 5000 bytes: eight blocks
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/F8
SHARED=$LAB/shared/F8
SOURCES=$LAB/sources/F8
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
ONLY=" $* "
wanted() { [ "$ONLY" = "  " ] || [[ "$ONLY" == *" $1 "* ]]; }
text800=$("$PY" -c "print((' '.join('%03d alpha bravo charlie delta echo' % i for i in range(40)))[:799] + '.')")
double() {
  local i
  for i in $(seq "$1"); do
    m key alt+a; sleep 0.5; m key alt+c; sleep 1; m key Right; sleep 0.5; m key alt+v; sleep 2
  done
}
for v in paras parasmore onepara edited; do
  wanted $v || continue
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  m type "$text800"; sleep 1
  [ $v = onepara ] || m key Return
  case $v in parasmore) double 7;; *) double 6;; esac
  sleep 2
  if [ $v = edited ]; then
    "$H/savedoc" "F8 first" "$OUT/first.wn" > /dev/null || echo "$v: not saved"
    m key super+Up; sleep 1; m key Home; sleep 1; m click 74 72; sleep 0.5; m type '#'; sleep 1
  fi
  m move 790 590; sleep 0.3; m shot "F8-$v" > /dev/null
  "$H/savedoc" "F8 $v" "$OUT/$v.wn" > /dev/null || echo "$v: not saved"
  echo "$v done"
done
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
for v in one30000 one32000 one32700 one33000 one36000 one40000 againparas againonepara pages40000; do
  wanted $v || continue
  case $v in
    again*) cp "$OUT/${v#again}.wn" "$SOURCES/$v";;
    *) "$PY" -c "
import sys
kind, n = sys.argv[1][:-5], int(sys.argv[1][-5:]) // 100
page = lambda i: '\f' if kind == 'pages' and i and i % 50 == 0 else ''
print('\n'.join(page(i) + '%04d ' % i + 'x' * 94 for i in range(n)), end='')" $v > "$SOURCES/$v.txt"
      "$HERE/target/release/examples/wnrewrite" "$SOURCES/$v.txt" "$SOURCES/$v";;
  esac
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:F8:$v" > /dev/null; sleep 4
  m move 790 590; sleep 0.3; m shot "F8-$v" > /dev/null
  "$H/savedoc" "F8 $v" "$OUT/$v.txt" text > /dev/null 2>&1 || echo "$v: no text"
  echo "$v done"
done
"$H/wn" stop > /dev/null

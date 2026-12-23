#!/bin/bash
# L11: the widths Page Setup's Fractional Widths lays text out with (P17 fractimes: Times 12
# broke its lines as the outline font's unrounded widths do; Geneva 12 as without it). A
# document that WriteThen wrote has a paragraph of 110 words in each of 46 formats: the nine
# fonts in 12 and 17 points, and Times, Helvetica, Geneva and Courier 12 in bold, italic, both,
# outline, shadow, condense and extend; opened after a fresh boot and saved as WriteNow and as
# "Text with line breaks" ($WRITETHEN_LAB/docs/L11/<v>.{wn,txt}).
#   on    Fractional Widths on
#   off   off
#   on2 off2   the nine fonts in 9, 14, 24 and 36 points
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/L11
SHARED=$LAB/shared/L11
SOURCES=$LAB/sources/L11
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" - "$SOURCES" <<'PY'
import random, sys
words = ('the quick brown fox jumps over lazy dog Alpha Bravo charlie delta echo foxtrot golf hotel India '
         'juliet Kilo lima mike November oscar papa Quebec romeo sierra tango uniform Victor whiskey xray '
         'yankee zulu while wizards mix 12 34 567 89, vex my box; Why? (Yes!) A. We Wax It').split()
fonts = ['Chicago', 'Courier', 'Geneva', 'Helvetica', 'Monaco', 'New York', 'Palatino', 'Symbol', 'Times']
styles = ['bold', 'italic', 'bold italic', 'outline', 'shadow', 'condense', 'extend']
first = [f'{f} {n}' for f in fonts for n in (12, 17)]
first += [f'{f} 12 {s}' for f in ('Times', 'Helvetica', 'Geneva', 'Courier') for s in styles]
second = [f'{f} {n}' for f in fonts for n in (9, 14, 24, 36)]
for name, formats in (('one', first), ('two', second)):
    dice = random.Random(name)
    with open(f'{sys.argv[1]}/{name}.txt', 'w') as out:
        out.write('\n'.join(f'{f}|' + ' '.join(dice.choice(words) for _ in range(110)) for f in formats))
PY
R=$HERE/target/release/examples/wnrewrite
"$R" --fractional "$SOURCES/one.txt" "$SOURCES/on"
"$R" "$SOURCES/one.txt" "$SOURCES/off"
"$R" --fractional "$SOURCES/two.txt" "$SOURCES/on2"
"$R" "$SOURCES/two.txt" "$SOURCES/off2"
for v in ${*:-on off on2 off2}; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:L11:$v" > /dev/null; sleep 3
  m move 790 590; sleep 0.3; m shot "L11-$v" > /dev/null
  "$H/savedoc" "L11 $v t" "$OUT/$v.txt" textlb > /dev/null || echo "$v: no text"
  "$H/savedoc" "L11 $v" "$OUT/$v.wn" > /dev/null || echo "$v: not saved"
  echo "$v done"
done
"$H/wn" stop > /dev/null

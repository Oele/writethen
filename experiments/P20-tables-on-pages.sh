#!/bin/bash
# P20: where a table and the text round it come on the pages (spec/printing.md). Each variant opens P8's
# 100 one-line paragraphs of 16 points (39 fill a page) in a fresh WriteNow and puts a table of 2 columns
# and 3 rows, 64 points high, behind one of them with Insert Table, which leaves an empty line below it. It is
# photographed (P20-<v>-1, -2), printed ($WRITETHEN_LAB/docs/P20/<v>.ps), logged and saved (<v>.wn).
#   early      behind line 010
#   low        behind line 037: too tall for what is left of the page
#   edge       behind line 035: it fits, the empty line below it does not
#   lowkept    as low, then lines 036 and 037, the table and the empty line kept on the same page
#   edgekept   as edge, then the same with lines 034 and 035
#   nearkept   as low, line 037 kept before the table is put in (behind line 054: the second ⌘↑ went to the
#              window's top line)
#   two        behind line 033, then another above line 035, for which the page has no room
#   two25      the same behind line 025 and above line 027, where both fit
#   pair       behind line 033, then another in the empty line below it: the first alone fits
#   full, tallin   behind line 010 a table of 30 rows, 631 points, as high as a page has room for, and one of
#              31, 652 points
#   many       nine tables below each other behind line 010, more than a page has room for
#   long       a table of 3 rows between lines 010 and 011, line 011 being a paragraph of 60 lines
#   longkept   the paragraph of 60 lines without a table, kept on the same page
#   longlow    as long, with a paragraph of 20 lines, between lines 030 and 031
#   written    early's document as WriteThen wrote it until this experiment, with all the text after the table in
#              the table's block, opened, photographed and printed; writtenlow: the same of low's
#   new, newlow, newlong   the documents of early, low and long as WriteThen writes them since
#   newedit    as new, then typed at the end of line 010, in the first cell, in the line below the table and
#              in line 011
#   tall       a table of 31 rows, 652 points, alone in the document: T20's rows31 as WriteNow saved it
#   newfull, newtall   the documents of full and tall without Keep on the table's block
#   newpair    the document WriteThen has after pair's steps, whose tables are in a block each
# P20_FILES=1 only writes the documents of the last ones from what the first ones saved, into
# $WRITETHEN_LAB/sources/P20, those that are not there yet.
#   allkept    as early, then all of the text kept
#   colsleft   as early, then two columns in Page Setup: the table is wider than its column, the first
#   colsright  the same behind line 045, in the second column
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/P20
SHARED=$LAB/shared/P20
m() { "$H/m" "$@"; }
ONLY=" $* "
step() { n=$((n + 1)); (unset M_LOG; m move 790 590; sleep 0.4; m shot "P20-$name-$n" > /dev/null); }
to() { m key alt+Up; m key $(printf 'Down %.0s' $(seq 2 "$1")); sleep 0.5; m key alt+Right; sleep 0.3; } # to N: the end of line N
made() { m key alt+shift+t; sleep 1.5; m dclick 368 331; m type 2; m key Tab; m type "${1:-3}"; m key Return; sleep 1.5; }
variant() {
  local step; name=$1 n=0; shift
  [ -z "${P20_FILES:-}" ] || return 0
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "${SOURCE:-$LAB/sources/P8/lines100}" "$SHARED/$name"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$name"; head -c 22 /dev/zero >> "$SHARED/.finf/$name"
  "$H/opendoc" "Unix:P20:$name"; sleep 3
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for step in "$@"; do eval "$step"; sleep 0.5; done
  unset M_LOG; step
  "$H/savedoc" "P20 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  # Printing long ends in a system error: the Mac stands still.
  if timeout 150 "$H/printps" "P20 $name.ps" "$OUT/$name.ps"; then echo "$name printed"; else echo "$name: no PostScript"; step; fi
}
mkdir -p "$OUT" "$SHARED/.finf"
BELOW='m key Down Down Down; sleep 0.5; m key shift+Up shift+Up shift+Up; sleep 0.5; step; m key alt+shift+k'
variant early 'to 10; made'
variant low 'to 37; made'
variant edge 'to 35; made'
variant lowkept 'to 37; made' "$BELOW"
variant edgekept 'to 35; made' "$BELOW"
variant nearkept 'to 37; m key alt+shift+k; sleep 0.5' 'to 37; made'
variant allkept 'to 10; made' 'm key Down Down Down; sleep 0.5; m key alt+a; m key alt+shift+k'
cols() { # cols N: Number of Columns in Page Setup, and OK in the alert about the narrower column (P12)
  (unset M_LOG; m key alt+shift+u; sleep 3; m dclick 528 196; sleep 0.5; m type "$1"; sleep 1; m click 603 44; sleep 3
   step; m key Return; sleep 1)
  n=$((n + 1))
}
variant colsleft 'to 10; made' 'cols 2'
variant colsright 'to 45; made' 'cols 2'
variant two 'to 33; made' 'm key Down Down Down; sleep 0.5; made'
variant two25 'to 25; made' 'm key Down Down Down; sleep 0.5; made'
variant pair 'to 33; made' 'm key Down; sleep 0.5; made'
variant full 'to 10; made 30'
variant tallin 'to 10; made 31'
variant many 'to 10; made' 'for i in 1 2 3 4 5 6 7 8; do m key Down; sleep 0.5; made; done'
lines() { # FROM TO WORDS: the numbered lines, the first of them a paragraph of so many words more
  for i in $(seq "$1" "$2"); do
    printf 'Line %03d' "$i"; [ "$i" != "$1" ] || printf ' bravo%.0s' $(seq "$3"); echo
  done
}
WRITER=$HERE/target/release/examples/wnrewrite
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
mkdir -p "$LAB/sources/P20"
made_source() { SOURCE=$LAB/sources/P20/$1; [ -s "$SOURCE" ] || "$WRITER" "$LAB/sources/P20/$1.txt" "$SOURCE"; }
{ seq -f 'Line %03g' 10; lines 11 40 720; } > "$LAB/sources/P20/para60.txt"
{ seq -f 'Line %03g' 30; lines 31 60 240; } > "$LAB/sources/P20/para20.txt"
START='m key alt+Up; m key $(printf "Down %.0s" $(seq $AT)); sleep 0.5; m key alt+Left; sleep 0.3; made'
made_source para60; AT=10 variant long "$START"
made_source para60; variant longkept 'm key alt+Up; m key $(printf "Down %.0s" $(seq 10)); sleep 0.5; m key alt+shift+k'
made_source para20; AT=30 variant longlow "$START"
if [ ! -s "$LAB/sources/P20/newpair" ] && [ -s "$OUT/pair.log" ]; then
  (cd "$HERE/core" && cargo build -q --release --example wnreplay)
  "$HERE/target/release/examples/wnreplay" "$OUT/pair.log" "$LAB/sources/P20/newpair" "$LAB/sources/P8/lines100"
fi
for pair in newpair: new:early newlow:low newlong:long written:early writtenlow:low; do
  SOURCE=$LAB/sources/P20/${pair%:*}
  [ -s "$SOURCE" ] || [ ! -s "$OUT/${pair#*:}.wn" ] || "$WRITER" "$OUT/${pair#*:}.wn" "$SOURCE"
  [ -n "${P20_FILES:-}" ] || variant "${pair%:*}"
done
SOURCE=$LAB/sources/P20/new variant newedit 'to 10; m type " ten"' 'm key Down; m type cell; m key Down Down Down' \
  'm type empty; m key Down; m type eleven'
TALL=$LAB/docs/T20/rows31.wn
[ ! -s "$TALL" ] || SOURCE=$TALL variant tall
for pair in "newtall:$TALL" "newfull:$OUT/full.wn"; do
  SOURCE=$LAB/sources/P20/${pair%%:*}
  if [ ! -s "$SOURCE" ] && [ -s "${pair#*:}" ]; then
    "$WRITER" "${pair#*:}" "$SOURCE"
    python3 - "$SOURCE" << 'EOF'
import sys
data = open(sys.argv[1], "rb").read()
assert data.count(b"\x65\x20\x00\x00") == 1
open(sys.argv[1], "wb").write(data.replace(b"\x65\x20\x00\x00", b"\x64\x20\x00\x00"))
EOF
  fi
  variant "${pair%%:*}"
done
"$H/wn" stop > /dev/null

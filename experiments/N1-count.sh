#!/bin/bash
# N1: what Edit ▸ Count… counts. In one new document after a fresh boot: for each variant the
# text is typed over what was there, Count… chosen and its dialog photographed (N1-<v>).
# Each variant is logged (docs/N1/<v>.log); the numbers in the photographs were read by eye.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/N1
m() { "$H/m" "$@"; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  m key alt+a; m key BackSpace; sleep 0.3
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.3; done
  unset M_LOG
  m menu 90 9 110 219; sleep 1.2; m move 790 590; sleep 0.3
  m shot "N1-$name" > /dev/null
  m key Return; sleep 1
  echo "$name done"
}
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
variant empty
variant letter 'm type a'
variant two 'm type "Hello world"'
variant spaces 'm type "one  two "'
variant lead 'm type "  one"'
variant onlyspace 'm type "   "'
variant quote "m type \"don't stop\""
variant hyphen 'm type "well-known fact"'
variant number 'm type "3.14 and 1,000"'
variant digits 'm type "123 456"'
variant marks 'm type "one, two; three."'
variant nospace 'm type "one,two.three"'
variant slash 'm type "a/b c&d"'
variant emdash 'm type "one"' 'm key shift+super+minus' 'm type "two"'
variant loose 'm type "one - two"'
variant onlymarks 'm type "!!! ???"'
variant tab 'm type one' 'm key Tab' 'm type two'
variant paras 'm type one' 'm key Return' 'm type two'
variant blanks 'm type one' 'm key Return' 'm key Return' 'm key Return' 'm type two'
variant lastblank 'm type one' 'm key Return'
variant soft 'm type mis' 'm key alt+minus' 'm type take'
variant hard 'm type one' 'm key super+space' 'm type two'
variant break 'm type one' 'm key shift+alt+b' 'm type two'
variant long 'm type "The quick brown fox jumps over the lazy dog, twice."' 'm key Return' 'm type "Once more."'
variant select 'm type "one two three"' 'm key super+shift+Left'
variant part 'm type "one two three"' 'm key shift+Left' 'm key shift+Left'
variant middle 'm type "one two three"' 'm key super+Left' 'm key Left' 'm key shift+Left' 'm key shift+Left' 'm key shift+Left' 'm key shift+Left'
variant twoparas 'm type one' 'm key Return' 'm type two' 'm key shift+Up'
# These bring stories of their own, so they come last.
variant note 'm type "one two"' 'm key shift+alt+n; sleep 0.5; m type "a note"; m key alt+d; sleep 0.5'
variant table 'm type "one two"' 'm key alt+shift+t; sleep 1; m dclick 368 331; m type 2; m key Tab; m type 1; m key Return; sleep 1' 'm type "in cell"' 'm key Tab' 'm type three'
"$H/wn" stop > /dev/null

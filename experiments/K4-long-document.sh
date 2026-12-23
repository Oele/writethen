#!/bin/bash
# K4: keys in a document longer than the window, and what makes WriteNow forget the horizontal
# position ↑ and ↓ keep. The long document, written by WriteThen, has 80 lines, each a paragraph:
# "Line 01 alpha bravo charlie delta" and so on. After the keys "#" is typed where the insertion
# point is, and the document saved as docs/K4/<v>.wn; docs/K4/<v>.log has the steps ("opendoc"
# and "new" say which document they are in), and pictures show the window before (K4-<v>-before)
# and after "#" (K4-<v>). Each variant once after a fresh boot.
#   down1 down2 down3     Command-Down, one to three times
#   up1 up2               after three of those, Command-Up once or twice
#   page1 page2 page3 pageup   Page Down so many times, then Command-Up: the line at the
#                         window's top; Page Down twice, Page Up, Command-Up
#   pagebottom            Page Down, then Command-Down: the line at the window's bottom
#   pagetype              Page Down, then "#" at once
#   end endup home        End, then Command-Down; End, then Command-Up; End, Home, Command-Up
#   below below2          Command-Down, then Down once or twice, then Command-Up
#   above                 after three Command-Down, Command-Up, Up, then Command-Down
#   typebelow             Command-Down, Return, "x", then Command-Up
# In a new document with "Alpha bravo charlie.", "Hi" and "Golf hotel india.", from its end: Up,
# then something, then Up: the first line at the place under "india." if it is kept, near "Hi"
# if not:
#   keep (nothing) leftright typed typeback back click cmdleft cmdright bold shiftup pageupx font
# In a new document with K3's words over a line of its own, Option-Up from the places below them:
#   words1 to words8
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/K4
SHARED=$LAB/shared/K4
SOURCES=$LAB/sources/K4
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
if [ ! -f "$SOURCES/long" ]; then
  for n in $(seq -w 1 80); do echo "Line $n alpha bravo charlie delta"; done > "$SOURCES/long.txt"
  "$HERE/target/release/examples/wnrewrite" "$SOURCES/long.txt" "$SOURCES/long"
fi
# Saving a document opened from there takes it away, so it is put there for each variant. It is
# there twice: a key that repeats on a busy machine still finds one of them.
sources() {
  local l
  rm -f "$SHARED"/* "$SHARED"/.finf/*
  for l in l m; do
    cp "$SOURCES/long" "$SHARED/$l"
    printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$l"
    head -c 22 /dev/zero >> "$SHARED/.finf/$l"
  done
}
open() {
  (unset M_LOG; "$H/opendoc" "Unix:K4:l" > /dev/null) || echo "$name: opendoc"
  printf 'opendoc\tlong\n' >> "$M_LOG"; sleep 2
}
fresh() { m new; printf 'new\t\n' >> "$M_LOG"; sleep 1; }
keys() { local n=$1 i; for i in $(seq 1 "$n"); do m key "$2"; sleep 0.7; done; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  sources
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  (unset M_LOG; m shot "K4-$name-before" > /dev/null)
  m type '#'; sleep 0.7
  unset M_LOG
  m shot "K4-$name" > /dev/null
  "$H/savedoc" "K4 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
UP='keys 1 alt+Up'; DOWN='keys 1 alt+Down'

for n in 1 2 3; do variant down$n open "keys $n alt+Down"; done
for n in 1 2; do variant up$n open 'keys 3 alt+Down' "keys $n alt+Up"; done
for n in 1 2 3; do variant page$n open "keys $n Page_Down" "$UP"; done
variant pageup open 'keys 2 Page_Down' 'keys 1 Page_Up' "$UP"
variant pagebottom open 'keys 1 Page_Down' "$DOWN"
variant pagetype open 'keys 1 Page_Down'
variant end open 'keys 1 End' "$DOWN"
variant endup open 'keys 1 End' "$UP"
variant home open 'keys 1 End' 'keys 1 Home' "$UP"
variant below open "$DOWN" 'keys 1 Down' "$UP"
variant below2 open "$DOWN" 'keys 2 Down' "$UP"
variant above open 'keys 3 alt+Down' "$UP" 'keys 1 Up' "$DOWN"
variant typebelow open "$DOWN" 'm key Return; m type x' "$UP"

SHORT="fresh; m type 'Alpha bravo charlie.'; m key Return; m type Hi; m key Return; m type 'Golf hotel india.'; sleep 0.5; keys 1 Up"
kept() { local name=$1; shift; variant "$name" "$SHORT" "$@" 'keys 1 Up'; }
kept keep
kept leftright 'keys 1 Left' 'keys 1 Right'
kept typed 'm type x'
kept typeback 'm type x' 'keys 1 BackSpace'
kept back 'keys 1 BackSpace'
kept click 'm click 200 80'
kept cmdleft 'keys 1 alt+Left'
kept cmdright 'keys 1 alt+Right'
kept bold 'keys 1 alt+b'
kept shiftup 'keys 1 shift+Up' 'keys 1 Down'
kept pageupx 'keys 1 Page_Up'
kept font 'm key alt+k'

WORDS="Don't stop: it's 3.14 or 2,5 and e-mail's fine;  two  spaces."
n=0
for x in 85 105 125 160 180 215 245 285; do
  n=$((n + 1))
  variant words$n fresh 'm type "$WORDS"; m key Return; m type "iiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiiii"; sleep 0.5' \
    "m click $x 80" 'keys 1 super+Up'
done
"$H/wn" stop > /dev/null

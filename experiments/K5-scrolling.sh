#!/bin/bash
# K5: how far the window scrolls. K4's document of 80 lines is opened and keys pressed or the
# scroll bar clicked, with a picture after each (K5-<v>-0 right after opening, then -1, -2, …);
# nothing is saved. Which lines show, and where, says how far it is scrolled. Each variant once
# after a fresh boot.
#   pages    Page Down four times, Page Up four times
#   ends     End, Home, End, Page Up, Home, Page Down
#   tops     Command-Down four times, Command-Up five times
#   lines    Command-Down, then Down six times, Command-Up, then Up six times
#   typing   Command-Down, then Return six times
#   back     Command-Down twice, Home, "x"; End, "y"; Page Up twice, Left
#   grey     the scroll bar's grey area below the box three times, above it three times
#   arrows   its lower arrow three times, its upper arrow three times
#   thumb    its box dragged down 100 pixels, 100 more, up 50
#   middle   a click at y 400, "x", Return, "x", Return, Return, Backspace twice
#   wrap     a click at the end of the line at y 548, then words until the line has wrapped twice
#   backup   a click at y 80, then Backspace at the line's start twice, "x"
#   downs    a click at y 548, the last line but one that is whole, then Down 5 times
#   ups      Page Down, a click at y 100, then Up 5 times
#   flush    Command-Down, "x", "x"
#   flushr   Command-Down, Right, Right
#   part     a click at y 578, on the line of which 5 rows show, "x", "x"
#   partd    the same click, then Down twice
#   parttop  Page Down, a click at y 61, on the line half above the window, "x", Up
#   outdown  Command-Down twice, Home, Down
#   outup    Command-Down twice, End, Up
#   outshift the same with Shift-Down after Home
#   shiftd   a click at y 548, then Shift-Down 5 times
#   shiftall Command-Down, Shift-Command-Down twice
#   all      Command-A, then Right
#   undo     a click at y 100, "x", End, Command-Z
#   paste    a click at y 100, a drag over 10 lines, Command-C, a click at y 548, Command-V, Command-V
#   cut      Command-Down twice, a drag from y 200 to y 100, Command-X
#   cutb     a click at y 564 on the last whole line, the up arrow once, "x"
#   cutt     a click at y 68 on the first line, the down arrow once, "x"
#   whole    Home, Command-Down, "x": the last line ends where the window does
#   wholed   Home, Command-Down twice
#   tops2    a click at y 564, Down, Command-Down
#   tops3    Page Down, a click at y 100, Up 3 times, Command-Up
#   undostay a click at y 400, "x", the down arrow 3 times, Command-Z, Command-Z
#   redo     a click at y 100, "x", Command-Z, End, Command-Z
#   right    a click at y 564, Command-Right, Right
#   find     Command-F, "ine 60", Return, Command-W
#   bold     a click at y 100, Shift-Down, End, Command-B
#   goto     Go to Page... (Shift-Command-G), "3", Return, "x"; the dialog again, "2", Return, Up
#   gotoself a click at y 400, Go to Page... with the number it proposes, once more
#   gosel    Command-Down twice, Home, View > Go to Selection, End, Go to Selection; a drag from
#            y 400 to y 100, the down arrow twice, Go to Selection
# In a new document:
#   fresh    Return, 4 at a time, 40 in all
#   short    "x" and Return 4 times, Command-Down twice, "y", Command-Up 3 times, "z"
#   words    "x" and Return, 4 at a time, 40 in all
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/K5
SHARED=$LAB/shared/K5
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf"
# Saving a document opened from there takes it away, so it is put there for each variant. It is
# there twice: a key that repeats on a busy machine still finds one of them.
sources() {
  local l
  rm -f "$SHARED"/* "$SHARED"/.finf/*
  for l in l m; do
    cp "$LAB/sources/K4/long" "$SHARED/$l"
    printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$l"
    head -c 22 /dev/zero >> "$SHARED/.finf/$l"
  done
}
ONLY=" $* "
variant() {
  local c n=0 name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  sources
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  case $name in
    fresh|words|short) m new;;
    *) "$H/opendoc" "Unix:K5:l" > /dev/null || { echo "$name: opendoc"; return 0; };;
  esac
  sleep 2
  m shot "K5-$name-0" > /dev/null
  export M_LOG=$OUT/$name.log
  case $name in fresh|words|short) printf 'new\t\n' > "$M_LOG";; *) printf 'opendoc\tlong\n' > "$M_LOG";; esac
  for c in "$@"; do
    n=$((n + 1))
    eval "$c"; sleep 1.2
    (unset M_LOG; m shot "K5-$name-$n" > /dev/null)
  done
  unset M_LOG
  echo "$name done"
}
D='m key Page_Down'; U='m key Page_Up'
variant pages "$D" "$D" "$D" "$D" "$U" "$U" "$U" "$U"
variant ends 'm key End' 'm key Home' 'm key End' "$U" 'm key Home' "$D"
CD='m key alt+Down'; CU='m key alt+Up'
variant tops "$CD" "$CD" "$CD" "$CD" "$CU" "$CU" "$CU" "$CU" "$CU"
DN='m key Down'; UP='m key Up'
variant lines "$CD" "$DN" "$DN" "$DN" "$DN" "$DN" "$DN" "$CU" "$UP" "$UP" "$UP" "$UP" "$UP" "$UP"
R='m key Return'
variant typing "$CD" "$R" "$R" "$R" "$R" "$R" "$R"
variant back "$CD" "$CD" 'm key Home' 'm type x' 'm key End' 'm type y' "$U" "$U" 'm key Left'
variant grey 'm click 621 480' 'm click 621 480' 'm click 621 480' 'm click 621 80' 'm click 621 80' 'm click 621 80'
variant arrows 'm click 621 574' 'm click 621 574' 'm click 621 574' 'm click 621 67' 'm click 621 67' 'm click 621 67'
variant thumb 'm drag 621 107 621 207' 'm drag 621 207 621 307' 'm drag 621 307 621 257'
variant middle 'm click 200 400' 'm type x' "$R" 'm type x' "$R" "$R" 'm key BackSpace' 'm key BackSpace'
W='m type " bravo charlie delta echo foxtrot"'
variant wrap 'm click 400 548' "$W" "$W" "$W" "$W" "$W" "$W"
variant backup 'm click 76 80' 'm key alt+Left' 'm key BackSpace' 'm key BackSpace' 'm type x'
variant downs 'm click 200 548' "$DN" "$DN" "$DN" "$DN" "$DN"
variant ups "$D" 'm click 200 100' "$UP" "$UP" "$UP" "$UP" "$UP"
variant flush "$CD" 'm type x' 'm type x'
variant flushr "$CD" 'm key Right' 'm key Right'
variant part 'm click 200 578' 'm type x' 'm type x'
variant partd 'm click 200 578' "$DN" "$DN"
variant parttop "$D" 'm click 200 61' 'm type x' "$UP"
variant outdown "$CD" "$CD" 'm key Home' "$DN"
variant outup "$CD" "$CD" 'm key End' "$UP"
variant outshift "$CD" "$CD" 'm key Home' 'm key shift+Down'
SD='m key shift+Down'
variant shiftd 'm click 200 548' "$SD" "$SD" "$SD" "$SD" "$SD"
variant shiftall "$CD" 'm key shift+alt+Down' 'm key shift+alt+Down'
variant all 'm key alt+a' 'm key Right'
variant undo 'm click 200 100' 'm type x' 'm key End' 'm key alt+z'
variant paste 'm drag 200 100 200 260' 'm key alt+c' 'm click 200 548' 'm key alt+v' 'm key alt+v'
variant cut "$CD" "$CD" 'm drag 200 200 200 100' 'm key alt+x'
AD='m click 621 574'; AU='m click 621 67'
variant cutb 'm click 200 564' "$AU" 'm type x'
variant cutt 'm click 200 68' "$AD" 'm type x'
variant whole 'm key Home' "$CD" 'm type x'
variant wholed 'm key Home' "$CD" "$CD"
variant tops2 'm click 200 564' "$DN" "$CD"
variant tops3 "$D" 'm click 200 100' "$UP" "$UP" "$UP" "$CU"
variant undostay 'm click 200 400' 'm type x' "$AD" "$AD" "$AD" 'm key alt+z' 'm key alt+z'
variant redo 'm click 200 100' 'm type x' 'm key alt+z' 'm key End' 'm key alt+z'
variant right 'm click 200 564' 'm key alt+Right' 'm key Right'
variant find 'm key alt+f; sleep 1; m type "ine 60"; m key Return; sleep 1' 'm key alt+w'
variant bold 'm click 200 100' 'm key shift+Down' 'm key End' 'm key alt+b'
G='m key alt+shift+g; sleep 1.5'
variant goto "$G; m type 3; m key Return" 'm type x' "$G; m type 2; m key Return" "$UP"
variant gotoself 'm click 200 400' "$G" 'm key Return' "$G" 'm key Return'
V='m menu 382 9 382 187'
variant gosel "$CD" "$CD" 'm key Home' "$V" 'm key End' "$V" 'm drag 200 400 200 100' "$AD" "$AD" "$V"
R4='m key Return Return Return Return'; X4='for i in 1 2 3 4; do m type x; m key Return; done'
variant fresh "$R4" "$R4" "$R4" "$R4" "$R4" "$R4" "$R4" "$R4" "$R4" "$R4"
variant words "$X4" "$X4" "$X4" "$X4" "$X4" "$X4" "$X4" "$X4" "$X4" "$X4"
variant short "$X4" "$CD" "$CD" 'm type y' "$CU" "$CU" "$CU" 'm type z'
"$H/wn" stop > /dev/null

#!/bin/bash
# F1: character formatting in the file format.
#
# Each variant is a new document holding "Alpha bravo charlie." where only "bravo" differs
# from the base: the format is switched on before typing the word and off after it. Each is
# saved as WriteNow and as RTF and copied out to $WRITETHEN_LAB/docs/F1/<variant>.{wn,rtf};
# a screenshot F1-<variant>.png shows the result. One boot for all variants: every variant
# starts from File > New. Give variant names as arguments to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/F1
m() { "$H/m" "$@"; }
style() { m menu 336 9 360 "$1"; sleep 0.3; }     # Style menu item at row y
font() { m menu 252 9 290 "$1"; sleep 0.3; }      # Font menu item at row y
size() { m menu 293 9 320 "$1"; sleep 0.3; }      # Size menu item at row y

ONLY=" $* "
variant() { # name, then the commands that switch the format on, then "--", then those that switch it off
  local name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  local on=() off=() seen=0
  for a in "$@"; do if [ "$a" = -- ]; then seen=1; elif [ $seen = 0 ]; then on+=("$a"); else off+=("$a"); fi; done
  m new
  m type 'Alpha '
  for c in "${on[@]}"; do eval "$c"; done
  m type 'bravo'
  for c in "${off[@]}"; do eval "$c"; done
  m type ' charlie.'; sleep 0.5
  m move 790 590; sleep 0.3; m shot "F1-$name" > /dev/null
  "$H/savedoc" "F1 $name" "$OUT/$name.wn" > /dev/null
  "$H/savedoc" "F1 $name r" "$OUT/$name.rtf" rtf > /dev/null
  m close
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close   # the untitled document WriteNow opens with: every variant starts from no window

variant plain
variant bold 'm key alt+b' -- 'm key alt+b'
variant italic 'm key alt+i' -- 'm key alt+i'
variant underline 'm key alt+u' -- 'm key alt+u'
variant outline 'style 91' -- 'style 91'
variant shadow 'style 107' -- 'style 107'
variant condense 'style 123' -- 'style 123'
variant extend 'style 139' -- 'style 139'
variant strike 'style 155' -- 'style 155'
variant bolditalic 'm key alt+b' 'm key alt+i' -- 'm key alt+t'
variant super 'm key alt+h' -- 'style 235'
variant sub 'm key alt+l' -- 'style 235'
variant times 'font 155' -- 'font 59'
variant courier 'font 43' -- 'font 59'
variant size24 'size 107' -- 'size 59'
variant size9 'size 27' -- 'size 59'
variant underdouble 'm submenu 336 9 380 75 450 91' -- 'm submenu 336 9 380 75 450 91'
variant underthick 'm submenu 336 9 380 75 450 107' -- 'm submenu 336 9 380 75 450 107'
variant undergray 'm submenu 336 9 380 75 450 123' -- 'm submenu 336 9 380 75 450 123'
variant undercharcoal 'm submenu 336 9 380 75 450 139' -- 'm submenu 336 9 380 75 450 139'
variant underdashed 'm submenu 336 9 380 75 450 155' -- 'm submenu 336 9 380 75 450 155'
variant underdotted 'm submenu 336 9 380 75 450 171' -- 'm submenu 336 9 380 75 450 171'
# The palette's cells are 9 pixels apart; these pick dark red ("Chili Pepper") and pure blue.
variant red 'm submenu 336 9 380 187 452 197' -- 'm submenu 336 9 380 187 434 188'
variant blue 'm submenu 336 9 380 187 461 251' -- 'm submenu 336 9 380 187 434 188'
variant twofonts 'font 155' -- 'font 43'
"$H/wn" stop > /dev/null

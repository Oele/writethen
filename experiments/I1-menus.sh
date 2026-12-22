#!/bin/bash
# I1: the menus of a fresh, empty untitled document.
#
# Holds every menu open (and every submenu) and takes a screenshot of it, I1-<menu>.png in the
# lab's shots folder. Nothing is chosen: the button is released over the menu title.
# Menu title positions are for an 800x600 screen.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness

"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
for m in "apple 22" "file 53" "edit 90" "format 139" "custom 200" "font 252" "size 293" "style 336" "view 381"; do
  set -- $m
  "$H/m" hold "$2" 9 "I1-$1"; sleep 0.5
done
"$H/m" hold 336 9 I1-sub-underline 380 75; sleep 0.5
"$H/m" hold 336 9 I1-sub-color 380 187; sleep 0.5
"$H/m" hold 200 9 I1-sub-parastyles 240 123; sleep 0.5
"$H/m" hold 200 9 I1-sub-charstyles 240 139; sleep 0.5
"$H/wn" stop

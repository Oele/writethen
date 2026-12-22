#!/bin/bash
# L3: line breaking at the margin. Each text was made (from the System's Geneva 12 widths) so
# that one question decides where its first line ends:
#
#   softfit  "in-com-pre-hen-si-ble" with soft hyphens: "incom" fits, "incom" plus a hyphen does
#            not. Does the hyphen drawn at a soft-hyphen break count?
#   exact    the last word of the first line ends exactly on the right margin (468 pixels).
#   exact1   the same, one pixel past it.
#   endash, emdash, slash, nbsp
#            "alpha", the character, "bravo": the text up to and including the character fits,
#            "bravo" does not. Can a line break after it?
#   spaces   six spaces after a word that fits; the spaces cross the margin.
#   tabword  three tabs to the default stops, then a word too long to fit after the 6" stop.
#   tabexact a word that ends exactly on the 1.5" stop, then a tab: to that stop or the next?
#            (Seen in the screenshot, not in the text.)
#
# Each variant is a new document in Geneva 12, saved as WriteNow and as "Text with line breaks"
# to $WRITETHEN_LAB/docs/L3/<variant>.{wn,txt}, with a screenshot. Give variant names as
# arguments to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/L3
m() { "$H/m" "$@"; }
# Types text in which {s} is a soft hyphen (Command-hyphen), {n} an en dash (Option-hyphen),
# {m} an em dash (Option-Shift-hyphen), {b} a non-breaking space (Option-space), {t} a tab.
tx() {
  local s=$1 piece
  while [ -n "$s" ]; do
    if [[ $s == \{?\}* ]]; then
      case ${s:1:1} in
        s) m key alt+minus;; n) m key super+minus;; m) m key super+shift+minus;;
        b) m key super+space;; t) m key Tab;;
      esac
      sleep 0.2; s=${s:3}
    else
      piece=${s%%\{*}
      m type "$piece"; s=${s:${#piece}}
    fi
  done
}

T_softfit='While to of quickly quickly us dozen over wizards pack quickly grab in{s}com{s}pre{s}hen{s}si{s}ble words follow here.'
T_exact='Nymph jovial no hex boxer my vex no black while wizards fox sphinx box on and more words follow here.'
T_exact1='Dozen lazy jumps to of vex at boxing we while over nymph bad in hazy with and more words follow here.'
T_endash='Boxer five jigs nymph jovial then black jovial on no the of vow alpha{n}bravo charlie delta echo.'
T_emdash='Fox brown vex my the nymph a it lazy quick on jump jugs be hazy to alpha{m}bravo charlie delta echo.'
T_slash='Brown we and to jump every sphinx hazy every jump jumps over alpha/bravo charlie delta echo.'
T_nbsp='Vow vow seven quick liquor be my to waltzing dozen vex the jigs alpha{b}bravo charlie delta echo.'
T_spaces='Hex my mountains boxer vow then then dog quartz no vex dozen hazy alpha      bravo charlie delta echo.'
T_tabword='Alpha{t}Bravo{t}Charlie{t}supercalifragilistic and more words follow.'
T_tabexact='witha{t}bravo{t}charlie.'

ONLY=" $* "
variant() {
  local name=$1 var=T_$1
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  tx "${!var}"
  sleep 0.5; m move 790 590; sleep 0.3; m shot "L3-$name" > /dev/null
  "$H/savedoc" "L3 $name" "$OUT/$name.wn" > /dev/null
  "$H/savedoc" "L3 $name t" "$OUT/$name.txt" textlb > /dev/null
  m close
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close   # the untitled document WriteNow opens with: every variant starts from no window
for v in softfit exact exact1 endash emdash slash nbsp spaces tabword tabexact; do variant $v; done
"$H/wn" stop > /dev/null

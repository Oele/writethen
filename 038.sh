export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
press front :: OK
wait 1
shot g1
type Rotterdam, 26 december 2026⏎⏎Beste mevrouw Van der Meulen-Coëlho,⏎⏎'s Ochtends drink ik altijd een café au lait. In de jaren '50 kostte dat nog geen € 1,00; nu wel "vier euro vijftig", zei hij. Dat is één van de redenen waarom ik je schrijf: hoe is 't met jou en Zoë? Mijn zoons hebben foto's gemaakt van 't huis, en 's avonds eten we vaak ragoût.⏎⏎
wait 1
shot g2
H

exit 0

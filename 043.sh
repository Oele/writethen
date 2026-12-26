export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
screen 1024 768
wait 1.5
wins
shot z0
key ctrl+end
type ⏎⏎Truus. En dan nog een regel die lang genoeg is om over de rand van het venster heen te lopen, want zo gaat dat met brieven.
wait 0.3
shot z1
key ctrl+=
wait 0.4
key ctrl+=
wait 0.5
shot z2
type ⏎Op honderdvijftig procent schrijf ik een volle regel, tot over de rand, en daarna nog een, zodat ik zie of het begin van de regel in beeld blijft terwijl ik typ.
wait 0.4
shot z3
key ctrl+=
wait 0.5
shot z4
type ⏎Op tweehonderd procent schrijf ik een volle regel,
wait 0.4
shot z5
type  tot over de rand, en daarna nog een, zodat ik zie of het begin van de regel in beeld blijft terwijl ik typ. En wat gebeurt er dan?
wait 0.4
shot z6
wins
H

exit 0

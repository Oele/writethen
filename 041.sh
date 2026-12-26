export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
dclick 357 368
wait 0.3
shot a1
key ctrl+b
wait 0.3
click 500 440
drag 429 368 512 368
wait 0.3
shot a2
press front :: Letterstijl
wait 0.3
press front :: Cursief
wait 0.5
shot a3
key ctrl+end enter enter
type Nog een regel, en dan de datum: 
press front :: Opmaak
wait 0.3
press front :: Datum/tijd*
wait 1
shot a4
tree 16 front
H

exit 0

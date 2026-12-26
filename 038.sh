export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
key enter
type Alt-code: 
altcode 0235
type  en dan verder
wait 0.4
shot a1
key alt
wait 0.2
key space
wait 0.6
shot a2
key esc
wait 0.2
key esc
key ctrl+end
press front :: Opmaak
wait 0.3
press front :: Nieuwe koptekst invoegen*
wait 1
type Brief van Truus, pagina 
press front :: Opmaak
wait 0.3
press front :: Paginanummer invoegen*
wait 0.6
shot n5
press front :: Terug naar de tekst*
wait 1
shot n6
key ctrl+f
wait 0.8
shot n7
type fiets⇥
wait 0.2
type auto
wait 0.3
shot n8
tree 14 front
H

exit 0

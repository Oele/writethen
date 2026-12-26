export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
run explorer.exe shell:AppsFolder\Microsoft.Windows.Explorer
wait 0.5
key win
wait 1.5
type WriteThen
wait 2
key enter
wait 5
shot d1
wins
type Beste Anna, dit moet bewaard worden.
wait 0.3
key alt+f4
wait 1.2
shot d2
tree 12 front
key esc
wait 0.8
type  Nog een zin.
wait 0.3
shot d3
key alt+f4
wait 1
key enter
wait 2
shot d4
wins
H

exit 0

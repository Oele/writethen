export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
ls -la /c/Users/truus/AppData/Local/WriteThen/unsaved; cat /c/Users/truus/AppData/Local/WriteThen/places.json; echo
ps 'Get-Process WriteThen | Stop-Process -Force'
sleep 2
t <<'H'
wins
key win
wait 2
type WriteThen
wait 2
key enter
wait 5
shot d1
wins
H
ls -la /c/Users/truus/AppData/Local/WriteThen/unsaved

exit 0

export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
ps 'Stop-ScheduledTask -TaskName hand -ErrorAction Ignore; Get-Process handw -ErrorAction Ignore | Stop-Process -Force'
powershell -ExecutionPolicy Bypass -File 'C:\look\hands.ps1' | grep -v '^$'
sleep 2
t <<'H'
key esc
wait 0.3
key esc
tofront Documenten
wait 0.5
drag 670 279 250 500
wait 2.5
shot d1
wins
tofront Brief aan
wait 0.5
key ctrl+end enter
type En dit voor Word.
key ctrl+shift+s
wait 2
key tab
key alt+down
wait 0.5
shot d2
type w
wait 0.4
shot d3
type o
key enter
wait 0.4
shot d4
key enter
wait 2
shot d5
wins
H
ls -la /c/Users/truus/Documents

exit 0

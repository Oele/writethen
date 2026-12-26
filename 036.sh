export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
ps 'Stop-ScheduledTask -TaskName hand -ErrorAction Ignore; Get-Process handw -ErrorAction Ignore | Stop-Process -Force'
cmd /c "start /machine arm64 /min /wait powershell -ExecutionPolicy Bypass -File C:\\look\\hands.ps1"
sleep 2
t <<'H'
tofront Naamloos 3
wait 0.4
click 500 520
key ctrl+a
wait 0.2
shot a0
type Beste mevrouw,
wait 0.3
shot a1
key alt
type nog iets
wait 0.8
shot a2
wins
tofront Naamloos 3
click 500 520
altcode 0235
type , en verder
wait 0.4
shot a3
key f10
wait 0.4
shot a4
key esc
wait 0.3
key alt+b
wait 0.4
shot a5
H

exit 0

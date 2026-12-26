export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
dclick 400 248
wait 4
wins
key ctrl+end
type  Lange weg.
key ctrl+s
wait 1.5
shot d1
key ctrl+w
wait 1.5
wins
key alt+f4
wait 0.5
tofront Documenten
wait 0.4
key alt+f4
wait 0.5
wins
H
ls -la "/c/Users/truus/OneDrive - Vereniging Vrienden van het Oude Raadhuis/Documenten/Correspondentie met de gemeente en de provincie/Jaargang 2026 – tweede halfjaar/Brieven aan burgemeester en wethouders over het onderhoud van de toren"
find /c/Users/truus/AppData -iname '*writethen*' 2>/dev/null | head -20; ls -laR /c/Users/truus/AppData/Roaming/WriteThen | head -40; cat /c/Users/truus/AppData/Roaming/WriteThen/*.json 2>/dev/null | head -c 1500

exit 0

export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
dclick 670 307
wait 4
shot d1
wins
key ctrl+s
wait 2
shot d2
key esc
wait 1
key ctrl+w
wait 1
H
mkdir -p '/c/Users/truus/OneDrive - Vereniging Vrienden van het Oude Raadhuis/Documenten/Correspondentie met de gemeente en de provincie/Jaargang 2026 – tweede halfjaar/Brieven aan burgemeester en wethouders over het onderhoud van de toren'
icacls 'C:\Users\truus\OneDrive - Vereniging Vrienden van het Oude Raadhuis' /grant 'truus:(OI)(CI)F' /T | tail -1
D='/c/Users/truus/OneDrive - Vereniging Vrienden van het Oude Raadhuis/Documenten/Correspondentie met de gemeente en de provincie/Jaargang 2026 – tweede halfjaar/Brieven aan burgemeester en wethouders over het onderhoud van de toren'
cp '/c/Users/truus/Documents/Brief aan Zoë, café.wn' "$D/"; echo ${#D}
t <<'H'
run explorer.exe "C:\Users\truus\OneDrive - Vereniging Vrienden van het Oude Raadhuis\Documenten\Correspondentie met de gemeente en de provincie\Jaargang 2026 – tweede halfjaar\Brieven aan burgemeester en wethouders over het onderhoud van de toren"
wait 4
shot d3
wins
H

exit 0

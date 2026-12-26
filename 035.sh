export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
ps 'Get-Process msedge,SystemPropertiesPerformance -ErrorAction Ignore | Stop-Process -Force'
t <<'H'
tofront Naamloos 3
key ctrl+a
type Beste mevrouw,⏎⏎Dit gaat over de fiets van mijn vader. Hij reed er elke dag mee naar de fabriek.
wait 0.3
press front :: Opmaak
wait 0.3
press front :: Nieuwe voetnoot invoegen*
wait 1
shot n1
type Hij werkte daar van 1948 tot 1975.
wait 0.4
shot n2
key esc
wait 0.6
shot n3
type  Dat was in de jaren zestig heel gewoon.
wait 0.3
press front :: Opmaak
wait 0.3
press front :: Nieuwe koptekst invoegen*
wait 1
shot n4
type Brief van Truus, pagina 
press front :: Opmaak
wait 0.3
press front :: Paginanummer invoegen*
wait 0.6
shot n5
press front :: Terug naar de tekst*
wait 1
shot n6
H

exit 0

export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
mkdir -p /c/b; cat > /c/b/build.sh <<'B'
cd /c/b; git clone -q --depth 1 -b look/win-src https://github.com/Oele/writethen src && cd src
which rustup cargo; rustup toolchain install stable --profile minimal --target wasm32-unknown-unknown && rustup default stable
bash web/build.sh > /dev/null && cargo build --release --locked -p writethen-desktop
echo "BUILD $?"; ls -la target/release/writethen.exe
B
(nohup bash /c/b/build.sh > /c/b/build.log 2>&1 &) ; sleep 5; cat /c/b/build.log
t <<'H'
tofront Naamloos 4
press front :: Uiterlijk en werking*
wait 0.4
press front :: Klassiek*
wait 0.5
key ctrl+a
wait 0.2
press front :: Letterstijl
wait 0.4
press front :: Vet
wait 0.4
press front :: Stijlen
wait 0.6
shot b1
key esc
press front :: Bestand
wait 0.6
shot b2
key esc
press front :: Beeld
wait 0.6
shot b3
key esc
H

exit 0

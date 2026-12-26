export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
cat > /d/build.sh <<'B'
cd /d; git clone -q --depth 1 -b look/win-src https://github.com/Oele/writethen src && cd src
rustup toolchain install stable --profile minimal --target wasm32-unknown-unknown && rustup default stable
bash web/build.sh > /dev/null && cargo build --release --locked -p writethen-desktop
echo "BUILD $?"; ls -la target/release/writethen.exe
B
(nohup bash /d/build.sh > /d/build.log 2>&1 &) ; sleep 5; cat /d/build.log; ls /d

exit 0

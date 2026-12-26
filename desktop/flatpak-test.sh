#!/bin/bash
# Tries WriteThen.flatpak out on a screen that nobody sees: `desktop/flatpak-test.sh [FILE]`. First the
# self-test, inside; then from outside what the desktop does for a program that sees no files itself:
# its dialogs, and files that are opened from elsewhere. It needs what desktop/test.sh needs, flatpak,
# fuse3, xdg-desktop-portal-gtk and scrot, and an account that nobody is logged in to with a desktop.
# The file is installed in target/desktop/flatpak-installation, with GNOME's runtime from Flathub, or
# in the folder that FLATPAK_USER_DIR names.
set -euo pipefail
ID=org.writethen.WriteThen
if [ "${1:-}" != --selftest ]; then
  cd "$(dirname "$0")/.."
  FILE=$(realpath "${1:-target/desktop/WriteThen.flatpak}")
  export FLATPAK_USER_DIR=${FLATPAK_USER_DIR:-$PWD/target/desktop/flatpak-installation}
  install() {
    flatpak uninstall --user --noninteractive $ID > /dev/null 2>&1 || true
    timeout 400 flatpak install --user --noninteractive --bundle "$FILE"
  }
  # Once more if Flathub does not answer.
  install || install
  # A Flatpak finds the files that it is given in this folder and in no other.
  WRITETHEN_RUNTIME=/run/user/$UID exec bash desktop/test.sh desktop/flatpak-test.sh target/desktop/selftest-flatpak
fi

FOLDER=$2
ROOT=$PWD
# The self-test's tools are the computer's, with the libraries they have there.
tools=$HOME/tools
mkdir -p "$FOLDER" "$tools"
cat > "$tools/xdotool" << 'END'
#!/bin/sh
exec /run/host/usr/lib64/ld-linux-x86-64.so.2 --library-path /run/host/usr/lib/x86_64-linux-gnu "/run/host/usr/bin/${0##*/}" "$@"
END
chmod +x "$tools/xdotool"
for tool in grim pdfinfo pdftoppm pdftotext; do cp "$tools/xdotool" "$tools/$tool"; done
flatpak run --die-with-parent --filesystem=host-os:ro --filesystem="$FOLDER:create" --filesystem="$tools" \
  --env=PATH="/app/bin:/usr/bin:$tools" $ID --selftest "$FOLDER"

unset GTK_USE_PORTAL
wrong=0
expect() { # WHAT COMMAND…: whether it comes true before long
  local what=$1; shift
  for _ in $(seq 100); do "$@" > /dev/null 2>&1 && { echo "ok    $what"; return; }; sleep 0.2; done
  echo "WRONG $what"; wrong=$((wrong + 1)); scrot "$FOLDER/wrong-$wrong.png" || true
}
key() { xdotool key --delay 40 "$@"; }
click() { xdotool mousemove --window "$(xdotool getactivewindow)" "$@" click 1; }
write() { xdotool type --delay 30 -- "$1"; }
differ() { ! cmp -s "$@"; }
front() { [[ $(xdotool getactivewindow getwindowname) = "$1" ]]; }
# Fills in the name in a dialog of the desktop.
answer() {
  expect "the desktop's dialog: $1" front "$1"
  sleep 1; key ctrl+a; write "$2"; sleep 0.5; key Return
}
mkdir -p "$XDG_CONFIG_HOME/xdg-desktop-portal" "$HOME/letters"
printf '[preferred]\ndefault=gtk\n' > "$XDG_CONFIG_HOME/xdg-desktop-portal/portals.conf"
cd "$HOME/letters"
flatpak run --die-with-parent $ID &
expect "a window" front "Untitled – WriteThen"
# At its first start it asks which look one wants: the one that is chosen there.
sleep 3; scrot "$FOLDER/first-look.png"; key Return
sleep 1; write "From the sandbox."; key ctrl+s
answer "Save As" "$PWD/one.wn"
expect "saved" grep -aq "From the sandbox" one.wn
expect "the window has its name" front "one.wn – WriteThen"
write " More."; key ctrl+s
expect "saved in the same file" grep -aq "sandbox. More" one.wn
sleep 1; click 22 16; sleep 1; scrot "$FOLDER/menu.png"; click 60 196
answer "Save As" "$PWD/two.rtf"
expect "RTF, by the name" grep -aq '^{\\rtf1' two.rtf
expect "the document keeps its name" front "one.wn – WriteThen"
sleep 1; click 22 16; sleep 1; click 60 196
answer "Save As" "$PWD/two.docx"
expect "Word, by the name" grep -aq '^PK' two.docx
expect "it goes on in that one" front "two.docx – WriteThen"
cp two.docx first.docx
write " Even more."; key ctrl+s
expect "where it is saved from then on" differ first.docx two.docx
rm first.docx
cp one.wn "three é.wn"
flatpak run --file-forwarding $ID @@ "three é.wn" @@
expect "a file opened from elsewhere" front "three é.wn – WriteThen"
sleep 2; write "And more. "; key ctrl+s
expect "saved there" grep -aq "And more" "three é.wn"
key ctrl+o
expect "the desktop's dialog: Open" front Open
sleep 1; key ctrl+l; sleep 0.5
answer Open "$PWD/two.docx"
expect "it is open already" front "two.docx – WriteThen"
sleep 1; key ctrl+o
expect "the desktop's dialog: Open" front Open
sleep 1; key ctrl+l; sleep 0.5
answer Open "$PWD/one.wn"
expect "the first file, which nobody has open any more" front "one.wn – WriteThen"
sleep 1; key ctrl+p
expect "the desktop's dialog: Print" front "Print Web Page"
sleep 2; click 100 135; sleep 1; key Return
# The dialog proposes the folder that the desktop's helper was started in.
expect "printed to a file" grep -aq "%%EOF" "$ROOT/output.pdf"
pdftotext "$ROOT/output.pdf" "$FOLDER/printed.txt"
expect "with its text" grep -q "From the sandbox. More" "$FOLDER/printed.txt"
mv "$ROOT/output.pdf" "$FOLDER/printed.pdf"
expect "the window is back" front "one.wn – WriteThen"
write "Not saved. "
unsaved=$HOME/.var/app/$ID/.local/state/writethen/unsaved
# The copy itself, and not the file beside it that is to take its name.
expect "a copy of what is not saved" grep -aqr --include="*.wn" "Not saved" "$unsaved"
gone() { [ -z "$(flatpak ps --columns=application)" ]; }
flatpak kill $ID
expect "the program is gone" gone
ls -laR "$unsaved" > "$FOLDER/unsaved.txt"
flatpak run --die-with-parent $ID &
expect "it comes back after a crash, not saved yet" front "• one.wn – WriteThen"
sleep 2; scrot "$FOLDER/back.png"; key Return; sleep 1; key ctrl+s
expect "and is saved in its file" grep -aq "Not saved" one.wn
expect "nothing is left beside the files" test "$(ls | tr '\n' ' ')" = "one.wn three é.wn two.docx two.rtf "
flatpak kill $ID
[ $wrong = 0 ] || { ls -la; echo "$wrong wrong"; exit 1; }
echo "all right, with the desktop's dialogs too"

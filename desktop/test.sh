#!/bin/bash
# Tries the program out on a screen that nobody sees: `desktop/test.sh [PROGRAM [FOLDER]]`. It is
# worked with the mouse and the keyboard, and leaves pictures and files in the folder. It needs Xvfb,
# a window manager (openbox or xfwm4), xdotool, xprop (x11-utils), setxkbmap (x11-xkb-utils), pdfinfo and
# pdftoppm (poppler-utils) and dbus-run-session.
# WRITETHEN_DISPLAY names a display that is there already, in place of one for the occasion.
set -euo pipefail
cd "$(dirname "$0")/.."
PROGRAM=$(realpath "${1:-target/release/writethen}")
mkdir -p target/desktop
FOLDER=$(realpath -m "${2:-target/desktop/selftest}")
HOME_=$(mktemp -d target/desktop/home.XXXXXX)
stop() {
  # The desktop's helpers may have mounted something there, and go a moment later than the program.
  fusermount3 -u "$HOME_/run/doc" 2> /dev/null || true
  [ -z "${server:-}" ] || kill "$server" 2> /dev/null || true
  rm -rf "$HOME_" 2> /dev/null || { sleep 1; rm -rf "$HOME_"; }
}
trap stop EXIT
if [ -z "${WRITETHEN_DISPLAY:-}" ]; then
  Xvfb -displayfd 3 -screen 0 1280x1100x24 -nolisten tcp 3> "$HOME_/display" 2> /dev/null &
  server=$!
  for _ in $(seq 100); do [ -s "$HOME_/display" ] && break; sleep 0.1; done
  WRITETHEN_DISPLAY=:$(cat "$HOME_/display")
fi
for manager in openbox xfwm4; do command -v $manager > /dev/null && break; done
# Nothing of whoever runs this is read or changed.
mkdir -m 700 "$HOME_/run"
home=$(realpath "$HOME_")
status=0
env -u WAYLAND_DISPLAY WRITETHEN_DEBUGGER="${WRITETHEN_DEBUGGER:-}" DISPLAY="$WRITETHEN_DISPLAY" GDK_BACKEND=x11 GDK_SCALE="${GDK_SCALE:-1}" GSETTINGS_BACKEND=memory \
  GIO_USE_VFS=local GTK_USE_PORTAL=0 NO_AT_BRIDGE=1 LC_ALL=C.UTF-8 HOME="$home" XDG_CONFIG_HOME="$home/config" XDG_DATA_HOME="$home/data" \
  XDG_CACHE_HOME="$home/cache" XDG_STATE_HOME="$home/state" XDG_RUNTIME_DIR="$home/run" \
  dbus-run-session -- bash -c '"$1" > /dev/null 2>&1 & manager=$!; status=0
    for _ in $(seq 100); do xprop -root _NET_SUPPORTING_WM_CHECK | grep -q "window id" && break; sleep 0.1; done
    # A keyboard with an é. The screen forgets it when nothing is on it, so not before the window manager.
    setxkbmap us -variant altgr-intl
    timeout --kill-after=10 "${WRITETHEN_PATIENCE:-400}" $WRITETHEN_DEBUGGER "$2" --selftest "$3" || status=$?; kill $manager; exit $status' \
  test "$manager" "$PROGRAM" "$FOLDER" 2> "$home/errors" || status=$?
[ $status = 0 ] || grep -v 'dbus-daemon\|portal\|^$' "$home/errors" || true
exit $status

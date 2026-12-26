#!/bin/bash
# Tries the program out on a screen that nobody sees: `desktop/test.sh [PROGRAM [FOLDER]]`. It is
# worked with the mouse and the keyboard, and leaves pictures and files in the folder. It needs Xvfb,
# a window manager (openbox or xfwm4), xdotool, xprop (x11-utils), setxkbmap (x11-xkb-utils), pdfinfo,
# pdftoppm and pdftotext (poppler-utils) and dbus-run-session.
# WRITETHEN_DISPLAY names a display that is there already, in place of one for the occasion.
# WRITETHEN_WAYLAND=1 tries it under Wayland, in place of X11: that needs labwc (0.9), which has a
# window of its own on that screen, xwininfo (x11-utils) and grim.
# WRITETHEN_RUNTIME names the folder for sockets, in place of a new one.
set -euo pipefail
cd "$(dirname "$0")/.."
PROGRAM=$(realpath "${1:-target/release/writethen}")
mkdir -p target/desktop
FOLDER=$(realpath -m "${2:-target/desktop/selftest}")
HOME_=$(mktemp -d target/desktop/home.XXXXXX)
# With a short name, as the name of a socket in it may have 107 letters.
RUN=${WRITETHEN_RUNTIME:-$(mktemp -d)}
stop() {
  # The desktop's helpers may have mounted something there, and go a moment later than the program.
  fusermount3 -u "$RUN/doc" 2> /dev/null || true
  [ -z "${server:-}" ] || kill "$server" 2> /dev/null || true
  [ -z "${WRITETHEN_RUNTIME:-}" ] || RUN=
  rm -rf "$HOME_" ${RUN:+"$RUN"} 2> /dev/null || { sleep 1; rm -rf "$HOME_" ${RUN:+"$RUN"}; }
}
trap stop EXIT
if [ -z "${WRITETHEN_DISPLAY:-}" ]; then
  # It says its number once it is ready, which a busy computer may take its time for, or never comes to.
  for _ in 1 2 3; do
    Xvfb -displayfd 3 -screen 0 1280x1100x24 -nolisten tcp 3> "$HOME_/display" 2> "$HOME_/screen" &
    server=$!
    for _ in $(seq 200); do [ ! -s "$HOME_/display" ] || break 2; sleep 0.1; done
    kill "$server" 2> /dev/null || true
  done
  [ -s "$HOME_/display" ] || { echo "no screen:"; cat "$HOME_/screen"; exit 1; } >&2
  WRITETHEN_DISPLAY=:$(cat "$HOME_/display")
fi
for manager in openbox xfwm4; do command -v $manager > /dev/null && break; done
[ -z "${WRITETHEN_WAYLAND:-}" ] || manager=labwc
# Nothing of whoever runs this is read or changed.
home=$(realpath "$HOME_")
# A program does not learn where Wayland has its windows, so all of them are in the corner here.
mkdir -p "$home/config/labwc"
cat > "$home/config/labwc/rc.xml" << END
<labwc_config><windowRules><windowRule identifier="*">
  <action name="SetDecorations" decorations="none" forceSSD="yes"/><action name="MoveTo" x="0" y="0"/>
</windowRule></windowRules></labwc_config>
END
# On such a screen xfwm4 takes F6 and F10 for its own Alt+F6 and Alt+F10, so it has no keys here.
mkdir -p "$home/config/xfce4/xfconf/xfce-perchannel-xml"
cat > "$home/config/xfce4/xfconf/xfce-perchannel-xml/xfce4-keyboard-shortcuts.xml" << END
<?xml version="1.0" encoding="UTF-8"?>
<channel name="xfce4-keyboard-shortcuts" version="1.0"><property name="xfwm4" type="empty">
  <property name="custom" type="empty"><property name="override" type="bool" value="true"/></property>
</property></channel>
END
# The program runs on a copy of WebKitGTK, which it can replace while it runs, as an update of the computer does.
# A Flatpak brings its own.
mkdir "$home/engine"
engine=$(ldd "$PROGRAM" 2> /dev/null | awk '/libwebkit2gtk-/ { print $3 }') || true
[ -z "$engine" ] || cp -L "$engine" "$home/engine"
status=0
env -u WAYLAND_DISPLAY WRITETHEN_DEBUGGER="${WRITETHEN_DEBUGGER:-}" LD_LIBRARY_PATH="$home/engine${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
  DISPLAY="$WRITETHEN_DISPLAY" GDK_BACKEND=x11 GDK_SCALE="${GDK_SCALE:-1}" GSETTINGS_BACKEND=memory \
  GIO_USE_VFS=local GTK_USE_PORTAL=0 NO_AT_BRIDGE=1 LC_ALL=C.UTF-8 HOME="$home" XDG_CONFIG_HOME="$home/config" XDG_DATA_HOME="$home/data" \
  XDG_CACHE_HOME="$home/cache" XDG_STATE_HOME="$home/state" XDG_RUNTIME_DIR="$RUN" \
  WLR_BACKENDS=x11 WLR_RENDERER=pixman XKB_DEFAULT_LAYOUT=us XKB_DEFAULT_VARIANT=altgr-intl \
  dbus-run-session -- bash -c '"$1" > /dev/null 2>&1 & manager=$!; status=0
    ready() {
      case $1 in
        labwc) xwininfo -root -tree | grep -q " 1024x768+" && [ -S "$XDG_RUNTIME_DIR/wayland-0" ] ;;
        *) xprop -root _NET_SUPPORTING_WM_CHECK | grep -q "window id" ;;
      esac
    }
    for _ in $(seq 100); do ready "$1" && break; sleep 0.1; done
    # A keyboard with an é. The screen forgets it when nothing is on it, so not before the window manager.
    setxkbmap us -variant altgr-intl
    if [ "$1" = labwc ]; then
      screen=$(xwininfo -root -tree | sed -n "s/^ *\(0x[0-9a-f]*\) .* 1024x768+.*/\1/p")
      xdotool windowmove "$screen" 0 0 windowsize "$screen" 1280 1100 windowfocus "$screen"
      export GDK_BACKEND=wayland WAYLAND_DISPLAY=wayland-0
    fi
    timeout --kill-after=10 "${WRITETHEN_PATIENCE:-400}" $WRITETHEN_DEBUGGER "$2" --selftest "$3" || status=$?; kill $manager; exit $status' \
  test "$manager" "$PROGRAM" "$FOLDER" 2> "$home/errors" || status=$?
[ $status = 0 ] || grep -v 'dbus-daemon\|portal\|^$' "$home/errors" || true
exit $status

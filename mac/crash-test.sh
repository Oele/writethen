#!/bin/bash
# Tries out on a Mac that what was not saved comes back, and that what was given up does not. It starts the
# application of mac/build.sh time and again. Each time that writes in two documents or looks what there is
# (CrashTest.swift), and is ended in another way: by kill -9, by SIGTERM, by its user, by another program, by
# the event of a logout, and as macOS does it when it does not ask. All of it is done twice: as macOS is by
# itself, and with "Close windows when quitting an application" off, when macOS opens the windows of the last
# time too.
# It is a copy with an identifier of its own, so that the documents, windows and settings of whoever runs
# this stay as they are. target/mac/crash gets log.txt and pictures of the whole screen.
set -uo pipefail
cd "$(dirname "$0")/.."
OUT=$PWD/target/mac/crash
COPY=$PWD/target/mac/crash-test/WriteThen.app
ID=org.writethen.WriteThen.CrashTest
LOG=$OUT/log.txt
PID=
SHOWN=0

# What was started has ended.
ended() { ! kill -0 "$PID" 2> /dev/null; }
ready() { [ -e "$OUT/ready" ] || ended; }

wrong() {
  echo "WRONG $STEP: $*" >> "$LOG"
  screencapture -x "$OUT/$ROUND-$STEP-wrong.png"
}

# Clicks a button in the save panel in which macOS asks about a new document (`press button Delete`), or chooses
# a format in WriteThen's menu there (`press format Text`), as its user does: another process draws that panel, and
# the application itself cannot reach its buttons. Whoever runs this may have to allow it.
press() {
  osascript - "$PID" "$@" >> "$LOG" 2>&1 << 'END'
on run {pid, sought, wanted}
  with timeout of 20 seconds
    tell application "System Events"
      set seen to ""
      set pulledDown to false
      repeat with one in (get windows of (first process whose unix id is (pid as integer)))
        repeat with panel in (get sheets of (contents of one))
          -- In a variable first: it cannot be gone through as it is.
          set parts to entire contents of (contents of panel)
          repeat with part in parts
            try
              if sought is "button" and role of part is "AXButton" then
                if name of part is wanted then
                  click part
                  return "      System Events has clicked " & wanted
                end if
                set seen to seen & " " & (name of part)
              else if sought is "format" and role of part is "AXPopUpButton" then
                set seen to seen & " " & (value of part)
                if value of part starts with "WriteThen" then
                  set formats to contents of part
                  click formats
                  set pulledDown to true
                  delay 0.5
                  click menu item wanted of menu 1 of formats
                  return "      System Events has chosen " & wanted
                end if
              end if
            on error problem
              if pulledDown then
                -- Escape, or the menu would hold everything up.
                key code 53
                return "      System Events cannot choose " & wanted & ": " & problem
              end if
            end try
          end repeat
        end repeat
      end repeat
      return "      System Events sees no " & wanted & ", but:" & seen
    end tell
  end timeout
end run
END
}

# Keys, as from the keyboard: `strike hold e` for a second and a half, `strike type 2`, or `strike code 124 36` by
# their numbers.
strike() {
  osascript - "$PID" "$@" >> "$LOG" 2>&1 << 'END'
on run arguments
  set pid to (item 1 of arguments) as integer
  set way to item 2 of arguments
  set those to items 3 thru -1 of arguments
  with timeout of 10 seconds
    tell application "System Events"
      set frontmost of (first process whose unix id is pid) to true
      repeat with one in those
        set sign to contents of one
        if way is "hold" then
          key down sign
          delay 1.5
          key up sign
        else if way is "type" then
          keystroke sign
        else
          key code (sign as integer)
          delay 0.2
        end if
      end repeat
    end tell
  end timeout
end run
END
}

# Waits until a command succeeds, that many seconds at most, and does what the application asks for meanwhile:
# a picture, something in a save panel, or keys.
within() {
  local limit=$((SECONDS + $1))
  shift
  until "$@"; do
    [ "$SECONDS" -lt "$limit" ] || return 1
    if [ -s "$OUT/look" ]; then
      screencapture -x "$OUT/$ROUND-$(cat "$OUT/look").png"
      rm -f "$OUT/look"
    fi
    if [ -e "$OUT/press" ]; then
      read -r sought wanted < "$OUT/press"
      case $sought in
        hold | type | code) strike "$sought" $wanted ;;
        *) press "$sought" "$wanted" ;;
      esac
      rm -f "$OUT/press"
    fi
    sleep 0.1
  done
}

# Starts the application for a step, and waits until it is ready to be ended.
begin() {
  STEP=$1
  PID=
  rm -f "$OUT/pid" "$OUT/ready" "$OUT/look" "$OUT/press" "$OUT/left"
  # As the Finder does: started by a shell it would not be a program like any other for macOS.
  open -n "$COPY" --args --selftest-crash "$STEP" --folder "$OUT"
  if ! within 60 test -s "$OUT/pid"; then
    wrong "it does not start"
    return 1
  fi
  PID=$(cat "$OUT/pid")
  if ! within 120 ready; then
    wrong "it does not get ready"
  elif [ ! -e "$OUT/ready" ]; then
    wrong "it ended before it was ready"
    return 1
  fi
}

# Waits until it has ended, and shows what it had to say. If it was not killed it has to leave by itself: a crash
# looks the same from here.
end() {
  if [ -n "$PID" ] && ! within 90 ended; then
    wrong "it did not end"
    kill -9 "$PID"
    within 10 ended
  elif [ "${1:-}" != killed ] && [ ! -e "$OUT/left" ]; then
    wrong "it has crashed"
  fi
  PID=
  tail -n +$((SHOWN + 1)) "$LOG"
  SHOWN=$(($(wc -l < "$LOG")))
}

finish() {
  [ -z "$PID" ] || ended || kill -9 "$PID"
  kill $(jobs -pr) 2> /dev/null
  /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -u "$COPY"
  defaults delete "$ID" 2> /dev/null
  rm -rf "$HOME/Library/Saved Application State/$ID.savedState" "$(dirname "$COPY")"
}

rm -rf "$OUT"
mkdir -p "$OUT" "$(dirname "$COPY")"
: > "$LOG"
: > "$OUT/start"
trap finish EXIT
{ ditto target/mac/WriteThen.app "$COPY" &&
  plutil -replace CFBundleIdentifier -string "$ID" "$COPY/Contents/Info.plist" &&
  codesign --force --sign - "$COPY"; } || exit 1

for ROUND in closed kept; do
  echo "== windows $ROUND" >> "$LOG"
  rm -rf "$OUT/unsaved" "$OUT/saved.wn"
  defaults write "$ID" ApplePressAndHoldEnabled -bool true
  defaults write "$ID" NSQuitAlwaysKeepsWindows -bool "$([ "$ROUND" = kept ] && echo true || echo false)"
  # Two changed documents: both are back after a kill, and one of them, not saved then either, once more.
  begin write && kill -KILL "$PID"
  end killed
  begin back && kill -TERM "$PID"
  end killed
  begin close
  end
  # Given up when it quits, all at once and one by one.
  begin discard
  end
  begin review
  end
  # Asked whether to keep a document, its user saves a copy in another format. Whether windows are opened again
  # does not matter for that, and once is enough.
  if [ "$ROUND" = closed ]; then
    begin copy
    end
    # Not about what is kept, but here is who can hold a key: the list of its accents, and one of them chosen.
    begin accents
    end
  fi
  # Asked to by another program, as the Dock does it.
  if begin quit; then
    osascript -l JavaScript -e "ObjC.import('AppKit')" \
      -e "\$.NSRunningApplication.runningApplicationWithProcessIdentifier($PID).terminate" >> "$LOG" 2>&1 &
  fi
  end
  # Whether or not macOS asks at a logout: nothing is lost unless it was given up.
  for step in logout after-logout unasked after-unasked; do
    [ $step = after-logout ] || rm -f "$OUT/asked"
    begin $step
    end
  done
  # What cannot be read, as after a disk that lost it, leaves an empty window as at any start.
  mkdir -p "$OUT/unsaved"
  echo '{"format": 1, "name": "Lost"}' > "$OUT/unsaved/lost.json"
  head -c 1000 /dev/zero > "$OUT/unsaved/lost.wn"
  begin unreadable
  end
  begin nothing
  end
  # Whoever has never chosen a look is asked for it, but first told what came back.
  if [ "$ROUND" = closed ]; then
    begin write && kill -KILL "$PID"
    end killed
    begin first-look
    end
    # A document of Word goes on in its own file.
    cp core/tests/files/edited.docx "$OUT/letter.docx"
    begin write-word && kill -KILL "$PID"
    end killed
    begin back-word
    end
  fi
done
echo "in $SECONDS seconds"
! grep "^WRONG" "$LOG" > "$OUT/wrong.txt" && echo "all right" && exit
# macOS writes down after a while where it was that a program crashed.
sleep 10
find "$HOME/Library/Logs/DiagnosticReports" -name "WriteThen*" -newer "$OUT/start" -exec cp {} "$OUT/" \;
echo "$(wc -l < "$OUT/wrong.txt") wrong:"
cat "$OUT/wrong.txt"
exit 1

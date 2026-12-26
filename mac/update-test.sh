#!/bin/bash
# Tries out on a Mac how an older version of the application of mac/build.sh becomes a newer one (Updates.swift), as its
# user sees it: System Events reads the windows and presses the buttons, and whoever runs this may have to allow that.
# Both versions are copies with an identifier, a key and a list of versions of their own, which a server on this Mac
# gives, so nothing here comes from the network or stays. All of it is in Dutch, on a Mac that is not. It takes Node and
# the document that the self-test left. target/mac/update gets log.txt and pictures of the whole screen.
set -uo pipefail
cd "$(dirname "$0")/.."
OUT=$PWD/target/mac/update
PLACE=$PWD/target/mac/update-test
ID=org.writethen.WriteThen.UpdateTest
PORT=38417
LOG=$OUT/log.txt
UNSAVED="$HOME/Library/Application Support/WriteThen/Unsaved"
PID=
SERVER=

say() { echo "$*" | tee -a "$LOG"; }
wrong() {
  say "WRONG $STEP: $*"
  screencapture -x "$OUT/$STEP-wrong.png"
  say "      it shows: $(shown)"
}
picture() { screencapture -x "$OUT/$STEP-$1.png"; }

# What the application's windows say, and which of them has the keyboard.
shown() {
  osascript - "$PID" 2>&1 << 'END'
on run {pid}
  set said to ""
  tell application "System Events" to tell (first process whose unix id is (pid as integer))
    repeat with one in (get windows)
      set said to said & "[" & (name of one) & "]"
      set parts to entire contents of one
      repeat with part in parts
        try
          if role of part is "AXStaticText" then set said to said & " " & (value of part)
          if role of part is "AXButton" and name of part is not missing value then set said to said & " (" & (name of part) & ")"
        end try
      end repeat
    end repeat
  end tell
  return said
end run
END
}

# Presses a button in one of its windows or sheets, or chooses an item of the menu WriteThen.
press() {
  osascript - "$PID" "$@" >> "$LOG" 2>&1 << 'END'
on run {pid, sought, wanted}
  tell application "System Events" to tell (first process whose unix id is (pid as integer))
    set frontmost to true
    if sought is "menu" then
      click menu item wanted of menu 1 of menu bar item 2 of menu bar 1
      return "      chose " & wanted
    end if
    repeat with one in (get windows)
      set parts to entire contents of one
      repeat with part in parts
        try
          if role of part is "AXButton" and name of part is wanted then
            click part
            return "      pressed " & wanted
          end if
        end try
      end repeat
    end repeat
  end tell
  return "      no button " & wanted
end run
END
}

keys() { osascript -e "tell application \"System Events\" to keystroke \"$1\"" >> "$LOG" 2>&1; }

# Waits until a command succeeds, that many seconds at most.
within() {
  local limit=$((SECONDS + $1))
  shift
  until "$@"; do
    [ "$SECONDS" -lt "$limit" ] || return 1
    sleep 0.3
  done
}
says() { shown | grep -qF "$1"; }
is_silent() { ! says "$1"; }
says_nothing() { is_silent versie && ! ended; }
# What it told the server: that it is WriteThen, and what every request has.
only_the_name() {
  node -e '
    const own = { "user-agent": "WriteThen", "accept-language": "*" }, usual = ["host", "connection", "accept", "accept-encoding"];
    const told = require("node:fs").readFileSync(process.argv[1], "utf8").trim().split("\n").map((line) => JSON.parse(line.slice(line.indexOf("{"))));
    const more = told.flatMap(Object.entries).filter(([name, value]) => own[name] !== value && !usual.includes(name));
    console.log(`      ${told.length} requests, and more than was to be told: ${JSON.stringify(more)}`);
    process.exit(more.length || !told.length ? 1 : 0);' "$OUT/server.txt" >> "$LOG"
}
ended() { ! kill -0 "$PID" 2> /dev/null; }
asked_for() { grep -q "^GET $1" "$OUT/server.txt"; }
lists() { grep -c "^GET /appcast.xml" "$OUT/server.txt"; }
asked_since() { [ "$(lists)" -gt "$1" ]; }
version() { plutil -extract CFBundleVersion raw "$APP/Contents/Info.plist"; }
running() { PID=$(pgrep -f "${1:-$APP}/Contents/MacOS/WriteThen" | tail -1); [ -n "$PID" ]; }
runs_anew() { local old=$PID; running && [ "$PID" != "$old" ] || { PID=$old; return 1; }; }
goes_on() { [ "$(version) $(pgrep -f "$APP/Contents/MacOS/WriteThen")" = "1000 $PID" ]; }
expect() { local what=$1; shift; if "$@"; then say "ok    $what"; else wrong "$what"; fi; }

# A copy of the application with that number, in a folder of its own.
make() {
  mkdir -p "$PLACE/$2"
  ditto target/mac/WriteThen.app "$PLACE/$2/WriteThen.app"
  local plist=$PLACE/$2/WriteThen.app/Contents/Info.plist
  plutil -replace CFBundleIdentifier -string "$ID" "$plist"
  plutil -replace CFBundleVersion -string "$1" "$plist"
  plutil -replace SUFeedURL -string "http://127.0.0.1:$PORT/appcast.xml" "$plist"
  plutil -replace SUPublicEDKey -string "$PUBLIC" "$plist"
  plutil -replace NSAppTransportSecurity -json '{"NSAllowsArbitraryLoads": true}' "$plist"
  codesign --force --preserve-metadata=entitlements,flags,runtime --sign - "$PLACE/$2/WriteThen.app"
}

# Starts the old version for a step, as somebody who has used it before: it looks for a new one right away.
begin() {
  STEP=$1
  say "-- $STEP"
  APP=$PLACE/run/WriteThen.app
  rm -rf "$PLACE/run"
  ditto "$PLACE/old" "$PLACE/run"
  defaults delete "$ID" 2> /dev/null
  defaults write "$ID" LookChosen -bool true
  defaults write "$ID" AppleLanguages -array nl
  [ -z "${2:-}" ] || xattr -w com.apple.quarantine "$2" "$APP"
  start "${3:-}"
}
start() {
  open -n "$APP"
  within 60 running "${1:-$APP}" || wrong "it does not start"
}

end() {
  [ -z "$PID" ] || ended || kill -9 "$PID"
  within 10 ended
  PID=
}

# The list of versions, with the zip of the new one signed by a key.
release() {
  UPDATE_KEY=$1 node mac/appcast.mjs "$PLACE/site/new.zip" "http://127.0.0.1:$PORT/new.zip" docs/new.md > "$PLACE/site/appcast.xml"
}

finish() {
  end
  [ -z "$SERVER" ] || kill "$SERVER"
  /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -u "$PLACE/run/WriteThen.app"
  defaults delete "$ID" 2> /dev/null
  rm -rf "$HOME/Library/Saved Application State/$ID.savedState" "$HOME/Library/Caches/$ID" "$HOME/Library/HTTPStorages/$ID" "$PLACE"
}

# These copies would open what a WriteThen in use here has not saved.
if [ -n "$(ls "$UNSAVED" 2> /dev/null)" ]; then echo "there are unsaved documents in $UNSAVED" >&2; exit 2; fi
rm -rf "$OUT" "$PLACE"
mkdir -p "$OUT" "$PLACE/site"
: > "$LOG"
: > "$OUT/server.txt"
trap finish EXIT
# A key that is gone when this ends: the secret half, and the public one.
read -r SECRET PUBLIC < <(node -e '
  const key = require("node:crypto").generateKeyPairSync("ed25519").privateKey.export({ format: "jwk" });
  console.log([key.d, key.x].map((half) => Buffer.from(half, "base64url").toString("base64")).join(" "));')
cp target/mac/selftest/letter.wn "$PLACE/brief.wn" && cp "$PLACE/brief.wn" "$PLACE/lijst.wn" || exit 2
make 1000 old
make 1001 new
ditto -c -k --keepParent "$PLACE/new/WriteThen.app" "$PLACE/site/new.zip"
# The server writes down what it is asked for, with all that it is told of who asks.
cat > "$PLACE/server.js" << 'END'
const fs = require("node:fs");
const [folder, log, port] = process.argv.slice(2);
require("node:http").createServer((request, answer) => {
  fs.appendFileSync(log, `${request.method} ${request.url} ${JSON.stringify(request.headers)}\n`);
  const file = folder + request.url;
  if (!fs.existsSync(file)) return answer.writeHead(404).end("not here");
  answer.writeHead(200, { "Content-Length": fs.statSync(file).size, "Set-Cookie": "who=you; Max-Age=9999" }).end(fs.readFileSync(file));
}).listen(port, "127.0.0.1");
END
FOUND="Er is een nieuwe versie van WriteThen."

begin no-network
sleep 8
expect "without a network it says nothing" says_nothing
end

node "$PLACE/server.js" "$PLACE/site" "$OUT/server.txt" "$PORT" &
SERVER=$!

begin no-list
expect "it looks by itself" within 30 asked_for /appcast.xml
sleep 5
expect "and says nothing when there is no list" says_nothing
end

# The same file with a signature of nobody, as from somebody who can only change what is on the server.
release "$SECRET"
sed -i '' "s|edSignature=\"[^\"]*\"|edSignature=\"$(head -c 64 /dev/urandom | base64 | tr -d '\n')\"|" "$PLACE/site/appcast.xml"
begin wrong-signature
expect "it shows the new version" within 30 says "$FOUND"
press button "Installeer en start opnieuw"
expect "which is refused" within 60 says "De nieuwe versie kon niet worden geïnstalleerd."
picture 1-refused
press button OK
sleep 3
expect "and stays what it is" goes_on
end

release "$SECRET"
begin at-once
expect "it shows the new version" within 30 says "$FOUND"
picture 1-found
press button "Installeer en start opnieuw"
expect "with nothing to save it starts again" within 60 runs_anew
expect "as the new version" [ "$(version)" = 1001 ]
sleep 5
expect "and nothing more to say" says_nothing
picture 2-restarted
end

begin asking
expect "it shows the new version" within 30 says "$FOUND"
news=$(sed -n '/^## Nederlands$/,$ { /^- / { s///p; q; }; }' docs/new.md)
expect "and what is new" says "• ${news:?nothing is in docs/new.md}"
picture 1-found
keys "Een brief"
sleep 1
expect "it makes room for who types" is_silent "$FOUND"
picture 2-typed
press menu "Zoek naar nieuwe versie…"
expect "the menu brings it back" within 10 says "$FOUND"
picture 3-asked
press button "Installeer en start opnieuw"
expect "what is not saved is asked about" within 60 says "(Verwijder)"
picture 4-unsaved
press button Annuleer
sleep 3
picture 5-cancelled
expect "cancelled, it goes on as it was" goes_on
# With two documents that are saved, to see them come back.
open -a "$APP" "$PLACE/lijst.wn"
expect "a document opens" within 20 says "[lijst"
open -a "$APP" "$PLACE/brief.wn"
expect "and another in front of it" within 20 says "[brief.wn] brief.wn[lijst.wn]"
press menu "Zoek naar nieuwe versie…"
expect "the menu says that it is ready" within 10 says "De nieuwe versie van WriteThen staat klaar."
picture 6-ready
press button "Start nu opnieuw"
expect "it asks once more" within 20 says "(Verwijder)"
picture 7-unsaved
press button Verwijder
expect "it starts again" within 60 runs_anew
expect "as the new version" [ "$(version)" = 1001 ]
expect "with the documents that were open, as they stood" within 30 says "[brief.wn] brief.wn[lijst.wn]"
expect "and no empty one beside them" is_silent "[Naamloos]"
picture 8-restarted
codesign --verify --strict --deep --verbose=2 "$APP" >> "$LOG" 2>&1
expect "its signature is whole" [ $? = 0 ]
end

# Cancelled once and quit later, it does what it is told, and is the new version the next time.
begin later
expect "it shows the new version" within 30 says "$FOUND"
keys "Een brief"
press menu "Zoek naar nieuwe versie…"
expect "the menu brings it back" within 10 says "$FOUND"
press button "Installeer en start opnieuw"
expect "it asks" within 60 says "(Verwijder)"
press button Annuleer
sleep 2
press menu "Stop WriteThen"
expect "it asks when it quits" within 20 says "(Verwijder)"
press button Verwijder
expect "it quits" within 30 ended
sleep 8
expect "and stays away" [ -z "$(pgrep -f "$APP/Contents/MacOS/WriteThen")" ]
expect "the new version is in its place" [ "$(version)" = 1001 ]

# Later is a week from now, and not tomorrow again.
begin put-off
expect "it shows the new version" within 30 says "$FOUND"
press button Later
end
before=$(lists)
defaults delete "$ID" SULastCheckTime
start
expect "it looks once more" within 30 asked_since "$before"
sleep 5
expect "and says nothing of what was put off" is_silent "$FOUND"
press menu "Zoek naar nieuwe versie…"
expect "but whoever looks for it is told" within 20 says "$FOUND"
press button Later
end
defaults delete "$ID" SULastCheckTime
defaults write "$ID" UpdateLater -dict 1001 -date "$(date -v-8d "+%Y-%m-%d %H:%M:%S %z")"
start
expect "after a week it comes by itself" within 30 says "$FOUND"
end

# As its user has it who opened it in Downloads, and answered macOS that it may: macOS runs it from a place of its own,
# where nothing can be changed.
MOVED="AppTranslocation/[^ ]*/WriteThen.app"
begin from-downloads "00c1;$(printf %x "$(date +%s)");Safari;$(uuidgen)" "$MOVED"
expect "it shows the new version" within 30 says "$FOUND"
expect "and what to do for it" says "sleep het in de Finder naar Apps en open het daar."
picture 1-found
press button OK
sleep 1
press menu "Zoek naar nieuwe versie…"
expect "whoever looks for it is told that too" within 20 says "WriteThen staat nog niet in de map Apps."
picture 2-asked
press button OK
end
expect "nothing of the user was sent" only_the_name

say "in $SECONDS seconds"
! grep "^WRONG" "$LOG" > "$OUT/wrong.txt" && say "all right" && exit
echo "$(wc -l < "$OUT/wrong.txt") wrong:"
cat "$OUT/wrong.txt"
exit 1

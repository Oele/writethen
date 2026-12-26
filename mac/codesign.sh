#!/bin/bash
# Signs an application of build.sh with Apple's hardened runtime: `mac/codesign.sh APP --sign WHO`, with more options
# for codesign if there are any. From the inside out, as Sparkle asks: first its two programs, then the framework that
# they are in, and the application last.
set -euo pipefail
APP=$1
shift
SPARKLE=$APP/Contents/Frameworks/Sparkle.framework
for part in "$SPARKLE/Versions/B/Autoupdate" "$SPARKLE/Versions/B/Updater.app" "$SPARKLE"; do
  codesign --force --options runtime "$@" "$part"
done
# The hardened runtime opens libraries of the same maker only, and a signature without a name (-) has no maker.
if [ "$*" = "--sign -" ]; then set -- "$@" --entitlements "$(dirname "$0")/unnamed.entitlements"; fi
codesign --force --options runtime "$@" "$APP"

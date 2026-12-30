#!/bin/bash
# Tests the web page in a browser: `web/test.sh` all of web/tests, `web/test.sh merge ruler` two of
# them. It needs Node 22 or later, Chrome, or the program WRITETHEN_BROWSER names, and the package
# playwright-core: where Node finds it, or in the folder WRITETHEN_PLAYWRIGHT names. The program may be
# Playwright's own WebKit, which is close to Safari: `cli.js install webkit` in that folder fetches it, and
# its pw_run.sh is the program. Its Firefox needs a screen, or `xvfb-run -a -s "-screen 0 2700x1600x24"`.
# With WRITETHEN_LAB it also opens a document that WriteNow saved.
# web/tests/safari.mjs tries the page out in Safari itself, on a Mac.
set -euo pipefail
cd "$(dirname "$0")/.."
bash web/build.sh > /dev/null
tests=()
for name in "$@"; do tests+=("web/tests/$name.test.mjs"); done
[ $# -gt 0 ] || tests=(web/tests/*.test.mjs)
# Two lists of 30,000 numbers that should be equal and are not take tens of gigabytes, as Node looks for the least
# difference. So that only the tests suffer from it, they get 8 between them where systemd can see to that.
# Without the user's bus Chrome does not leave for a scope of its own.
limit=(systemd-run --user --scope --quiet -p MemoryMax=8G -p MemorySwapMax=0 env DBUS_SESSION_BUS_ADDRESS=disabled:)
"${limit[@]}" true 2> /dev/null || limit=()
# Firefox draws nothing in a window that is behind another.
case ${WRITETHEN_BROWSER:-} in *firefox*) many=1 ;; *) many=4 ;; esac
exec "${limit[@]}" node --test --test-reporter=spec --test-concurrency=$many --test-timeout=180000 "${tests[@]}"

#!/bin/bash
# Tests the web page in a browser: `web/test.sh` all of web/tests, `web/test.sh merge ruler` two of
# them. It needs Node 22 or later, Chrome, or the program WRITETHEN_BROWSER names, and the package
# playwright-core: where Node finds it, or in the folder WRITETHEN_PLAYWRIGHT names. With WRITETHEN_LAB
# it also opens a document that WriteNow saved.
set -euo pipefail
cd "$(dirname "$0")/.."
bash web/build.sh > /dev/null
tests=()
for name in "$@"; do tests+=("web/tests/$name.test.mjs"); done
[ $# -gt 0 ] || tests=(web/tests/*.test.mjs)
exec node --test --test-reporter=spec --test-concurrency=4 --test-timeout=180000 "${tests[@]}"

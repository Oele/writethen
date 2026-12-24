#!/bin/bash
# Makes the guide's pictures and its table of keys anew, from WriteThen as it is now: all of them, or
# the pictures it is given the names of, `docs/guide/pictures.sh ruler table`. It needs what web/test.sh
# does. The fonts are those of the computer it runs on: DejaVu and Liberation, on the one that made them.
set -euo pipefail
cd "$(dirname "$0")/../.."
bash web/build.sh > /dev/null
WRITETHEN_PICTURES="$*" node --test --test-reporter=dot docs/guide/pictures.mjs

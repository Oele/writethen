#!/bin/bash
# Installs packages for a job: `packages.sh NAME…`, on a runner or in a container. A mirror sometimes does not
# answer, and apt-get then waits until the job's limit. So fetching has a limit of five minutes, and is tried
# once more after it. Unpacking has none, for half of it would be worse.
set -euo pipefail
apt=(timeout -k 10 150 apt-get -o Acquire::Retries=3 -o Acquire::http::Timeout=20 -y --no-install-recommends)
root=()
[ "$(id -u)" = 0 ] || root=(sudo)
fetch() { "${root[@]}" "${apt[@]}" update && "${root[@]}" "${apt[@]}" install --download-only "$@"; }
fetch "$@" || fetch "$@"
"${root[@]}" apt-get install -y --no-install-recommends "$@"

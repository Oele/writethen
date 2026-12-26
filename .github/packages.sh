#!/bin/bash
# Installs packages for a job: `packages.sh NAME…`, on a runner or in a container. A mirror sometimes does not
# answer, and apt-get then waits until the job's limit; or it is slow. So fetching is cut off and tried again: what
# has come in stays, and the next try goes on from there. Unpacking is never cut off, for half of it would be worse.
set -euo pipefail
root=()
[ "$(id -u)" = 0 ] || root=(sudo)
fetch() {
  for try in 1 2 3 4 5 6; do
    # On GitHub's runners the first of these is a mirror nearby. When that is the slow one, Ubuntu's own does it.
    if [ "$try" = 3 ] && [ -f /etc/apt/apt-mirrors.txt ]; then "${root[@]}" sed -i /azure/d /etc/apt/apt-mirrors.txt; fi
    if "${root[@]}" timeout -k 10 150 apt-get -o Acquire::Retries=3 -o Acquire::http::Timeout=20 "$@"; then
      return
    fi
  done
  return 1
}
fetch update
fetch install -y --no-install-recommends --download-only "$@"
"${root[@]}" apt-get install -y --no-install-recommends "$@"

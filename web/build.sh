#!/bin/bash
# Builds the web page into target/web: the core as WebAssembly beside the files in page/.
set -euo pipefail
cd "$(dirname "$0")/.."
# Without the names of the functions, which are 6 of every 100 bytes sent over the network: only the browser's console
# shows them, where the core has stopped. To see them there: CARGO_PROFILE_RELEASE_STRIP=none web/build.sh.
CARGO_PROFILE_RELEASE_STRIP="${CARGO_PROFILE_RELEASE_STRIP:-symbols}" \
  cargo build --release --target wasm32-unknown-unknown -p writethen-web
mkdir -p target/web
cp web/page/* target/wasm32-unknown-unknown/release/writethen_web.wasm target/web/
cp mac/icon.svg font/classic.ttf core/LICENSE-UNICODE target/web/
mkdir -p target/web/words
cp words/english.txt words/dutch.txt words/COPYRIGHT target/web/words/
rm -rf target/web/guide
bash docs/guide/build.sh target/web/guide
# What About WriteThen… says of the version.
commit=$(git describe --always --dirty --exclude '*' 2> /dev/null || true)
date=$(git log -1 --format=%cs 2> /dev/null || date +%F)
echo "export const VERSION = { commit: \"$commit\", date: \"$date\" };" > target/web/version.js
# What the page keeps for when there is no network (worker.js). The Dutch words are kept once they were needed.
(cd target/web && find . -type f ! -name 'files.json*' ! -name worker.js ! -name dutch.txt | sort | sed 's|^\./\(.*\)$|"\1"|' | paste -sd, - | sed 's/.*/[&]/' > files.json.new && mv files.json.new files.json)
echo "target/web: serve it over HTTP, for example with python3 -m http.server -d target/web"

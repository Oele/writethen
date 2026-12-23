#!/bin/bash
# Builds the Rust core and the Swift package. On a Mac it makes target/mac/WriteThen.app; on
# Linux it builds the part that needs no AppKit. `build.sh test` runs the package's tests too.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT=$PWD
cargo build --release -p writethen-ffi
# A folder with the static library alone: the linker takes a dynamic one beside it first.
mkdir -p target/shell
cp target/release/libwritethen_ffi.a target/shell/
swift_() { swift "$@" --package-path mac --scratch-path target/swift -Xlinker "-L$ROOT/target/shell"; }
if [ "${1:-}" = test ]; then swift_ test; fi
[ "$(uname)" = Darwin ] || { swift_ build; exit; }
swift_ build -c release
APP=target/mac/WriteThen.app/Contents
mkdir -p $APP/MacOS $APP/Resources
cp target/swift/release/WriteThen $APP/MacOS/WriteThen
cp mac/Info.plist $APP/Info.plist
cp words/english.txt words/COPYRIGHT mac/WriteThen.icns $APP/Resources/
codesign --force --sign - target/mac/WriteThen.app
echo "target/mac/WriteThen.app"

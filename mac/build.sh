#!/bin/bash
# Builds the Rust core and the Swift package. On a Mac it makes target/mac/WriteThen.app; on
# Linux it builds the part that needs no AppKit. `build.sh test` runs the package's tests too.
# With UNIVERSAL=1 the application runs on both Intel and Apple processors (this needs the Rust
# targets x86_64-apple-darwin and aarch64-apple-darwin); BUILD=n is its build number.
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT=$PWD
cargo build --release -p writethen-ffi
# A folder with the static library alone: the linker takes a dynamic one beside it first.
mkdir -p target/shell
cp target/release/libwritethen_ffi.a target/shell/
swift_() { swift "$@" --package-path mac --scratch-path "$SCRATCH" -Xlinker "-L$ROOT/target/shell"; }
SCRATCH=target/swift
if [ "${1:-}" = test ]; then swift_ test; fi
[ "$(uname)" = Darwin ] || { swift_ build; exit; }
ARCHS=()
if [ "${UNIVERSAL:-}" = 1 ]; then
  LIBS=()
  for cpu in x86_64 aarch64; do
    cargo build --release -p writethen-ffi --target $cpu-apple-darwin
    LIBS+=("target/$cpu-apple-darwin/release/libwritethen_ffi.a")
  done
  lipo -create "${LIBS[@]}" -output target/shell/libwritethen_ffi.a
  ARCHS=(--arch x86_64 --arch arm64)
  SCRATCH=target/swift-universal
fi
swift_ build -c release ${ARCHS[@]+"${ARCHS[@]}"}
BUILT=$(swift_ build -c release ${ARCHS[@]+"${ARCHS[@]}"} --show-bin-path)
APP=target/mac/WriteThen.app/Contents
mkdir -p $APP/MacOS $APP/Resources
cp "$BUILT/WriteThen" $APP/MacOS/WriteThen
cp mac/Info.plist $APP/Info.plist
if [ -n "${BUILD:-}" ]; then plutil -replace CFBundleVersion -string "$BUILD" $APP/Info.plist; fi
cp words/english.txt words/dutch.txt words/COPYRIGHT font/classic.ttf mac/WriteThen.icns core/LICENSE-UNICODE mac/LICENSE-SPARKLE web/page/look-*.png $APP/Resources/
# These and the guide's below in place of the page's, where a Mac has other names for the menus.
cp mac/looks/look-*.png $APP/Resources/
cp -R mac/*.lproj $APP/Resources/
rm -rf target/mac/WriteThen.app/Contents/Resources/guide
bash docs/guide/build.sh $APP/Resources/guide
cp -R mac/guide/. $APP/Resources/guide/
# Sparkle, without what is for programs in Apple's sandbox alone (its documentation says that this can go) and what is
# for compiling.
rm -rf $APP/Frameworks
mkdir $APP/Frameworks
ditto "$BUILT/Sparkle.framework" $APP/Frameworks/Sparkle.framework
for part in XPCServices Headers PrivateHeaders Modules; do
  rm -rf $APP/Frameworks/Sparkle.framework/$part $APP/Frameworks/Sparkle.framework/Versions/B/$part
done
# With Apple's hardened runtime, as in what is published (mac/sign.sh), so that every test is a test of that too.
bash mac/codesign.sh target/mac/WriteThen.app --sign -
echo "target/mac/WriteThen.app"

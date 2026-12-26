#!/bin/bash
# Builds the application for Windows and what to hand out, in target/desktop:
#   WriteThen-windows-x64.zip        the program, one file that runs from any folder, and the licences
#   WriteThen-windows-x64-setup.exe  installs the same for one user, without an administrator
#   WriteThen-windows-x64.msix       the same for Microsoft's Store (docs/store.md); Windows installs no unsigned one
# It runs in the bash that comes with Git for Windows, and needs Rust with Microsoft's C++ tools and the Windows SDK,
# Python 3 and Inno Setup 6. BUILD=n is its build number. Nothing is signed.
set -euo pipefail
cd "$(dirname "$0")/../.."
bash web/build.sh > /dev/null
WRITETHEN_VERSION="0.1${BUILD:+, build $BUILD}" cargo build --release --locked -p writethen-desktop

NAME=WriteThen-windows-x64
TREE=target/desktop/windows
rm -rf $TREE target/desktop/$NAME*
mkdir -p $TREE
cp target/release/writethen.exe $TREE/WriteThen.exe
# Not every computer has Microsoft's C++ libraries.
if grep -aiE 'vcruntime[0-9]+\.dll|msvcp[0-9]+\.dll|api-ms-win-crt' $TREE/WriteThen.exe > /dev/null; then
  echo "the program needs libraries that are not in it" >&2
  exit 1
fi
python desktop/package/copyright.py windows > $TREE/Licenses.txt
python -m zipfile -c target/desktop/$NAME.zip $TREE/WriteThen.exe $TREE/Licenses.txt
"${ISCC:-/c/Program Files (x86)/Inno Setup 6/ISCC.exe}" //Q "//DVersion=0.1.${BUILD:-0}" \
  "//DFrom=$(cygpath -aw $TREE)" "//DTo=$NAME-setup" "//O$(cygpath -aw target/desktop)" desktop/windows/writethen.iss
powershell -ExecutionPolicy Bypass -File desktop/windows/store/pack.ps1 $TREE target/desktop/$NAME.msix ${BUILD:-0}
ls -l target/desktop/$NAME*

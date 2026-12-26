#!/bin/bash
# Makes target/desktop/WriteThen.flatpak, one file for every distribution that has Flatpak, of the
# program that is in the package: `desktop/flatpak.sh [PACKAGE]`. It needs flatpak, dpkg-deb and what
# reads SVG for GTK (librsvg2-common), as flatpak looks at the icon, and nothing from the network; who
# installs the file gets GNOME's runtime from Flathub with it.
set -euo pipefail
cd "$(dirname "$0")/.."
ID=org.writethen.WriteThen
DEB=${1:-target/desktop/WriteThen-amd64.deb}
RUNTIME=50
OUT=target/desktop
APP=$OUT/flatpak
mkdir -p $OUT
rm -rf $APP $OUT/flatpak-package $OUT/flatpak-repository
dpkg-deb -x "$DEB" $OUT/flatpak-package
mkdir -p $APP/var
cp -r $OUT/flatpak-package/usr $APP/files
# apt's, which Flatpak has no use for. Where new versions of this file come from is for source.sh to add: with an
# address it has to be signed, and a build that is newer than the last release would be told so at every update.
rm -r $APP/files/share/keyrings $APP/files/share/writethen
# As `flatpak build-init` has it, which would need the runtime's SDK for no more than its name.
cat > $APP/metadata << END
[Application]
name=$ID
runtime=org.gnome.Platform/x86_64/$RUNTIME
sdk=org.gnome.Sdk/x86_64/$RUNTIME
END
# The desktop shows it, and that is all: no network, and no file but those the user chooses.
flatpak build-finish $APP --command=writethen --socket=wayland --socket=fallback-x11 --share=ipc
flatpak build-export --disable-sandbox $OUT/flatpak-repository $APP stable > /dev/null
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo \
  $OUT/flatpak-repository $OUT/WriteThen.flatpak $ID stable
echo $OUT/WriteThen.flatpak

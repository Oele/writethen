#!/bin/bash
# Builds the application for Linux and its package, target/desktop/WriteThen-ARCHITECTURE.deb. It needs
# the -dev packages of GTK 3 and WebKitGTK 4.1 (libwebkit2gtk-4.1-dev), Python 3 and dpkg-dev; the
# package runs where the system is as new as the one it is built on. BUILD=n is its build number.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION=0.1${BUILD:+.$BUILD}
bash web/build.sh > /dev/null
WRITETHEN_VERSION="0.1${BUILD:+, build $BUILD}" cargo build --release --locked -p writethen-desktop

ID=org.writethen.WriteThen
MAINTAINER="WriteThen contributors <Oele@users.noreply.github.com>"
PACKAGE=desktop/package
ARCHITECTURE=$(dpkg --print-architecture)
TREE=target/desktop/package
rm -rf $TREE
umask 022
put() { install -D -m "$1" "$2" "$TREE/$3"; }
put 755 target/release/writethen usr/bin/writethen
strip --strip-unneeded $TREE/usr/bin/writethen
put 644 $PACKAGE/$ID.desktop usr/share/applications/$ID.desktop
put 644 $PACKAGE/$ID.xml usr/share/mime/packages/$ID.xml
put 644 $PACKAGE/$ID.metainfo.xml usr/share/metainfo/$ID.metainfo.xml
put 644 mac/icon.svg usr/share/icons/hicolor/scalable/apps/$ID.svg
python3 $PACKAGE/copyright.py > target/desktop/copyright
put 644 target/desktop/copyright usr/share/doc/writethen/copyright
commit=$(git rev-parse --short HEAD 2> /dev/null || echo unknown)
date=$(git log -1 --format=%cD 2> /dev/null || date -R)
printf 'writethen (%s) stable; urgency=low\n\n  * Built from commit %s.\n\n -- %s  %s\n' "$VERSION" "$commit" "$MAINTAINER" "$date" |
  gzip -9n > target/desktop/changelog.gz
put 644 target/desktop/changelog.gz usr/share/doc/writethen/changelog.gz
# Where new versions come from (source.sh), and whose signature they have.
put 644 $PACKAGE/writethen.sources usr/share/writethen/writethen.sources
put 644 $PACKAGE/writethen-archive-keyring.pgp usr/share/keyrings/writethen-archive-keyring.pgp
put 755 $PACKAGE/postinst DEBIAN/postinst
put 755 $PACKAGE/prerm DEBIAN/prerm

# Which packages have the libraries it was linked with, and since which version.
mkdir -p target/desktop/depends/debian
printf 'Source: writethen\n\nPackage: writethen\nArchitecture: any\n' > target/desktop/depends/debian/control
DEPENDS=$(cd target/desktop/depends && dpkg-shlibdeps -O "$OLDPWD/$TREE/usr/bin/writethen" | sed -n 's/^shlibs:Depends=//p')
[ -n "$DEPENDS" ]
cat > $TREE/DEBIAN/control <<END
Package: writethen
Version: $VERSION
Architecture: $ARCHITECTURE
Maintainer: $MAINTAINER
Installed-Size: $(du -sk $TREE/usr | cut -f1)
Depends: $DEPENDS
Recommends: fonts-dejavu-core, fonts-liberation
Section: editors
Priority: optional
Homepage: https://github.com/Oele/writethen
Description: word processor that aims to behave like WriteNow
 WriteThen is an open-source re-creation of WriteNow, a word processor for the
 Macintosh. It opens and saves documents of WriteNow and Word, RTF and text,
 and looks modern or as it did then.
END
# With xz, which every dpkg reads.
DEB=target/desktop/WriteThen-$ARCHITECTURE.deb
dpkg-deb --root-owner-group -Zxz --build $TREE $DEB > /dev/null
echo $DEB

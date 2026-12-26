#!/bin/bash
# Makes the folder that stands at https://oele.github.io/writethen/linux/, from which Linux gets new versions of
# WriteThen: `desktop/source.sh DEB FLATPAK OUT`, of the two files as they were published. SOURCE_KEY has the secret
# key, armored and without a passphrase. It needs dpkg, flatpak, gnupg and ostree, and nothing from the network.
#
# OUT gets a source for apt in apt/, one for Flatpak in flatpak/, WriteThen.flatpakref and WriteThen.flatpakrepo, which
# lead there, and WriteThen.flatpak, which unlike the one it is made of knows where new ones come from. All of it has
# this one version, and no memory of others: apt and Flatpak go from any older version to the one that is there. They
# never go back, so a version that has to be withdrawn is followed by a newer one, made as the last good one was.
# The address and the key are those that the package itself has.
set -euo pipefail
umask 022
[ $# = 3 ] || { echo "usage: desktop/source.sh DEB FLATPAK OUT" >&2; exit 2; }
KEY=${SOURCE_KEY:?has to be the secret key}
unset SOURCE_KEY
DEB=$(realpath "$1")
FLATPAK=$(realpath "$2")
OUT=$(realpath -m "$3")
ID=org.writethen.WriteThen
[ ! -e "$OUT" ] || { echo "$OUT is there already" >&2; exit 1; }

work=$(mktemp -d)
export GNUPGHOME=$work/keys
trap 'gpgconf --kill all || true; rm -rf "$work"' EXIT
mkdir -m 700 "$GNUPGHOME"
printf '%s\n' "$KEY" | gpg --batch --quiet --import
unset KEY
signer=$(gpg --batch --list-secret-keys --with-colons | awk -F: '/^fpr/ { print $10; exit }')
sign() { gpg --batch --quiet --local-user "$signer" --digest-algo SHA512 "$@"; }

mkdir "$work/package"
dpkg-deb -x "$DEB" "$work/package"
address=$(sed -n 's|^URIs: \(.*\)/apt$|\1|p' "$work/package/usr/share/writethen/writethen.sources")
trusted=$work/package/usr/share/keyrings/writethen-archive-keyring.pgp
[ -n "$address" ]

# For apt. The index has a name of its own with every version (by-hash), so that a new Release never meets an old index
# that is still on its way through the network; the same goes for the package.
apt=$OUT/apt/dists/stable
index=main/binary-amd64
version=$(dpkg-deb -f "$DEB" Version)
package=pool/writethen_${version}_amd64.deb
install -D -m 644 "$DEB" "$OUT/apt/$package"
mkdir -p "$apt/$index/by-hash/SHA256"
{
  dpkg-deb -f "$DEB"
  echo "Filename: $package"
  echo "Size: $(stat -c %s "$DEB")"
  echo "SHA256: $(sha256sum < "$DEB" | cut -d' ' -f1)"
} > "$apt/$index/Packages"
hash=$(sha256sum < "$apt/$index/Packages" | cut -d' ' -f1)
cp "$apt/$index/Packages" "$apt/$index/by-hash/SHA256/$hash"
# Without Valid-Until: nobody knows when the next version comes.
cat > "$apt/Release" << END
Origin: WriteThen
Label: WriteThen
Suite: stable
Codename: stable
Date: $(date -Ru)
Architectures: amd64
Components: main
Description: WriteThen $version
Acquire-By-Hash: yes
SHA256:
 $hash $(stat -c %s "$apt/$index/Packages") $index/Packages
END
sign --clearsign --output "$apt/InRelease" "$apt/Release"
sign --armor --detach-sign --output "$apt/Release.gpg" "$apt/Release"
# Whoever has this package has to be able to check the next one.
gpg --batch --no-default-keyring --keyring "$trusted" --verify "$apt/InRelease" 2> "$work/said" ||
  { cat "$work/said" >&2; echo "the key in the package is not that of SOURCE_KEY" >&2; exit 1; }

# For Flatpak: the very same commit, signed.
repository=$OUT/flatpak
ostree init --repo="$repository" --mode=archive
signed=(--gpg-sign="$signer" --gpg-homedir="$GNUPGHOME")
flatpak build-import-bundle "${signed[@]}" "$repository" "$FLATPAK" > /dev/null
flatpak build-update-repo "${signed[@]}" --title=WriteThen --default-branch=stable "$repository" > /dev/null
rm -f "$repository/.lock"
flathub=https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak build-bundle --repo-url="$address/flatpak" --runtime-repo=$flathub --gpg-keys="$trusted" \
  "$repository" "$OUT/WriteThen.flatpak" $ID stable
about="Title=WriteThen
Comment=A word processor that aims to behave like WriteNow
Comment[nl]=Een tekstverwerker die zich zo veel mogelijk gedraagt als WriteNow
Homepage=https://writethen.org
Url=$address/flatpak
GPGKey=$(base64 -w 0 "$trusted")"
printf '[Flatpak Ref]\nName=%s\nBranch=stable\nIsRuntime=false\nSuggestRemoteName=writethen\nRuntimeRepo=%s\n%s\n' \
  $ID $flathub "$about" > "$OUT/WriteThen.flatpakref"
printf '[Flatpak Repo]\nDefaultBranch=stable\n%s\n' "$about" > "$OUT/WriteThen.flatpakrepo"
echo "$OUT: WriteThen $version"

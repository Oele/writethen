#!/bin/bash
# Tries out how new versions come to Linux: `desktop/source-test.sh DEB`. Of that package it makes some of other
# versions, with a key and an address for the occasion, puts them on a web server as they stand on ours (source.sh),
# and has apt and Flatpak find them. It needs what source.sh and flatpak.sh need and python3. It installs and removes
# writethen, so it is for a container or for a computer of GitHub's.
# The program is not started.
set -euo pipefail
cd "$(dirname "$0")/.."
DEB=$(realpath "$1")
ID=org.writethen.WriteThen
KEYRING=usr/share/keyrings/writethen-archive-keyring.pgp
SOURCE=/etc/apt/sources.list.d/writethen.sources
root=()
[ "$(id -u)" = 0 ] || root=(sudo)
work=$(mktemp -d)
chmod 755 "$work"
trap 'kill "$server" 2> /dev/null || true; "${root[@]}" rm -rf "$work"' EXIT
mkdir -p "$work/pages/writethen"
python3 -u -m http.server -b 127.0.0.1 -d "$work/pages" 0 > "$work/server" 2> /dev/null &
server=$!
for _ in $(seq 50); do [ ! -s "$work/server" ] || break; sleep 0.1; done
ADDRESS=http://127.0.0.1:$(sed -n 's/.* port \([0-9]*\).*/\1/p' "$work/server")/writethen/linux

for name in ours other; do
  mkdir -m 700 "$work/$name"
  export GNUPGHOME=$work/$name
  gpg --batch --quiet --passphrase '' --quick-generate-key "$name" rsa3072 sign never 2> /dev/null
  gpg --batch --armor --export-secret-keys > "$work/$name.secret"
  gpg --batch --export > "$work/$name.pgp"
  gpgconf --kill all
done
unset GNUPGHOME
# flatpak.sh leaves what it makes beside itself, and not in the place of what was made here.
cp -r desktop "$work/"
dpkg-deb -R "$DEB" "$work/package"
sed -i '/^\(Depends\|Recommends\):/d' "$work/package/DEBIAN/control"
sed -i "s|https://oele.github.io/writethen/linux|$ADDRESS|" "$work/package/usr/share/writethen/writethen.sources"

package() { # NUMBER KEY: that version, which trusts that key
  sed -i "s/^Version: .*/Version: 0.1.$1/" "$work/package/DEBIAN/control"
  cp "$work/$2.pgp" "$work/package/$KEYRING"
  dpkg-deb --root-owner-group -Zgzip -z1 --build "$work/package" "$work/$1.deb" > /dev/null
}
publish() { # NUMBER KEY: that version, and no other, on the web server, signed with that key
  package "$1" "$2"
  bash "$work/desktop/flatpak.sh" "$work/$1.deb" > /dev/null
  rm -rf "$work/pages/writethen/linux"
  SOURCE_KEY=$(cat "$work/$2.secret") bash desktop/source.sh "$work/$1.deb" "$work/target/desktop/WriteThen.flatpak" \
    "$work/pages/writethen/linux" > "$work/said" 2>&1 || { cat "$work/said"; exit 1; }
}
wrong=0
ok() { # WHAT COMMAND…
  local what=$1; shift
  if "$@"; then echo "ok    $what"; else echo "WRONG $what"; wrong=$((wrong + 1)); cat "$work/said"; fi
}

# apt as it is, but for the computer's other sources, which would have it upgrade much more; and as if the computer
# had packages of a second architecture too, which many have.
apt_() {
  "${root[@]}" env LC_ALL=C DEBIAN_FRONTEND=noninteractive apt-get -y -q=0 -o Dir::Etc::sourcelist=$SOURCE \
    -o Dir::Etc::sourceparts=/dev/null -o Dir::State::lists="$work/lists" -o APT::Architectures::=amd64 \
    -o APT::Architectures::=i386 "$@" > "$work/said" 2>&1
}
quiet() { ! grep -q '^[WEN]:' "$work/said"; }
complains() { grep -q '^[WE]:.*signature' "$work/said"; }
version() { [ "$(dpkg-query -W -f '${Version}' writethen)" = "0.1.$1" ]; }
upgrade() { apt_ update || true; cp "$work/said" "$work/updated"; apt_ upgrade || true; cp "$work/updated" "$work/said"; }
gone() { ! dpkg-query -W writethen > /dev/null 2>&1 && [ -z "$("${root[@]}" find /etc/apt /usr/share /var/lib -name '*writethen*')" ]; }
mkdir "$work/lists"

# Flatpak, once from each of the two files that lead there. What it would get from Flathub is left out.
flatpak_() { LC_ALL=C FLATPAK_USER_DIR=$work/$from flatpak "$1" --user --noninteractive "${@:2}" > "$work/said" 2>&1; }
newest() {
  [ "$(FLATPAK_USER_DIR=$work/$from flatpak info --user --show-commit $ID)" = \
    "$(cat "$work/pages/writethen/linux/flatpak/refs/heads/app/$ID/x86_64/stable")" ]
}
older() { ! newest; }

"${root[@]}" dpkg --purge writethen > /dev/null 2>&1
publish 1 ours
apt_ install "$work/1.deb"
ok "the package brings its source" cmp -s $SOURCE "$work/package/usr/share/writethen/writethen.sources"
for from in WriteThen.flatpakref WriteThen.flatpak; do
  flatpak_ install --no-deps "$work/pages/writethen/linux/$from" || true
  ok "$from installs" newest
done

publish 2 ours
upgrade
ok "apt has nothing to say about it" quiet
ok "the next version comes with the upgrades" version 2
for from in WriteThen.flatpakref WriteThen.flatpak; do
  flatpak_ update --no-deps || true
  ok "$from: the next version comes with the updates" newest
done

publish 3 other
upgrade
ok "a signature of somebody else is refused" complains
ok "and nothing comes of it" version 2
for from in WriteThen.flatpakref WriteThen.flatpak; do
  # What Flatpak says of it differs from version to version, and whether it calls it an error.
  flatpak_ update --no-deps || true
  ok "$from: nothing comes of a signature of somebody else" older
done

publish 4 ours
"${root[@]}" sed -i 's/^Enabled: yes/Enabled: no/' $SOURCE
upgrade
ok "nothing comes from a source that is switched off" version 2
apt_ install "$work/4.deb"
ok "it stays off when another version is installed" grep -q '^Enabled: no' $SOURCE
"${root[@]}" rm $SOURCE
package 5 ours
apt_ install "$work/5.deb"
ok "one that was taken away stays away" test ! -e $SOURCE
apt_ remove writethen
ok "nothing is left behind" gone
apt_ install "$work/5.deb"
ok "with a new start the source is back" test -e $SOURCE
apt_ remove writethen
[ $wrong = 0 ] || { echo "$wrong wrong"; exit 1; }
echo "all right"

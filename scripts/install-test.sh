#!/bin/sh
# Run from the repository root. Substitute only scratch locations and a private app ID.
set -eu
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export HOME=$work
mkdir -p "$work/latest/download" "$work/download/v1.2.3" "$work/Applications"
case $(uname) in
Darwin)
    platform=macos
    package=Herbs-Contacts-Optimizer-1.2.3-macOS.zip
    bundle="Herb's Contacts Optimizer.app"
    binary="$work/Applications/$bundle/Contents/MacOS/herbs-contacts-optimizer"
    mkdir -p "$(dirname "$binary")"
    echo new > "$binary"
    chmod +x "$binary"
    ditto -c -k --keepParent "$work/Applications/$bundle" "$work/$package"
    echo old > "$binary"
    data=$work/Library/Preferences
    ;;
Linux)
    platform=linux
    package=Herbs-Contacts-Optimizer-1.2.3-Linux.flatpak
    export FLATPAK_USER_DIR=$work/flatpak
    id=org.example.HcoFixture$$
    data=$work/.var/app/$id
    flatpak build-init "$work/build" "$id" org.freedesktop.Sdk org.freedesktop.Platform 25.08
    mkdir -p "$work/build/files/bin"
    flatpak build-finish --command=fixture "$work/build"
    for version in old new; do
        echo "$version" > "$work/build/files/bin/fixture"
        flatpak build-export "$work/repo" "$work/build"
        flatpak build-bundle "$work/repo" "$work/$package" "$id"
        if [ "$version" = old ]; then
            flatpak install --user --bundle -y "$work/$package"
        fi
    done
    binary=$work/flatpak/app/$id/current/active/files/bin/fixture
    ;;
*) exit 1 ;;
esac
mkdir -p "$data"
echo saved > "$data/settings"
sed -e "s|^releases=https:.*|releases=file://$work|" -e "s|^dir=/Applications|dir=$work/Applications|" \
    -e "s/^id=org.herbscontactsoptimizer.app/id=${id:-unused}/" "$platform/install-$platform.sh" > "$work/install"
grep -q '^releases=file:' "$work/install"
cd "$work"
mv "$package" download/v1.2.3/
echo "bad  $package" > latest/download/SHA256SUMS.txt
if sh < install; then exit 1; fi
test "$(cat "$binary")" = old
(cd download/v1.2.3 && shasum -a 256 "$package" > SHA256SUMS.txt)
cp download/v1.2.3/SHA256SUMS.txt latest/download/
sh < install
test "$(cat "$binary")" = new
sh install --version 1.2.3
test "$(cat "$data/settings")" = saved
echo "$platform upgrade, checksum rejection and settings passed"

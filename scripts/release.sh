#!/bin/sh
# Run from the release checkout with the three finished packages in a dedicated directory.
# scripts/release.sh VERSION DIRECTORY [--attach] (attach only to an approved draft)
set -eu
[ "$#" = 2 ] || { [ "$#" = 3 ] && [ "$3" = --attach ]; } || exit 2
version=${1#v}
case "$version" in ''|*[!0-9.]*|.*|*.|*..*) exit 2 ;; esac
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$2"
prefix=Herbs-Contacts-Optimizer-$version
attach=${3:-}
set -- "$prefix-macOS.zip" "$prefix-Linux.flatpak" "$prefix-Windows.zip"
for package do
    [ -s "$package" ] || { echo "Missing $package" >&2; exit 1; }
done
for platform in macos linux windows; do
    ext="sh"
    if [ "$platform" = windows ]; then ext=ps1; fi
    name=install-$platform.$ext
    cp "$root/$platform/$name" .
    set -- "$@" "$name"
done
shasum -a 256 "$@" > SHA256SUMS.txt
shasum -a 256 -c SHA256SUMS.txt
if [ "$attach" = --attach ]; then
    repo=dunkelherzmann/herbs-contacts-optimizer
    [ "$(gh release view "v$version" --repo "$repo" --json isDraft --jq .isDraft)" = true ] || exit 1
    gh release upload "v$version" --repo "$repo" "$@" SHA256SUMS.txt
fi

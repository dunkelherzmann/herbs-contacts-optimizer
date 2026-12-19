#!/bin/sh
# Builds "Herb's Contacts Optimizer.app" for this Mac into dist/: the program, its icon and its Info.plist, signed ad hoc.
# Uses only cargo and what ships with macOS (sips, iconutil, codesign).
#
#   macos/scripts/build.sh [--install]
set -eu
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
VERSION="$(scripts/version.sh)"
APP="$ROOT/dist/Herb's Contacts Optimizer.app"

# Panic messages keep the source paths: name the toolchain and this checkout without the home folder.
RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME/.cargo=/cargo --remap-path-prefix=$HOME/.rustup=/rustup --remap-path-prefix=$ROOT=/build" \
    cargo build --release -p herbs-contacts-optimizer
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
# A public build must not carry this Mac's home folder, which holds my first name.
if grep -q -a -F "$HOME/" target/release/herbs-contacts-optimizer; then
    echo "build.sh: the program still names $HOME; the paths are not remapped" >&2
    exit 1
fi
cp target/release/herbs-contacts-optimizer "$APP/Contents/MacOS/herbs-contacts-optimizer"
sed "s/VERSION/$VERSION/g" macos/Info.plist >"$APP/Contents/Info.plist"

# The icon in every size macOS asks for, from the one large picture.
SET="$(mktemp -d)/AppIcon.iconset"
mkdir -p "$SET"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" app/assets/icon-1024.png --out "$SET/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" app/assets/icon-1024.png --out "$SET/icon_${size}x${size}@2x.png" >/dev/null
done
# The small sizes have their own, simpler drawings.
cp app/assets/icon-16.png "$SET/icon_16x16.png"
cp app/assets/icon-32.png "$SET/icon_16x16@2x.png"
cp app/assets/icon-32.png "$SET/icon_32x32.png"
iconutil -c icns "$SET" -o "$APP/Contents/Resources/AppIcon.icns"
rm -rf "$(dirname "$SET")"

# Signed with no identity: enough for this Mac to run it; another Mac asks once (right-click, Open).
codesign --force --sign - "$APP" >/dev/null 2>&1

# --install puts it in /Applications, unless the app is running there.
if [ "${1:-}" = "--install" ]; then
    if pgrep -f "/Applications/Herb's Contacts Optimizer.app/" >/dev/null; then
        echo "Herb's Contacts Optimizer is running; quit it and run this again to install." >&2
        exit 1
    fi
    rm -rf "/Applications/Herb's Contacts Optimizer.app"
    cp -R "$APP" /Applications/
    echo "/Applications/Herb's Contacts Optimizer.app"
    exit 0
fi
echo "$APP"

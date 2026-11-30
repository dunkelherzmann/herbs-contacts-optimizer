#!/bin/sh
# Draws every mockup and icon option and renders the PNGs (headless Microsoft Edge). From anywhere: sh design/render.sh
cd "$(dirname "$0")" || exit 1
E="/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge"
T=$(mktemp -d)
shot() { # svg, scale; the mockups must be opaque: Edge now and then leaves the lower part unpainted, so try again
    size=$(sed -n '1s/.* width="\([0-9]*\)" height="\([0-9]*\)".*/\1,\2/p' "$1")
    bg=ffffffff; [ "$3" = clear ] && bg=00000000
    for try in 1 2 3 4 5; do
        "$E" --headless --disable-gpu --user-data-dir="$T" --hide-scrollbars --force-device-scale-factor="$2" --default-background-color=$bg \
            --window-size="$size" --screenshot="$PWD/${1%.svg}.png" "file://$PWD/$1" >/dev/null 2>&1
        [ "$3" = clear ] && return
        # twice the same picture means it was painted whole
        sum=$(magick "${1%.svg}.png" -alpha off rgb:- | cksum)
        [ "$sum" = "$last" ] && { magick "${1%.svg}.png" -alpha off "${1%.svg}.png"; last=; return; }
        last=$sum
    done
    echo "not painted the same twice: $1"; last=
}
PYTHONDONTWRITEBYTECODE=1 python3 mockups.py . && python3 icons.py . || exit 1
for n in 1 2 3; do for f in icon-$n icon-$n-32 icon-$n-16; do shot $f.svg 1 clear; done; done
python3 icons.py . sheet
for f in *.svg; do case $f in icon-*) ;; icons.svg) shot icons.svg 1 ;; *) shot "$f" 2 ;; esac; done
rm -rf "$T"

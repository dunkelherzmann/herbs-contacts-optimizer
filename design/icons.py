#!/usr/bin/env python3
"""Three app icon options (our own drawings): one flat glyph on one rounded tile, each with its own 32 and 16 px drawing.
usage: icons.py DIR  writes icon-N.svg, icon-N-32.svg, icon-N-16.svg; a small drawing's units are its pixels."""
import os, sys
OUT = sys.argv[1]
R = lambda x, y, w, h, f, r=0: f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{f}"/>'
C = lambda x, y, r, f: f'<circle cx="{x}" cy="{y}" r="{r}" fill="{f}"/>'
P = lambda d, f: f'<path d="{d}" fill="{f}"/>'
LINE = lambda d, w, f: f'<path d="{d}" fill="none" stroke="{f}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>'
T = lambda f: R(100, 100, 824, 824, f, 185)


def bust(cx, top, k, f):
    """A head and shoulders, 200 units wide at k = 1, ending in a flat line."""
    r, w, h = 62 * k, 100 * k, 124 * k
    y = top + 2 * r + 24 * k
    return C(cx, top + r, r, f) + P(f"M{cx-w} {y+h} a{w} {h} 0 0 1 {2*w} 0 z", f)


WHITE = "#FFFFFF"
A, B, K, G = "#C77D2E", "#1F8A84", "#22262E", "#F0A03C"
icons = {
    # 1: an address book: white book with index tabs, a person on its cover
    1: (T(A) + "".join(R(700, y, 84, 72, "#F6DDBB", 18) for y in (300, 452, 604)) + R(264, 232, 472, 560, WHITE, 64) + bust(500, 346, 1.25, A),
        R(2, 2, 28, 28, A, 6) + "".join(R(22, y, 3, 3, "#F6DDBB") for y in (9, 14, 19)) + R(8, 6, 14, 20, WHITE, 2) + R(13, 9, 4, 5, A, 2) + P("M10 22 v-2 a5 5 0 0 1 10 0 v2 z", A),
        R(1, 1, 14, 14, A, 3) + R(3, 2, 8, 12, WHITE, 1) + "".join(R(12, y, 1, 2, "#F6DDBB") for y in (4, 7, 10)) + R(6, 4, 2, 3, A) + R(5, 8, 4, 1, A) + R(4, 9, 6, 2, A)),
    # 2: a person with a tick: the contact, checked
    2: (T(B) + bust(404, 258, 1.85, WHITE) + C(662, 640, 172, B) + LINE("M570 640 L640 710 L774 556", 68, WHITE),
        R(2, 2, 28, 28, B, 6) + R(8, 6, 9, 9, WHITE, 4.5) + P("M5 25 v-3 a6 6 0 0 1 6 -6 h3 a6 6 0 0 1 6 6 v3 z", WHITE) + C(21, 20, 7, B) + '<path d="M17 20 l3.5 3.5 l6 -7" fill="none" stroke="#FFFFFF" stroke-width="3"/>',
        R(1, 1, 14, 14, B, 3) + R(3, 3, 4, 4, WHITE, 1) + R(3, 8, 4, 1, WHITE) + R(2, 9, 6, 4, WHITE) + "".join(R(x, y, 1, 2, WHITE) for x, y in ((9, 10), (10, 11), (11, 10), (12, 9), (13, 8)))),
    # 3: two cards becoming one, on a dark tile
    3: (T(K) + R(348, 276, 440, 300, "#B97A32", 52) + R(216, 384, 504, 364, K, 72) + R(236, 404, 464, 324, G, 52) + bust(356, 470, 0.8, K) + R(492, 500, 148, 44, K, 22) + R(492, 596, 148, 44, K, 22),
        R(2, 2, 28, 28, K, 6) + R(11, 7, 15, 11, "#B97A32", 2) + R(5, 11, 18, 14, K, 2) + R(6, 12, 16, 12, G, 2) + R(9, 14, 3, 3, K, 1) + R(8, 18, 5, 3, K, 1) + R(15, 15, 5, 2, K) + R(15, 19, 5, 2, K),
        R(1, 1, 14, 14, K, 3) + R(6, 3, 8, 6, "#B97A32", 1) + R(2, 6, 10, 8, K) + R(2, 7, 9, 6, G, 1)),
}
for n, drawings in icons.items():
    for d, size in zip(drawings, (1024, 32, 16)):
        name = f"icon-{n}.svg" if size == 1024 else f"icon-{n}-{size}.svg"
        aa = ' shape-rendering="geometricPrecision"'
        open(os.path.join(OUT, name), "w").write(
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {size} {size}"{aa}>\n{d}\n</svg>\n')


def sheet():
    """All three on light and dark; the small ones from their rendered PNGs, real size and enlarged without smoothing."""
    import base64
    png = lambda f: "data:image/png;base64," + base64.b64encode(open(os.path.join(OUT, f), "rb").read()).decode()
    o = ['<rect width="1200" height="900" fill="#fff"/><rect x="600" width="600" height="900" fill="#1f1f1f"/>']
    names = {1: "1  Address book", 2: "2  Checked contact", 3: "3  Two cards into one"}
    for n in icons:
        y = 20 + (n - 1) * 292
        for x in (20, 620):
            o.append(f'<text x="{x}" y="{y+14}" font-size="15" font-weight="600" fill="{"#222" if x < 600 else "#e6e6e6"}">{names[n]}</text>')
            o.append(f'<image x="{x}" y="{y+18}" width="256" height="256" href="{png(f"icon-{n}.png")}"/>')
            for dx, size, zoom in ((270, 32, 1), (312, 16, 1), (270, 32, 4), (414, 16, 8)):
                yy = y + (44 if zoom == 1 else 106)
                o.append(f'<image x="{x+dx}" y="{yy}" width="{size*zoom}" height="{size*zoom}" href="{png(f"icon-{n}-{size}.png")}" style="image-rendering:pixelated"/>')
            for dx, yy, w in ((276, 254, "32 px, enlarged"), (422, 254, "16 px, enlarged"), (340, 70, "real size")):
                o.append(f'<text x="{x+dx}" y="{y+yy}" font-size="12" fill="{"#7a7a7a" if x < 600 else "#9a9a9a"}">{w}</text>')
    open(os.path.join(OUT, "icons.svg"), "w").write('<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="900" viewBox="0 0 1200 900" font-family="Helvetica, Arial, sans-serif">\n' + "\n".join(o) + "</svg>\n")


if len(sys.argv) > 2 and sys.argv[2] == "sheet":
    sheet()

#!/usr/bin/env python3
"""Rough wireframe mockups for Herb's Contacts Optimizer (arrangement only)."""
import sys, os
from xml.sax.saxutils import escape

OUT = sys.argv[1]
W, H = 1200, 780
TB = 28          # title bar
TOOL = 52        # toolbar height
TOP = TB + TOOL  # content top
SIDE = 210       # sidebar width
STAT = 26        # status bar

LIGHT = dict(bg="#ffffff", title="#e4e4e4", bar="#f3f3f3", side="#ececec", line="#c8c8c8",
             btn="#dedede", text="#222", dim="#7a7a7a", stripe="#f6f6f6", sel="#9fb6d6",
             field="#ffffff", red="#c0392b", note="#e07b00", acc="#4a6fa5", link="#4a6fa5", card="#f7f7f7")
DARK = dict(bg="#1f1f1f", title="#383838", bar="#2b2b2b", side="#262626", line="#444",
            btn="#3d3d3d", text="#e6e6e6", dim="#9a9a9a", stripe="#252525", sel="#3d5a80",
            field="#151515", red="#e06c5f", note="#ffa940", acc="#4f7fb8", link="#8db4e6", card="#2a2a2a")


SELTEXT = "#ffffff"
NARROW = set("iljtfr.,()'|1I: ")
WIDE = set("mwMW")


def text_w(label, size=13):
    w = 0.0
    for ch in label:
        if ch in NARROW:
            w += 3.9
        elif ch in WIDE:
            w += 10.6
        elif ch.isupper():
            w += 8.6
        else:
            w += 7.0
    return w * size / 13


def btn_w(label, chev=False):
    return text_w(label) + 28 + (14 if chev else 0)


class S:
    def __init__(s, c, w=W, h=H):
        s.c, s.w, s.h, s.o = c, w, h, []

    def r(s, x, y, w, h, fill=None, stroke=None, rx=0, dash=False, sw=1):
        f = fill or "none"
        st = f' stroke="{stroke}" stroke-width="{sw}"' if stroke else ""
        d = ' stroke-dasharray="5 4"' if dash else ""
        s.o.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{rx}" fill="{f}"{st}{d}/>')

    def t(s, x, y, txt, size=13, col=None, anchor="start", bold=False, italic=False):
        col = col or s.c["text"]
        b = ' font-weight="600"' if bold else ""
        i = ' font-style="italic"' if italic else ""
        s.o.append(f'<text x="{x}" y="{y}" font-size="{size}" fill="{col}" text-anchor="{anchor}"{b}{i}>{escape(txt)}</text>')

    def l(s, x1, y1, x2, y2, col=None, sw=1):
        s.o.append(f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{col or s.c["line"]}" stroke-width="{sw}"/>')

    def circ(s, x, y, r, fill, stroke=None):
        st = f' stroke="{stroke}"' if stroke else ""
        s.o.append(f'<circle cx="{x}" cy="{y}" r="{r}" fill="{fill}"{st}/>')

    def btn(s, x, y, label, w=None, h=26, primary=False, danger=False, disabled=False, chev=False):
        w = w or btn_w(label, chev)
        fill = s.c["acc"] if primary else s.c["btn"]
        col = "#fff" if primary else (s.c["red"] if danger else (s.c["dim"] if disabled else s.c["text"]))
        s.r(x, y, w, h, fill, s.c["red"] if danger else None, rx=6)
        s.t(x + (w - (12 if chev else 0)) / 2, y + h / 2 + 4.5, label, 13, col, "middle")
        if chev:
            s.t(x + w - 13, y + h / 2 + 4, "▾", 12, col, "middle")
        return x + w

    def btns_right(s, xr, y, items, gap=6):
        """Buttons laid out from the right edge xr; items are (label, kwargs)."""
        ws = [kw.get("w") or btn_w(lab, kw.get("chev", False)) for lab, kw in items]
        x = xr - sum(ws) - gap * (len(ws) - 1)
        x0 = x
        for (lab, kw), w in zip(items, ws):
            kw = dict(kw); kw["w"] = w
            s.btn(x, y, lab, **kw)
            x += w + gap
        return x0

    def field(s, x, y, w, txt="", h=26, ph=False):
        s.r(x, y, w, h, s.c["field"], s.c["line"], rx=5)
        if txt:
            s.t(x + 8, y + h / 2 + 4.5, txt, 13, s.c["dim"] if ph else s.c["text"])

    def tick(s, x, y, on=False):
        s.r(x, y, 14, 14, s.c["acc"] if on else s.c["field"], "#ffffff" if on is None else s.c["dim"] if not on else "#ffffff", rx=3)
        if on:
            s.o.append(f'<path d="M{x+3} {y+7} l3 3 l5 -6" stroke="#fff" stroke-width="2" fill="none"/>')

    def avatar(s, x, y, r, initials):
        s.circ(x, y, r, s.c["btn"], s.c["line"])
        s.t(x, y + r * 0.35, initials, int(r * 0.9), s.c["dim"], "middle")

    def n(s, x, y, num):
        """Annotation badge: row number in design/references.md."""
        s.circ(x, y, 9, s.c["note"])
        s.t(x, y + 4, str(num), 10, "#fff", "middle", bold=True)

    def save(s, name):
        body = "\n".join(s.o)
        svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{s.w}" height="{s.h}" viewBox="0 0 {s.w} {s.h}" '
               f'font-family="Helvetica, Arial, sans-serif">\n<rect width="100%" height="100%" fill="{s.c["bg"]}"/>\n{body}\n</svg>\n')
        open(os.path.join(OUT, name), "w").write(svg)


# ---------- shared chrome ----------

VARIANT, SYSTEM = "A", "mac"     # A: the system's own title bar with the toolbar under it; B: the toolbar inside it
B_LEFT = {"mac": 84, "linux": 12, "windows": 12}        # where the toolbar may start and how much the window buttons take
B_RIGHT = {"mac": 0, "linux": 104, "windows": 138}


def window_buttons(s, y, h):
    c = s.c
    if SYSTEM == "mac":
        for i, col in enumerate(["#ff5f57", "#febc2e", "#28c840"]):
            s.circ(16 + i * 20, y + h / 2, 6, col)
        return
    gap, x0, half = (32, W - 22 - 64, 4) if SYSTEM == "linux" else (46, W - 23 - 92, 5)
    cy = y + h / 2
    for i in range(3):
        cx = x0 + i * gap
        if SYSTEM == "linux":
            s.circ(cx, cy, 12, c["btn"])
        if i == 0:
            s.l(cx - half, cy, cx + half, cy, c["text"])
        elif i == 1:
            s.r(cx - half, cy - half, 2 * half, 2 * half, None, c["text"])
        else:
            s.l(cx - half, cy - half, cx + half, cy + half, c["text"])
            s.l(cx - half, cy + half, cx + half, cy - half, c["text"])


def chrome(s, disabled_tools=False, filter_count=0, dup=3, open_ok=True, badges=True):
    c = s.c
    n = s.n if badges else (lambda *a: None)
    b = VARIANT == "B"
    base_btn = c["btn"]
    bar = c["title"] if b else c["bar"]
    if not b:
        # title bar: smallest native one, app name only
        s.r(0, 0, W, TB, c["title"])
        window_buttons(s, 0, TB)
        s.t(W / 2, 19, "Herb's Contacts Optimizer", 13, c["text"], "middle", bold=True)
        n(W / 2 + 105, 14, 1)
        s.l(0, TB, W, TB)
    # toolbar: Search and Filter at the left; the commands, Keep on Top and the Main Menu end at the right
    s.r(0, TOP - TOOL, W, TOOL, bar)
    if b:
        s.c = dict(c, btn="#d2d2d2" if c is LIGHT else "#4c4c4c")          # buttons must show on the title bar's grey
        c = s.c
    if b:
        window_buttons(s, TOP - TOOL, TOOL)
    y = TOP - TOOL + 13
    d = disabled_tools
    lx, rx = (B_LEFT[SYSTEM], W - 12 - B_RIGHT[SYSTEM]) if b else (12, W - 12)
    sw = 60 if W < 1000 else (150 if b else 180)
    s.field(lx, y, sw, "Search", ph=True)
    if d and not open_ok:
        s.r(lx, y, sw, 26, c["bar"], rx=5); s.o[-1] = s.o[-1].replace("/>", ' fill-opacity="0.6"/>')
    fw = 96 if filter_count else 70
    fx = lx + sw + 8
    s.btn(fx, y, f"Filter ({filter_count})" if filter_count else "Filter", w=fw,
          primary=bool(filter_count), disabled=d and not filter_count)
    n(fx + (fw if W >= 1000 else 12), y - 6, 14)
    mx, px = rx - 34, rx - 34 - 6 - 34
    fd = f"Find Duplicates ({dup})" if dup else "Find Duplicates"
    x0 = s.btns_right(px - 6, y, [("Open", dict(disabled=not open_ok)), ("Save", dict(disabled=d)), ("Export", dict(disabled=d)),
                                  (fd, dict(disabled=d)), ("Wizard", dict(disabled=d)), ("Toolbox", dict(disabled=d)),
                                  ("New Contact", dict(disabled=d))])
    n(x0, y - 6, 2)
    n(x0 + sum(btn_w(z) + 6 for z in ("Open", "Save", "Export")) + btn_w(fd) / 2, y - 6, 3)
    s.r(px, y, 34, 26, c["btn"], rx=6)            # Keep on Top pin
    s.circ(px + 17, y + 10, 4, c["text"])
    s.l(px + 17, y + 14, px + 17, y + 21, c["text"], 2)
    n(px + 2, y - 6, 4)
    s.r(mx, y, 34, 26, c["btn"], rx=6)            # Main Menu, drawn with the painter
    for k in range(3):
        s.l(mx + 10, y + 8 + k * 5, mx + 24, y + 8 + k * 5, c["text"], 2)
    n(mx + 30, y - 6, 5)
    s.l(0, TOP, W, TOP)
    if b:
        s.c = dict(c, btn=base_btn)


def sidebar(s, books=(("Family.vcf", 6, True, False), ("Work.csv", 1, False, False), ("Old phone.vcf", 214, False, True)),
            unsaved=True):
    c = s.c
    s.r(0, TOP, SIDE, H - TOP - STAT, c["side"])
    s.l(SIDE, TOP, SIDE, H - STAT)
    s.t(14, TOP + 24, "ADDRESS BOOKS", 11, c["dim"], bold=True)
    s.n(SIDE - 18, TOP + 20, 6)
    y = TOP + 36
    for name, cnt, sel, ro in books:
        if sel:
            s.r(6, y, SIDE - 12, 26, c["acc"], rx=5)
        s.t(18, y + 18, name + ("  •" if sel and unsaved else ""), 13, SELTEXT if sel else c["text"])
        if ro:
            s.t(18 + len(name) * 7 + 6, y + 18, "(read-only)", 11, c["dim"])
        s.t(SIDE - 16, y + 18, str(cnt), 12, SELTEXT if sel else c["dim"], "end")
        y += 30
    s.t(18, y + 20, "Open a file…", 13, c["link"])
    # bottom of sidebar: Merge Address Books (enabled when 2+ chosen)
    s.btn(12, H - STAT - 40, "Merge Address Books", w=SIDE - 24, disabled=True)


def status(s, left, right=""):
    c = s.c
    s.r(0, H - STAT, W, STAT, c["bar"])
    s.l(0, H - STAT, W, H - STAT)
    s.t(14, H - 8, left, 12, c["dim"])
    s.n(14 + len(left) * 6.4 + 16, H - 13, 13)
    if right:
        s.t(W - 14, H - 8, right, 12, c["dim"], "end")


CONTACTS = [
    ("AG", "Ana García", "+34 600 111 222", "ana@example.org"),
    ("BS", "Bob Stone", "555 0100", "bob@example.org"),
    ("CW", "Chen Wei", "+86 10 5550 0100", "chen.wei.oficina@example.cn"),
    ("CW", "chen  WEI", "+86 10 55500100", "Chen@example.cn"),
    ("DM", "Dana Müller", "0170 1234567", ""),
    ("BS", "Bob Stone", "555-0100", "bob@example.org"),
]


def contact_list(s, x, y, w, h, rows=CONTACTS, selected=0, ticked=(), bar=True, emails=True, badges=True, barw=None):
    c = s.c
    n = s.n if badges else (lambda *a: None)
    # header: tick-all, avatar, Name (sorted), Phone, E-mail
    s.tick(x + 12, y + 9)
    s.t(x + 74, y + 21, "Name ▲", 12, c["dim"])
    pcol = x + 74 + int((w - 74) * (0.40 if emails else 0.50))
    ecol = x + 74 + int((w - 74) * 0.68)
    s.t(pcol, y + 21, "Phone", 12, c["dim"])
    if emails:
        s.t(ecol, y + 21, "E-mail", 12, c["dim"])
    n(x + 50, y + 16, 7)
    s.l(x, y + 32, x + w, y + 32)
    ry = y + 33
    end = y + h - (44 if bar and ticked else 0)
    for i, (ini, name, ph, em) in enumerate(rows):
        if ry + 36 > end + 18:
            break
        col = SELTEXT if i == selected else c["dim"]
        if i == selected:
            s.r(x + 4, ry, w - 8, 36, c["acc"], rx=4)
        elif i % 2:
            s.r(x, ry, w, 36, c["stripe"])
        s.tick(x + 12, ry + 11, i in ticked)
        s.avatar(x + 50, ry + 18, 12, ini)
        s.t(x + 74, ry + 23, name, 13, SELTEXT if i == selected else c["text"])
        s.t(pcol, ry + 23, ph, 13, col)
        if emails:
            em2 = em
            while em2 and text_w(em2 + ("…" if em2 != em else "")) > x + w - ecol - 10:
                em2 = em2[:-1]
            s.t(ecol, ry + 23, em2 + ("…" if em2 != em else ""), 13, col)
        ry += 36
    if len(rows) > 3:
        n(x + 200 if emails else x + w - 14, y + 33 + 36 * 3 + 18 if emails else y + 16, 8)
    else:
        n(x + 50, y + 33 + 2, 8)
    if bar and ticked:
        # the bar runs under the list and the details pane, so its buttons also fit the smallest window
        bw = barw or W - x
        by = y + h - 44
        s.r(x + 1, by, bw - 1, 44, c["bar"])
        s.l(x, by, x + bw, by)
        s.t(x + 14, by + 27, f"{len(ticked)} ticked", 13, bold=True)
        bx = x + 82
        bx = s.btn(bx, by + 9, "Copy To…") + 6
        bx = s.btn(bx, by + 9, "Move To…") + 6
        bx = s.btn(bx, by + 9, "Edit Ticked…") + 6
        bx = s.btn(bx, by + 9, "Delete", danger=True) + 6
        s.btn(x + bw - 110, by + 9, "Deselect All", w=98)
        n(x + 74, by + 8, 9)


def details(s, x, y, w, h, badges=True):
    """The details pane, as built: each number's type, answers and "−"; here after one number was deleted."""
    c = s.c
    n = s.n if badges else (lambda *a: None)
    s.btns_right(x + w - 14, y + 14, [("Edit", dict(w=60)), ("Delete", dict(danger=True, w=66))])
    end = y + h
    s.avatar(x + 46, y + 76, 32, "AG")
    n(x + 82, y + 50, 10)
    s.t(x + 92, y + 74, "Ana García", 22)
    s.t(x + 92, y + 96, "Manager, Acme", 13, c["dim"])
    yy = y + 138
    s.t(x + 14, yy, "PHONES", 11, c["dim"], bold=True)
    n(x + 82, yy - 4, 41)
    n(x + w - 24, yy - 4, 63)
    n(x + w - 60, yy - 4, 49)
    yy += 24
    for k, v, a, b in (("mobile", "+34 600 111 222", "on WhatsApp", "not found on Telegram"), ("work", "+34 910 000 000", "fixed line", "")):
        if yy + 10 > end:
            return
        phone_row(s, x, w, yy, k, v, a, b)
        yy += 32
    if yy + 10 > end:
        return
    s.t(x + 92, yy, "Deleted 910 000 001", 12, c["dim"])
    s.btn(x + w - 14 - 78, yy - 15, "Put Back", w=78, h=22)
    yy += 36
    for head, rows in (("E-MAILS", [("home", "ana@example.org")]),
                       ("ADDRESSES", [("home", "Calle Mayor 1, 28001 Madrid")]),
                       ("OTHER DETAILS", [("birthday", "1980-02-03"), ("groups", "Friends, Work")]),
                       ("NOTE", [("", "Met at the conference in Lisbon.")])):
        s.t(x + 14, yy, head, 11, c["dim"], bold=True)
        yy += 22
        for k, v in rows:
            if yy > end - 6:
                return
            s.t(x + 80, yy, k, 13, c["dim"], "end")
            s.t(x + 92, yy, v, 13)
            yy += 22
        yy += 12


def phone_row(s, x, w, yy, label, number, a, b, underline=False):
    """One number: label, number, its type and WhatsApp answer, its Telegram answer under them, "−"."""
    c = s.c
    s.t(x + 80, yy, label, 13, c["dim"], "end")
    s.t(x + 92, yy, number, 13)
    if underline:
        s.l(x + 92, yy + 4, x + 101 + text_w(number), yy + 4, c["dim"])
    bx = x + w - 14 - 26
    s.r(bx, yy - 16, 26, 24, c["btn"], rx=6)
    s.l(bx + 8, yy - 4, bx + 18, yy - 4, c["red"], 2)
    if a and b:
        s.t(bx - 8, yy - 6, a, 11, c["dim"], "end")
        s.t(bx - 8, yy + 8, b, 11, c["dim"], "end")
    else:
        s.t(bx - 8, yy, a or b, 11, c["dim"], "end")


# ---------- windows ----------

def main_window(c, name, variant="A", system="mac", small=False, menu=False, badges=True):
    global W, H, TB, TOP, VARIANT, SYSTEM
    keep = W, H, TB, TOP, VARIANT, SYSTEM
    VARIANT, SYSTEM = variant, system
    if variant == "B":
        TB = 0
    if small:
        W, H = 860, TB + 440
    TOP = TB + TOOL
    s = S(c, W, H)
    if not badges:
        s.n = lambda *a: None
    chrome(s, dup=0 if small else 3, badges=badges)
    sidebar(s)
    lx = SIDE
    lw = 300 if small else 580
    bar = 44
    contact_list(s, lx, TOP, lw, H - TOP - STAT, selected=0, ticked=(1, 5), emails=not small, badges=badges)
    s.l(lx + lw, TOP, lx + lw, H - STAT - bar)
    details(s, lx + lw, TOP, W - lx - lw, H - TOP - STAT - bar, badges=badges)
    status(s, "6 contacts, 2 ticked, unsaved changes", "Opened Work.csv with 1 contact.")
    if menu:
        main_menu(s)
    s.save(name)
    W, H, TB, TOP, VARIANT, SYSTEM = keep


def main_menu(s):
    c = s.c
    x, y, w = W - 12 - 250, TOP + 2, 250
    s.r(x, y, w, 196, c["card"], c["line"], rx=8)
    for i, t in enumerate(("File", "Edit", "View", "Tools", "Help")):
        yy = y + 6 + i * 28
        if t == "Edit":
            s.r(x + 5, yy, w - 10, 28, c["acc"], rx=4)
        s.t(x + 14, yy + 19, t, 13, SELTEXT if t == "Edit" else c["text"])
        s.t(x + w - 12, yy + 19, "▸", 11, SELTEXT if t == "Edit" else c["dim"], "end")
    s.l(x + 8, y + 154, x + w - 8, y + 154)
    s.t(x + 14, y + 178, "Quit Herb's Contacts Optimizer", 13)
    s.t(x + w - 12, y + 178, "⌘Q", 12, c["dim"], "end")
    items = [("Undo Edit Bob Stone", "⌘Z", 1), ("Redo", "⇧⌘Z", 0), None, ("Edit Contact", "", 1), ("New Contact", "⌘N", 1),
             ("Edit Ticked Contacts…", "", 1), ("Copy To…", "", 1), ("Move To…", "", 1), ("Delete", "⌫", 1), None,
             ("Select All", "⌘A", 1), ("Deselect All", "Esc", 1)]
    mw = 250
    h = 12 + sum(9 if i is None else 28 for i in items)
    mx, my = x - mw - 2, y + 30
    s.r(mx, my, mw, h, c["card"], c["line"], rx=8)
    s.n(mx - 2, my + 22, 65)
    yy = my + 6
    for it in items:
        if it is None:
            s.l(mx + 8, yy + 4, mx + mw - 8, yy + 4)
            yy += 9
            continue
        lab, key, on = it
        s.t(mx + 14, yy + 19, lab, 13, c["text"] if on else c["dim"])
        s.t(mx + mw - 12, yy + 19, key, 12, c["dim"], "end")
        yy += 28


# ---------- the two title bars side by side ----------

def titlebars():
    """Six strips: A and B on each system, with what B costs."""
    global W, H, TB, TOP, VARIANT, SYSTEM
    keep = W, H, TB, TOP, VARIANT, SYSTEM
    s = S(LIGHT, 1280, 1300)
    c = s.c
    y = 34
    for var, title, note in (
            ("A", "A. The system's own title bar, the toolbar under it (as built, as in your sketch)",
             ("The frame is each system's own. It takes one row more; nothing to build.",)),
            ("B", "B. The toolbar inside the title bar, one row (your shared rule of 2026-11-27)",
             ("The project's note of 2026-11-11 says the opposite: don't run the toolbar up into the Mac's title bar again (then ☰ stood first at the left).",
              "Mac: keeps its real window buttons; the toolbar starts after them, and the window is moved by the row's empty part.",
              "Linux: the app draws its own frame, window buttons, shadow and resize edges; they won't follow every desktop theme.",
              "Windows: the app draws its own frame and buttons; the snap menu over Maximize has to be built by hand.",
              "Linux and Windows: ☰ ends beside the window buttons, against your rule that it doesn't stand beside them.",
              "The buttons stand in different places on each system, moved over by its window buttons.",
              "All three: the name is gone from the window; the smallest window must grow from 860 to about 1000 wide to hold the row."))):
        s.t(40, y, title, 17, bold=True)
        y += 22
        for line in note:
            s.t(40, y, line, 13, c["dim"])
            y += 19
        for system, lab in (("mac", "Mac"), ("linux", "Linux"), ("windows", "Windows")):
            VARIANT, SYSTEM = var, system
            TB = 0 if var == "B" else 28
            TOP = TB + TOOL
            W = 1120
            k = S(LIGHT, W, 120)
            chrome(k, badges=False)
            s.t(40, y + 40, lab, 13)
            s.o.append(f'<svg x="120" y="{y}" width="{W}" height="{TOP + 22}" viewBox="0 0 {W} {TOP + 22}">' + "\n".join(k.o) + "</svg>")
            s.r(120, y, W, TOP + 22, None, c["line"])
            s.l(120 + SIDE, y + TOP, 120 + SIDE, y + TOP + 22)
            y += TOP + 22 + 14
            if var == "B":
                k = S(DARK, W, 120)
                k.r(0, 0, W, 120, DARK["bg"])
                chrome(k, badges=False)
                s.o.append(f'<svg x="120" y="{y}" width="{W}" height="{TOP + 22}" viewBox="0 0 {W} {TOP + 22}">' + "\n".join(k.o) + "</svg>")
                s.r(120, y, W, TOP + 22, None, c["line"])
                y += TOP + 22 + 14
        y += 34
    W, H, TB, TOP, VARIANT, SYSTEM = keep
    s.h = int(y - 30)
    s.save("titlebar-compare.svg")


def empty_window():
    s = S(LIGHT)
    chrome(s, disabled_tools=True, dup=0)
    sidebar(s, books=())
    c = s.c
    cx = SIDE + (W - SIDE) / 2
    s.r(cx - 40, 280, 80, 80, c["btn"], c["line"], rx=18, dash=True)
    s.t(cx, 325, "app icon", 11, c["dim"], "middle")
    s.t(cx, 400, "Open a contacts file to begin", 20, anchor="middle")
    s.t(cx, 426, "vCard, CSV, Excel, LDIF and more. You can also drop files on this window.", 13, c["dim"], "middle")
    s.btn(cx - 50, 446, "Open…", w=100, primary=True)
    s.n(cx + 70, 300, 15)
    status(s, "No address book open")
    s.save("empty.svg")


def filters_window(name="filters.svg", small=False):
    global W, H
    keep = W, H
    if small:
        W, H = 860, TB + 440
    s = S(LIGHT, W, H)
    c = s.c
    chrome(s, filter_count=2, dup=0 if small else 3)
    sidebar(s)
    x, w = SIDE, W - SIDE
    # filter bar: one row per filter; the first dropdown is wide enough for "Number type"
    s.r(x + 1, TOP, w - 1, 118, c["card"])
    s.l(x, TOP + 118, x + w, TOP + 118)
    y = TOP + 12
    for a, b, v, isfield in (("Text", "Does not contain", "lisbon", True), ("Data", "Lacks", "an e-mail address", False)):
        xx = s.btn(x + 14, y, a, w=140, chev=True) + 8
        xx = s.btn(xx, y, b, w=170, chev=True) + 8
        if isfield:
            s.field(xx, y, 260, v)
        else:
            s.btn(xx, y, v, w=260, chev=True)
        s.btn(xx + 268, y, "−", w=30)
        y += 34
    xx = s.btn(x + 14, y + 4, "Add Filter") + 8
    s.btn(xx, y + 4, "Clear Filters")
    s.btn(x + w - 80, y + 4, "Done", w=66)
    s.n(x + w - 96, y + 17, 14)
    lw = 300 if small else 580
    contact_list(s, x, TOP + 119, lw, H - TOP - STAT - 119, rows=[CONTACTS[4]], selected=-1, ticked=(), emails=not small)
    s.l(x + lw, TOP + 119, x + lw, H - STAT)
    no_contact(s, x + lw, TOP + 119)
    status(s, "1 of 6 contacts, unsaved changes", "")
    s.save(name)
    W, H = keep


def no_contact(s, x, top):
    s.t((x + W) / 2, (top + H - STAT) / 2 + 5, "No contact selected", 15, s.c["dim"], "middle")


def work_area_header(s, kicker, title, line, back=None):
    c = s.c
    x = SIDE + 24
    y = TOP + 24
    if back:
        s.btn(x, y - 4, back)
        y += 32
    if kicker:
        s.t(x, y + 10, kicker, 11, c["dim"], bold=True)
        y += 18
    s.t(x, y + 18, title, 20)
    s.t(x, y + 42, line, 13, c["dim"])
    return y + 58


def toolbox_step():
    s = S(LIGHT)
    c = s.c
    chrome(s, disabled_tools=True, open_ok=False)
    sidebar(s)
    x0, x1 = SIDE + 24, W - 24
    y = work_area_header(s, "", "Merge Contacts", "Each line is a set of similar contacts. Ticked sets become one contact.", back="‹ Toolbox")
    s.n(SIDE + 12, TOP + 16, 16)
    s.t(x0, y + 14, "1 of 2 ticked", 12, c["dim"])
    hx = s.btns_right(x1, y, [("Select All", {}), ("Deselect All", {}), ("One at a Time", {})])
    s.n(hx - 10, y - 4, 17)
    y += 36
    s.l(x0, y, x1, y)
    for i, (on, a, b) in enumerate(((True, "Bob Stone", "+ Bob Stone (555-0100)"), (False, "Chen Wei", "+ chen  WEI"))):
        ry = y + 8 + i * 40
        s.tick(x0, ry + 6, on)
        s.avatar(x0 + 34, ry + 13, 11, a.split()[0][0] + a.split()[-1][0])
        s.t(x0 + 54, ry + 18, a, 13)
        s.t(x0 + 190, ry + 18, b, 13, c["dim"])
        rx0 = s.btns_right(x1, ry, [(f"Into {a}", {"w": 180, "chev": True}), ("Preview", {"primary": i == 0}),
                                    ("Edit", {}), ("Delete", {"danger": True})])
    s.n(rx0 - 10, y + 8, 18)
    y += 92
    s.l(x0, y, x1, y)
    # preview of the merged contact, laid out like the details pane
    s.t(x0, y + 22, "MERGED CONTACT, FROM 2", 11, c["dim"], bold=True)
    s.t(x1, y + 22, "+ what the others add", 12, c["acc"], "end")
    s.avatar(x0 + 26, y + 62, 24, "BS")
    s.t(x0 + 60, y + 68, "Bob Stone", 18)
    yy = y + 110
    for k, v, add in (("mobile", "555 0100", False), ("work", "+ 555 0199", True), ("home", "bob@example.org", False), ("birthday", "+ 1975-06-01", True)):
        s.t(x0 + 90, yy, k, 13, c["dim"], "end")
        s.t(x0 + 102, yy, v, 13, c["acc"] if add else c["text"])
        yy += 22
    s.n(x0 + 200, y + 18, 19)
    # footer
    fy = H - STAT - 48
    s.l(SIDE, fy, W, fy)
    s.btn(x1 - 150, fy + 11, "Close", w=70)
    s.btn(x1 - 72, fy + 11, "Merge", w=72, primary=True)
    s.n(x1 - 160, fy + 10, 20)
    status(s, "6 contacts", "")
    s.save("toolbox-step.svg")


def steps_strip(s, y, cur, total=11):
    y = TOP + 6
    c = s.c
    x0, x1 = SIDE + 24, W - 24
    seg = (x1 - x0 - (total - 1) * 4) / total
    for i in range(total):
        col = c["acc"] if i < cur else (c["note"] if False else c["btn"])
        s.r(x0 + i * (seg + 4), y, seg, 6, col, rx=3)


def wizard_step():
    s = S(LIGHT)
    c = s.c
    chrome(s, disabled_tools=True, open_ok=False)
    sidebar(s, books=(("Messy.vcf", 5, True, False),))
    x0, x1 = SIDE + 24, W - 24
    steps_strip(s, TOP + 14, 3)
    s.n(x1 - 4, TOP + 16, 21)
    y = work_area_header(s, "STEP 3 OF 11", "Similar Contacts", "These contacts share a name, a phone number or an e-mail address. Tick the ones to delete.")
    s.t(x0, y + 14, "0 of 2 ticked", 12, c["dim"])
    hx = s.btns_right(x1, y, [("Select All", {}), ("Deselect All", {}), ("One at a Time", {})])
    s.n(hx - 10, y - 4, 17)
    y += 36
    s.l(x0, y, x1, y)
    for i, n in enumerate(("bob stone", "Stone Bob")):
        ry = y + 8 + i * 40
        s.tick(x0, ry + 6)
        s.avatar(x0 + 34, ry + 13, 11, "BS")
        s.t(x0 + 54, ry + 18, n, 13)
        bx = s.btns_right(x1, ry, [("Edit", {}), ("Delete", {"danger": True})])
        s.t(bx - 14, ry + 18, "bob@example.org", 13, c["dim"], "end")
    s.n(x1 - 330, y + 8, 36)
    y += 92
    s.l(x0, y, x1, y)
    fy = H - STAT - 48
    s.l(SIDE, fy, W, fy)
    s.btn(x0, fy + 11, "Cancel Wizard")
    fx = s.btns_right(x1, fy + 11, [("Skip", {}), ("Delete Contacts", {"danger": True, "disabled": True})])
    s.n(fx - 10, fy + 10, 22)
    status(s, "5 contacts", "")
    s.save("wizard-step.svg")


def wizard_preview():
    s = S(LIGHT)
    c = s.c
    chrome(s, disabled_tools=True, open_ok=False)
    sidebar(s, books=(("Messy.vcf", 3, True, False),))
    x0, x1 = SIDE + 24, W - 24
    steps_strip(s, TOP + 14, 11)
    y = work_area_header(s, "BEFORE YOU KEEP THEM", "Changes", "The address book as the wizard leaves it. Pick a contact to see what changed.")
    # show: All / Changed / Deleted  (5 before: 3 kept, all 3 changed; 2 gone)
    bx = x0
    bx = s.btn(bx, y, "All 5") + 6
    bx = s.btn(bx, y, "Changed 3", primary=True) + 6
    bx = s.btn(bx, y, "Deleted 2")
    s.n(bx + 14, y + 2, 23)
    y += 38
    lw = 520
    rows = [("changed", "AG", "Ana García", "was ANA GARCÍA"), ("merged", "BS", "Bob Stone", "+ Stone Bob"),
            ("changed", "I", "info", "name filled in")]
    for i, (k, ini, n, why) in enumerate(rows):
        ry = y + i * 38
        if i == 1:
            s.r(x0 - 4, ry, lw, 36, c["acc"], rx=4)
        mark = {"changed": "●", "merged": "+", "deleted": "−"}[k]
        s.t(x0 + 6, ry + 23, mark, 15, SELTEXT if i == 1 else c["red"] if k == "deleted" else c["acc"], "middle", bold=True)
        s.avatar(x0 + 36, ry + 18, 12, ini)
        s.t(x0 + 58, ry + 23, n, 13, SELTEXT if i == 1 else c["text"])
        s.t(x0 + lw - 16, ry + 23, why, 12, SELTEXT if i == 1 else c["dim"], "end")
    s.n(x0 + 20, y - 4, 24)
    # the chosen contact after the run, with the details pane's header
    px = x0 + lw + 20
    s.l(px - 10, y - 6, px - 10, H - STAT - 60)
    s.t(px + 8, y + 12, "AFTER THE RUN", 11, c["dim"], bold=True)
    s.avatar(px + 40, y + 60, 30, "BS")
    s.t(px + 82, y + 58, "Bob Stone", 20)
    s.t(px + 82, y + 78, "was bob stone; Stone Bob merged in", 12, c["dim"])
    yy = y + 124
    for k, v, add in (("mobile", "555 0100", False), ("mobile", "+ 555 0199", True), ("home", "bob@example.org", False), ("note", "+ met in Lisbon", True)):
        s.t(px + 80, yy, k, 13, c["dim"], "end")
        s.t(px + 92, yy, v, 13, c["acc"] if add else c["text"])
        yy += 22
    s.n(px + 150, y + 8, 25)
    fy = H - STAT - 48
    s.l(SIDE, fy, W, fy)
    s.btn(x0, fy + 11, "Undo All")
    s.btns_right(x1, fy + 11, [("‹ Back", {}), ("Keep Changes", {"primary": True})])
    status(s, "5 contacts before, 3 after", "")
    s.save("wizard-preview.svg")


def wizard_summary():
    s = S(LIGHT)
    c = s.c
    chrome(s, disabled_tools=True, open_ok=False)
    sidebar(s, books=(("Messy.vcf", 3, True, False),))
    x0, x1 = SIDE + 24, W - 24
    y = work_area_header(s, "", "Summary", "The file changes only when you save.")
    # three figures
    for i, (num, lab) in enumerate((("5", "before"), ("3", "after"), ("3", "modified"))):
        bx = x0 + i * 150
        s.r(bx, y, 136, 60, c["card"], c["line"], rx=8)
        s.t(bx + 68, y + 32, num, 24, anchor="middle")
        s.t(bx + 68, y + 50, lab, 12, c["dim"], "middle")
    s.n(x0 + 440, y + 10, 26)
    y += 84
    cols = ["Found", "Deleted", "Merged", "Repaired", "Added"]
    cx = [x0 + 330 + i * 110 for i in range(5)]
    for i, h in enumerate(cols):
        s.t(cx[i], y, h, 12, c["dim"], "end")
    s.n(cx[-1] + 20, y - 4, 27)
    y += 8
    s.l(x0, y, x1, y)
    data = [("Duplicates", None), ("Inner Duplicates", (1, 0, 0, 1, 0)), ("Similar Contacts", "Skipped"),
            ("Merge Contacts", (1, 0, 1, 0, 0)), ("Invalid Contacts", (1, 1, 0, 0, 0)), ("Missing Information", (1, 0, 0, 0, 0)),
            ("Fill In Empty Names", (1, 0, 0, 0, 1)), ("Tidy Names", None), ("Capitalization", (2, 0, 0, 2, 0)),
            ("Country Codes", "Skipped"), ("Simplify Numbers", "Skipped")]
    for i, (n, v) in enumerate(data):
        ry = y + 4 + i * 30
        if i % 2:
            s.r(x0, ry, x1 - x0, 30, c["stripe"])
        s.t(x0 + 8, ry + 20, n, 13, c["dim"] if not isinstance(v, tuple) else c["text"])
        if v is None:
            s.t(cx[0], ry + 20, "nothing found", 12, c["dim"], "end")
        elif v == "Skipped":
            s.t(cx[0], ry + 20, "skipped", 12, c["dim"], "end")
        else:
            for j, val in enumerate(v):
                s.t(cx[j], ry + 20, str(val) if val else "–", 13, c["text"] if val else c["dim"], "end")
    fy = H - STAT - 48
    s.l(SIDE, fy, W, fy)
    s.btn(x0, fy + 11, "Undo All")
    s.btn(x1 - 80, fy + 11, "Done", w=80, primary=True)
    status(s, "3 contacts, unsaved changes", "")
    s.save("wizard-summary.svg")


def editor():
    s = S(LIGHT)
    c = s.c
    chrome(s, disabled_tools=True, open_ok=False)
    sidebar(s)
    lx, lw = SIDE, 360
    # narrower list stays visible beside the editor
    rows = [(a, b, "", "") for a, b, _, _ in CONTACTS]
    cc = s.c
    s.tick(lx + 12, TOP + 9)
    s.t(lx + 74, TOP + 21, "Name ▲", 12, cc["dim"])
    s.l(lx, TOP + 32, lx + lw, TOP + 32)
    for i, (ini, nm, _, _) in enumerate(rows):
        ry = TOP + 33 + i * 36
        if i == 0:
            s.r(lx + 4, ry, lw - 8, 36, cc["acc"], rx=4)
        s.tick(lx + 12, ry + 11)
        s.avatar(lx + 50, ry + 18, 12, ini)
        s.t(lx + 74, ry + 23, nm, 13, SELTEXT if i == 0 else cc["text"])
    s.l(lx + lw, TOP, lx + lw, H - STAT)
    x = lx + lw
    w = W - x
    # pane header: Cancel / Save Contact
    s.t(x + 18, TOP + 30, "Edit Contact", 17)
    s.btn(W - 210, TOP + 12, "Cancel", w=70)
    s.btn(W - 132, TOP + 12, "Save Contact", w=118, primary=True)
    s.n(W - 222, TOP + 12, 28)
    # picture beside the name fields
    y = TOP + 56
    s.avatar(x + 60, y + 50, 40, "AG")
    s.btn(x + 20, y + 100, "Change…", w=80)
    s.n(x + 100, y + 14, 29)
    fx = x + 150
    fw = w - 150 - 20
    pairs = [("Prefix", "", "First name", "Ana"), ("Middle name", "", "Last name", "García"),
             ("Suffix", "", "Nickname", ""), ("Display name", "Ana García", None, None)]
    half = (fw - 20) / 2
    for i, (a, av, b, bv) in enumerate(pairs):
        yy = y + i * 46
        s.t(fx, yy + 10, a, 11, c["dim"])
        if b is None:
            s.field(fx, yy + 14, fw, av, h=24)
        else:
            s.field(fx, yy + 14, half, av, h=24)
            s.t(fx + half + 20, yy + 10, b, 11, c["dim"])
            s.field(fx + half + 20, yy + 14, half, bv, h=24)
    yy = y + len(pairs) * 46 + 4
    bx = s.btn(fx, yy, "Flatten", disabled=True) + 6
    s.btn(bx, yy, "Split")
    y = yy + 40
    # repeatable groups, each with its own + Add
    groups = [
        ("PHONES", [["mobile ▾", "+34 600 111 222", "+34 ▾"]], "Add Phone"),
        ("E-MAILS", [["home ▾", "ana@example.org"]], "Add E-mail"),
        ("INSTANT MESSAGING", [["Signal ▾", "ana.garcia"]], "Add Account Name"),
        ("ORGANIZATIONS", [["Acme", "Sales", "Manager"]], "Add Organization"),
        ("RELATIVES", [["sister ▾", "Lucía García"]], "Add Relative"),
    ]
    for g, (head, rows_, add) in enumerate(groups):
        s.t(x + 18, y + 12, head, 11, c["dim"], bold=True)
        y += 20
        for r_ in rows_:
            xx = x + 18
            widths = {3: [110, w - 18 - 110 - 90 - 36 - 30, 90], 2: [110, w - 18 - 110 - 36 - 24]}[len(r_)]
            if head == "ORGANIZATIONS":
                widths = [(w - 36 - 50) / 3] * 3
            for k, v in enumerate(r_):
                s.field(xx, y, widths[k], v, h=24)
                xx += widths[k] + 6
            s.btn(xx, y - 1, "−", w=28, h=26)
            y += 30
        s.t(x + 18, y + 12, "+ " + add, 12, c["acc"])
        y += 26
        if head == "INSTANT MESSAGING":
            s.n(x + 190, y - 70, 30)
        if head == "ORGANIZATIONS":
            s.n(x + 170, y - 70, 31)
        if head == "RELATIVES":
            s.n(x + 120, y - 70, 32)
    # the next group runs on under the status line: the pane scrolls
    s.t(x + 18, y + 12, "ADDRESSES", 11, c["dim"], bold=True)
    s.field(x + 18, y + 20, 110, "home ▾", h=24)
    s.field(x + 134, y + 20, w - 134 - 54, "Calle Mayor 1", h=24)
    s.r(W - 8, TOP + 56, 4, 220, c["line"], rx=2)
    status(s, "6 contacts", "")
    s.save("editor.svg")


def copy_to():
    s = S(LIGHT)
    c = s.c
    chrome(s)
    sidebar(s)
    contact_list(s, SIDE, TOP, 580, H - TOP - STAT, selected=0, ticked=(1, 5))
    s.l(SIDE + 580, TOP, SIDE + 580, H - STAT - 44)
    details(s, SIDE + 580, TOP, W - SIDE - 580, H - TOP - STAT - 44)
    status(s, "6 contacts, 2 ticked, unsaved changes", "")
    # dialog near the top, light veil (not a heavy dim); it ends at its last line
    s.r(0, 0, W, H, "#000000")
    s.o[-1] = s.o[-1].replace('fill="#000000"', 'fill="#000000" fill-opacity="0.2"')
    dx, dy, dw, dh = W / 2 - 210, TOP + 16, 420, 234
    s.r(dx, dy, dw, dh, c["card"], c["line"], rx=12)
    s.t(dx + 24, dy + 36, "Copy 2 Contacts To", 17)
    s.n(dx + dw - 24, dy + 30, 33)
    yy = dy + 60
    for i, (n, ro) in enumerate((("Work.csv", False), ("Old phone.vcf", True), ("New Address Book", False))):
        s.circ(dx + 34, yy + 8, 7, c["field"], c["dim"])
        if i == 0:
            s.circ(dx + 34, yy + 8, 3.5, c["acc"])
        s.t(dx + 50, yy + 13, n + ("  (read-only)" if ro else ""), 13, c["dim"] if ro else c["text"])
        yy += 32
    s.t(dx + 24, yy + 12, "Family.vcf keeps them; Move To takes them out of it.", 12, c["dim"])
    s.btn(dx + dw - 190, yy + 32, "Cancel", w=76)
    s.btn(dx + dw - 106, yy + 32, "Copy", w=82, primary=True)
    s.save("copy-to.svg")


TOOLS = [
    ("DUPLICATES AND MERGING", [("Duplicates", "Delete identical contacts"),
                                ("Inner Duplicates", "Remove values repeated inside a contact"),
                                ("Similar Contacts", "Find contacts that are probably the same person"),
                                ("Merge Contacts", "Join similar contacts into one"),
                                ("Merge by Hand", "Pick the contacts to join yourself")]),
    ("REPAIRS", [("Invalid Contacts", "Find contacts that look wrong"),
                 ("Missing Information", "Find contacts without a name or a way to reach them"),
                 ("Fill In Empty Names", "Name contacts that have none"),
                 ("Tidy Names", "Join every name into the Name field, or split it into parts"),
                 ("Tidy Business and Job Names", "Put spaces between words written together, LikeThis"),
                 ("Capitalization", "Fix names in all capitals or all small letters"),
                 ("Country Codes", "Put a country code in front of numbers that have none"),
                 ("Simplify Numbers", "Strip spaces and punctuation from phone numbers"),
                 ("Search and Replace", "Replace a text in all contacts")]),
    ("OVERVIEW", [("Number Types", "See which numbers are mobile, fixed or business lines"),
                  ("Check Numbers", "Open each number in WhatsApp or Telegram and record the answer")]),
    ("MASS DELETE", [("Delete Contacts", "Delete the contacts you tick"),
                     ("Delete Data", "Delete one kind of data from the contacts you tick")]),
]


def toolbox():
    s = S(LIGHT)
    c = s.c
    chrome(s, disabled_tools=True, open_ok=False)
    sidebar(s)
    x0, x1 = SIDE + 24, W - 24
    y = work_area_header(s, "", "Toolbox", "Each cleaning tool shows what it would change before anything happens.")
    s.n(SIDE + 12, TOP + 16, 16)
    y -= 6
    for head, tools in TOOLS:
        s.t(x0, y + 14, head, 11, c["dim"], bold=True)
        y += 20
        for i, (name, line) in enumerate(tools):
            if i % 2:
                s.r(x0 - 6, y, x1 - x0 + 12, 24, c["stripe"], rx=4)
            s.t(x0 + 4, y + 17, name, 13)
            if name == "Number Types":
                s.n(x0 + 198, y + 12, 43)
            if name == "Check Numbers":
                s.n(x0 + 198, y + 12, 46)
            s.t(x0 + 214, y + 17, line, 13, c["dim"])
            s.t(x1 - 6, y + 17, "›", 16, c["dim"], "end")
            y += 24
        y += 4
    s.n(x0 + 198, TOP + 112, 34)
    fy = H - STAT - 48
    s.l(SIDE, fy, W, fy)
    s.btns_right(x1, fy + 11, [("Close", {})])
    status(s, "6 contacts", "")
    s.save("toolbox.svg")


WIZ = ["Duplicates", "Inner Duplicates", "Similar Contacts", "Merge Contacts", "Invalid Contacts", "Missing Information",
       "Fill In Empty Names", "Tidy Names", "Capitalization", "Country Codes", "Simplify Numbers"]


def wizard_start():
    s = S(LIGHT)
    c = s.c
    chrome(s, disabled_tools=True, open_ok=False)
    sidebar(s, books=(("Messy.vcf", 5, True, False),))
    x0, x1 = SIDE + 24, W - 24
    steps_strip(s, TOP + 14, 0)
    y = work_area_header(s, "", "Optimization Wizard", "Goes through the ticked steps one after another; you can undo the whole run at the end.")
    s.t(x0, y + 14, "11 of 11 ticked", 12, c["dim"])
    hx = s.btns_right(x1, y, [("Select All", {}), ("Deselect All", {})])
    s.n(hx - 10, y - 4, 17)
    y += 36
    s.l(x0, y, x1, y)
    lines = dict(l for _, t in TOOLS for l in t)
    for i, name in enumerate(WIZ):
        ry = y + 6 + i * 30
        if i % 2:
            s.r(x0 - 6, ry, x1 - x0 + 12, 30, c["stripe"], rx=4)
        s.tick(x0, ry + 8, True)
        s.t(x0 + 26, ry + 20, name, 13)
        s.t(x0 + 210, ry + 20, lines[name], 13, c["dim"])
    s.n(x0 + 190, y + 12, 35)
    fy = H - STAT - 48
    s.l(SIDE, fy, W, fy)
    s.btns_right(x1, fy + 11, [("Cancel", {}), ("Start", {"primary": True})])
    status(s, "5 contacts", "")
    s.save("wizard-start.svg")


# ---------- number types (invented names and numbers; counts in realistic proportions) ----------

NT_BOOK = (("Phone.vcf", 612, True, False),)
NT_TYPES = [("Mobile", 528, "Numbers in a range used only for mobile phones."),
            ("Fixed Line", 28, "Numbers in a range used only for fixed lines."),
            ("Fixed or Mobile", 16, "The US, Canada and a few more countries share one range for both, so it can't be told."),
            ("Business Line", 2, "Toll-free, shared-cost, premium-rate and company-wide numbers."),
            ("Internet", 5, "Numbers in a range used for calls over the internet (VoIP)."),
            ("Other", 0, "Pager, voicemail and personal numbers."),
            ("Unknown", 5, "Not a valid number in its country, or no country to read it by.")]
# answers recorded per type: yes, no (the rest of the count is not checked); 37 in all
NT_ANSWERS = {"Mobile": (31, 3), "Fixed Line": (1, 1), "Fixed or Mobile": (0, 1)}
NT_ROW_ANSWERS = {"+506 8300 0101": "yes", "8300 0102": "yes", "+506 7000 0103": "yes", "+506 6000 0104": "no",
                  "+506 8300 0105": "yes", "+506 8300 0106": "yes"}
NT_MOBILE = [("Adriana Solano", "+506 8300 0101"), ("Alonso Brenes", "8300 0102"), ("Andrea Quirós", "+506 7000 0103"),
             ("Beatriz Mora", "+506 6000 0104"), ("Bernal Ugalde", "+506 8300 0105"), ("Carla Esquivel and 1 other", "+506 8300 0106"),
             ("Dana Müller", "+49 170 0000108"), ("Daniel Chaves", "8300-0107"), ("Elena Vargas", "+506 7000 0109"),
             ("Esteban Rojas", "+506 8300 0110"), ("Fabiola Campos", "+506 6000 0111"), ("Gabriel Zúñiga", "+506 8300 0112"),
             ("Gloria Araya", "+506 8300 0113"), ("Hugo Ledezma", "+506 7000 0114")]
NT_BUSINESS = [("Banco Ejemplo", "+506 800 000 0101"), ("Seguros Ejemplo", "+1 800 555 0102")]


def hover(s, x, y, lines):
    w = max(text_w(t, 12) for t in lines) + 20
    h = 12 + 17 * len(lines)
    s.r(x, y, w, h, s.c["card"], s.c["line"], rx=6)
    for i, t in enumerate(lines):
        s.t(x + 10, y + 19 + i * 17, t, 12)


NT_TELEGRAM = {"Mobile": (7, 3), "Fixed Line": (0, 1), "Fixed or Mobile": (0, 1)}
NT_ROW_TELEGRAM = {"+506 8300 0101": "yes", "8300 0102": "no", "+506 7000 0103": "yes"}


def number_types(kind, rows, out, types=NT_TYPES, tip=None, svc="WhatsApp", c=LIGHT):
    s = S(c)
    c = s.c
    chrome(s, disabled_tools=True, open_ok=False, dup=0)
    sidebar(s, books=NT_BOOK if rows else (("New.vcf", 3, True, False),), unsaved=False)
    x0, x1 = SIDE + 24, W - 24
    y = work_area_header(s, "", "Number Types", "The type is told from the number alone; whether it is on WhatsApp is the answer you recorded. Nothing is changed here.", back="‹ Toolbox")
    s.n(SIDE + 12, TOP + 16, 16)
    # the limit, said plainly and always shown
    s.t(x0, y + 4, "A shop or office on an ordinary mobile or fixed number can't be told apart from a person.", 13, c["dim"])
    s.n(x0 + 560, y, 40)
    y += 20
    s.t(x0, y + 4, "Not on WhatsApp is no proof that a number is dead, least of all in the USA; on WhatsApp doesn't show whose it is.", 13, c["dim"])
    s.n(x0 + 690, y, 52)
    y += 20
    s.t(x0, y + 4, "The same for Telegram, where not found may also mean that the person hides from being found by number.", 13, c["dim"])
    y += 20
    if not rows:
        s.t(SIDE + (W - SIDE) / 2, 400, "No phone numbers in this address book", 15, c["dim"], "middle")
        s.n(SIDE + (W - SIDE) / 2 + 160, 395, 37)
    else:
        s.t(x0, y + 18, "Numbers without a country code are from", 13, c["text"])
        bx = x0 + text_w("Numbers without a country code are from") + 22
        s.btn(bx, y, "Costa Rica (+506)", w=210, chev=True)
        s.n(bx + 224, y + 13, 38)
        cx = s.btns_right(x1, y, [("Check Numbers", {})])
        s.n(cx - 14, y + 13, 46)
    y += 42
    fy = H - STAT - 48
    if rows:
        s.l(x0, y, x1, y)
        # left: the types with their counts; right: the numbers of the chosen one
        lw = 360
        cols = (x0 + 178, x0 + 226, x0 + 264, x0 + lw - 24)
        s.t(x0 + 6, y + 35, "TYPES", 11, c["dim"], bold=True)
        s.n(x0 + 60, y + 31, 37)
        s.btn(cols[0] + 16, y + 3, f"On {svc}", w=134, h=20, chev=True)
        s.n(x0 + lw - 14, y + 11, 47)
        for cx, h in zip(cols, ("All", "Yes", "No", "Not Checked")):
            s.t(cx, y + 35, h, 11, c["dim"], "end")
        ty = y + 42
        for name, cnt, _ in types:
            if name == kind:
                s.r(x0, ty, lw - 14, 28, c["acc"], rx=5)
            col = SELTEXT if name == kind else c["text"] if cnt else c["dim"]
            s.t(x0 + 12, ty + 19, name, 13, col)
            yes, no = (NT_ANSWERS if svc == "WhatsApp" else NT_TELEGRAM).get(name, (0, 0))
            for cx, v in zip(cols, (cnt, yes, no, cnt - yes - no)):
                s.t(cx, ty + 19, str(v) if v or cx == cols[0] else "–", 13, SELTEXT if name == kind else c["dim"], "end")
            ty += 30
        s.l(x0 + lw, y, x0 + lw, fy)
        rx = x0 + lw + 14
        line = dict((n, l) for n, _, l in types)[kind]
        s.t(rx + 6, y + 24, kind.upper(), 11, c["dim"], bold=True)
        s.t(rx + 6, y + 44, line, 12, c["dim"])
        s.n(min(rx + 22 + text_w(line, 12), x1 - 14), y + 48, 44)
        s.btn(x1 - 160, y + 10, "Any answer", w=148, chev=True)
        s.n(x1 - 172, y + 10, 48)
        ry = y + 54
        n = 0
        for name, num in rows:
            if ry + 30 > fy:
                break
            if n % 2:
                s.r(rx, ry, x1 - rx - 12, 30, c["stripe"], rx=4)
            if tip == n:
                s.r(rx, ry, x1 - rx - 12, 30, c["btn"], rx=4)
            s.t(rx + 6, ry + 20, name, 13)
            s.t(rx + 230, ry + 20, num, 13, c["dim"])
            ans = (NT_ROW_ANSWERS if svc == "WhatsApp" else NT_ROW_TELEGRAM).get(num)
            s.t(rx + 400, ry + 20, {"yes": f"on {svc}", "no": "not found on Telegram" if svc == "Telegram" else "not on WhatsApp"}.get(ans, ""), 12, c["dim"])
            s.t(x1 - 22, ry + 20, "›", 16, c["dim"], "end")
            ry += 30
            n += 1
        s.n(x1 - 50, y + 54 + 15, 39)
        if n < dict((a, b) for a, b, _ in types)[kind]:
            s.r(x1 - 6, y + 54, 4, 60, c["line"], rx=2)
        if tip is not None:
            hover(s, rx + 230, y + 54 + 30 * len(rows) + 8, ["Toll-free line, Costa Rica", "Saved in Banco Ejemplo as work", "Not checked on WhatsApp or Telegram", "Click to go to the contact"])
    s.r(SIDE + 1, fy, W - SIDE - 1, 48, c["bg"])
    s.l(SIDE, fy, W, fy)
    s.btn(x1 - 80, fy + 11, "Close", w=80)
    s.n(x1 - 92, fy + 12, 20)
    status(s, "612 contacts" if rows else "3 contacts", "")
    s.save(out)


def number_types_small(out):
    """Number Types in the smallest window, showing the Telegram answers."""
    global W, H
    keep = W, H
    W, H = 860, TB + 440
    s = S(LIGHT, W, H)
    c = s.c
    chrome(s, disabled_tools=True, open_ok=False, dup=0)
    sidebar(s, books=NT_BOOK, unsaved=False)
    x0, x1 = SIDE + 12, W - 12
    bx = s.btn(x0, TOP + 8, "‹ Toolbox")
    s.t(bx + 10, TOP + 27, "Number Types", 16)
    s.t(x0, TOP + 51, "Told from the number alone. A No is no proof that it is dead, a Yes doesn't show whose it is.", 13, c["dim"])
    s.t(x0, TOP + 68, "In Telegram, not found may also mean that the person hides from being found by number.", 13, c["dim"])
    s.n(x1 - 8, TOP + 62, 52)
    y = TOP + 78
    s.t(x0, y + 18, "Numbers without a country code are from", 13)
    s.btn(x0 + 252, y, "Costa Rica (+506)", w=170, chev=True)
    s.n(x0 + 434, y + 13, 38)
    cx = s.btns_right(x1, y, [("Check Numbers", {})])
    s.n(cx - 12, y + 13, 46)
    y += 34
    s.l(x0, y, x1, y)
    fy = H - STAT - 40
    lw = 330
    cols = (x0 + 158, x0 + 200, x0 + 236, x0 + lw - 22)
    s.t(x0 + 6, y + 35, "TYPES", 11, c["dim"], bold=True)
    s.n(x0 + 58, y + 31, 37)
    s.btn(cols[0] + 8, y + 4, "On Telegram", w=130, h=20, chev=True)
    s.n(cols[0] - 8, y + 14, 47)
    for cx, h in zip(cols, ("All", "Yes", "No", "Not Checked")):
        s.t(cx, y + 37, h, 11, c["dim"], "end")
    for i, (name, cnt, _) in enumerate(NT_TYPES):
        ty = y + 44 + i * 26
        if ty + 26 > fy - 2:
            break
        on = i == 0
        if on:
            s.r(x0, ty, lw - 14, 25, c["acc"], rx=5)
        yes, no = NT_TELEGRAM.get(name, (0, 0))
        s.t(x0 + 10, ty + 18, name, 13, SELTEXT if on else c["text"] if cnt else c["dim"])
        for cx, v in zip(cols, (cnt, yes, no, cnt - yes - no)):
            s.t(cx, ty + 18, str(v) if v or cx == cols[0] else "–", 13, SELTEXT if on else c["dim"], "end")
    s.r(x0 + lw - 10, y + 44, 4, 70, c["dim"], rx=2)
    s.l(x0 + lw, y, x0 + lw, fy)
    rx = x0 + lw + 10
    s.t(rx, y + 24, "MOBILE", 11, c["dim"], bold=True)
    s.btn(x1 - 130, y + 6, "Any answer", w=130, chev=True)
    s.n(x1 - 142, y + 19, 48)
    s.t(rx, y + 48, "Numbers in a range used only for mobile phones.", 12, c["dim"])
    for i, (name, num) in enumerate(NT_MOBILE[:5]):
        ry = y + 56 + i * 26
        if ry + 26 > fy - 2:
            break
        if i % 2:
            s.r(rx - 4, ry, x1 - rx - 4, 25, c["stripe"], rx=4)
        s.t(rx, ry + 18, name, 13)
        s.t(rx + 122, ry + 18, num, 13, c["dim"])
        s.t(x1 - 14, ry + 18, "›", 16, c["dim"], "end")
    s.n(x1 - 34, y + 69, 39)
    s.r(x1 - 4, y + 56, 4, 40, c["dim"], rx=2)
    s.l(SIDE, fy, W, fy)
    s.btn(x1 - 80, fy + 7, "Close", w=80)
    s.n(x1 - 92, fy + 20, 20)
    status(s, "612 contacts", "")
    s.save(out)
    W, H = keep


def initials(name):
    words = name.split()
    return words[0][0] + (words[1][0] if len(words) > 1 else "")


NT_LIST = [(initials(n), n.split(" and ")[0], p, "") for n, p in NT_MOBILE[4:]] + [
    ("IC", "Ignacio Calvo", "+506 8300 0115", "ignacio@example.org"), ("LM", "Laura Monge", "8300 0116", ""),
    ("ML", "Mario Lizano", "+506 8300 0130", "mario@example.org"), ("NS", "Natalia Segura", "+506 7000 0117", ""),
    ("ÓB", "Óscar Blanco", "+506 8300 0118", "oscar@example.org"), ("PA", "Paula Alfaro", "+506 6000 0119", ""),
    ("RC", "Roberto Coto", "+506 8300 0120", ""), ("TS", "Teresa Soto", "+506 2200 0140", "")]
NT_FIXED = [(initials(n), n, p, e) for n, p, e in (
    ("Bufete Cedros", "+506 2200 0151", ""), ("Clínica Ejemplo", "+506 2200 0152", "citas@example.org"),
    ("Doña Sonia", "2200 0153", ""), ("Ebais Ejemplo", "+506 2200 0154", ""), ("Familia Mora", "+506 2200 0155", ""),
    ("Hotel Ejemplo", "+506 2200 0156", "hotel@example.org"), ("Librería Ejemplo", "2200-0157", ""),
    ("Mario Lizano", "+506 8300 0130", "mario@example.org"), ("Mecánica Ejemplo", "+506 2200 0158", ""),
    ("Óptica Ejemplo", "+506 2200 0159", ""), ("Panadería Ejemplo", "+506 2200 0160", ""),
    ("Rosa Méndez", "+506 2200 0161", ""), ("Salón Ejemplo", "2200 0162", ""), ("Teresa Soto", "+506 2200 0140", ""),
    ("Veterinaria Ejemplo", "+506 2200 0163", ""), ("Zapatería Ejemplo", "+506 2200 0164", ""))]


# one contact's numbers, the same in every picture: label, number, type (none where the label says it), small line, answer, date
NT_MARIO = [("mobile", "+506 8300 0130", "", "", "yes", "2026-11-30"),
            ("home", "+506 2200 0131", "fixed line", "", "no", "2026-11-30"),
            ("work", "+506 8300 0132", "mobile", "also in Ana Lizano", "yes", "2026-10-02"),
            ("work", "8300 0135", "mobile", "opens +506 8300 0135", "", ""),
            ("other", "+1 212 555 0134", "fixed or mobile", "", "", "")]


NT_MARIO_TG = [("yes", "2026-11-30"), ("no", "2026-11-30"), ("", ""), ("", ""), ("", "")]


def number_details():
    """The details pane with each number's type."""
    s = S(LIGHT)
    c = s.c
    chrome(s, dup=0)
    sidebar(s, books=NT_BOOK, unsaved=False)
    lx, lw = SIDE, 560
    contact_list(s, lx, TOP, lw, H - TOP - STAT, rows=NT_LIST,
                 selected=12)
    x = lx + lw
    s.l(x, TOP, x, H - STAT)
    s.btn(W - 150, TOP + 14, "Edit", w=60)
    s.btn(W - 82, TOP + 14, "Delete", w=66, danger=True)
    s.avatar(x + 52, TOP + 80, 34, "ML")
    s.n(x + 90, TOP + 54, 10)
    s.t(x + 100, TOP + 78, "Mario Lizano", 22)
    s.t(x + 100, TOP + 100, "Ventas, Ferretería Ejemplo", 13, c["dim"])
    yy = TOP + 138
    w = W - x
    s.t(x + 14, yy, "PHONES", 11, c["dim"], bold=True)
    s.n(x + 82, yy - 4, 41)
    s.n(W - 60, yy - 4, 49)
    s.n(W - 24, yy - 4, 63)
    yy += 24
    for i, (k, v, typ, _, wa, _) in enumerate(NT_MARIO):
        said = " · ".join(z for z in (typ, {"yes": "on WhatsApp", "no": "not on WhatsApp"}.get(wa, "")) if z)
        tg = {"yes": "on Telegram", "no": "not found on Telegram"}.get(NT_MARIO_TG[i][0], "")
        phone_row(s, x, w, yy, k, v, said, tg, underline=i == 1)
        yy += 32
    hover(s, x + 92, yy - 10, ["Fixed line, Costa Rica", "Not on WhatsApp, recorded 2026-11-30", "Not found on Telegram, recorded 2026-11-30:", "the person may only hide from being found by number", "Neither is proof that the number is dead"])
    yy += 30
    yy += 84
    for head, rows in (("E-MAILS", [("work", "mario@example.org")]), ("OTHER DETAILS", [("groups", "Proveedores")])):
        s.t(x + 14, yy, head, 11, c["dim"], bold=True)
        yy += 22
        for k, v in rows:
            s.t(x + 80, yy, k, 13, c["dim"], "end")
            s.t(x + 92, yy, v, 13)
            yy += 22
        yy += 12
    status(s, "612 contacts", "")
    s.save("number-types-details.svg")


NT_NOT_TG = [(initials(n), n, p, "") for n, p in (
    ("Alonso Brenes", "8300 0102"), ("Jorge Salas", "+506 7000 0121"), ("Mario Lizano", "+506 8300 0130"),
    ("Nora Pine", "+1 212 555 0136"), ("Paula Alfaro", "+506 6000 0119"))]


def number_filter(kind="Number type", chosen=1, rows=NT_FIXED, found=26, ref=42, out="number-types-filter.svg", vals=(
        "a mobile number", "a fixed line", "a fixed or mobile number", "a business line", "an internet number",
        "another kind of number", "an unknown number")):
    """The filter bar with a filter by number type or WhatsApp answer, its value list open."""
    s = S(LIGHT)
    c = s.c
    chrome(s, filter_count=1, dup=0)
    sidebar(s, books=NT_BOOK, unsaved=False)
    x, w = SIDE, W - SIDE
    s.r(x, TOP, w, 84, c["card"])
    s.l(x, TOP + 84, x + w, TOP + 84)
    y = TOP + 12
    xx = s.btn(x + 14, y, kind, w=140, chev=True) + 8
    xx = s.btn(xx, y, "Has", w=170, chev=True) + 8
    vx = xx
    s.btn(xx, y, vals[chosen], w=260, chev=True)
    s.btn(xx + 268, y, "−", w=30)
    s.n(xx + 316, y + 13, ref)
    xx = s.btn(x + 14, y + 38, "Add Filter") + 8
    s.btn(xx, y + 38, "Clear Filters")
    s.btn(x + w - 80, y + 38, "Done", w=66)
    contact_list(s, x, TOP + 85, 600, H - TOP - STAT - 85, rows=rows, selected=-1)
    s.l(x + 600, TOP + 85, x + 600, H - STAT)
    no_contact(s, x + 600, TOP + 85)
    # the open value list, the same words in the same order as the view
    s.r(vx, y + 30, 260, 12 + 28 * len(vals), c["bg"], c["line"], rx=6)
    for i, v in enumerate(vals):
        yy = y + 36 + i * 28
        if i == chosen:
            s.r(vx + 5, yy, 250, 28, c["acc"], rx=4)
        s.t(vx + 14, yy + 19, v, 13, SELTEXT if i == chosen else c["text"])
    status(s, f"{found} of 612 contacts", "")
    s.save(out)


# ---------- checking numbers on WhatsApp and Telegram ----------

NT_NOT_ON = [(initials(n), n, p, "") for n, p in (
    ("Beatriz Mora", "+506 6000 0104"), ("Jorge Salas", "+506 7000 0121"), ("Mario Lizano", "+506 8300 0130"),
    ("Nora Pine", "+1 212 555 0136"), ("Víctor Arce", "+506 6000 0123"))]


def check_numbers(out, state="main", small=False, c=LIGHT):
    global W, H
    full = W, H
    if small:
        W, H = 860, TB + 440          # the smallest window; the title bar is the system's and comes on top of the 440
    s = S(c, W, H)
    done, gone, nocode = state == "done", state == "delete", state == "country"
    chrome(s, disabled_tools=True, open_ok=False, dup=0)
    sidebar(s, books=NT_BOOK, unsaved=gone)
    x0, x1 = SIDE + (12 if small else 24), W - (12 if small else 24)
    total = 583 if gone else 584
    wa, tg = (579, 579) if done else (36, 11) if gone else (37, 12)
    unopen = 24 if nocode else 5
    country = "Choose a country" if nocode else "Costa Rica (+506)"
    count = "4 numbers: WhatsApp 2, Telegram 1" if gone else "5 numbers: WhatsApp 3, Telegram 2"
    back = "‹ Number Types"
    if small:
        bx = s.btn(x0, TOP + 8, back)
        s.t(bx + 10, TOP + 27, "Check Numbers", 16)
        s.t(x1, TOP + 26, f"WhatsApp {wa}, Telegram {tg} of {total}", 13, c["text"], "end")
        s.n(x1 - 240, TOP + 21, 51)
        s.t(x0, TOP + 51, "No is no proof that a number is dead, least of all in the USA; Yes doesn't show whose it is.", 13, c["dim"])
        s.t(x0, TOP + 68, "In Telegram, No may also mean that the person hides from being found by number.", 13, c["dim"])
        s.n(x1 - 8, TOP + 62, 52)
        s.l(x0, TOP + 77, x1, TOP + 77)
        s.t(x0, TOP + 100, "Mario Lizano", 16)
        s.t(x0 + 100, TOP + 100, count, 12, c["dim"])
        s.n(x0 + 306, TOP + 95, 53)
        s.t(x1 - 178, TOP + 100, "No code:", 12, c["dim"], "end")
        s.btn(x1 - 172, TOP + 82, country, w=172, chev=True)
        s.n(x1 - 240, TOP + 95, 38)
        y = TOP + 112
    else:
        y = work_area_header(s, "", "Check Numbers", "You open a number in WhatsApp and record what it shows. The app itself asks WhatsApp nothing.", back=back)
        s.n(SIDE + 12, TOP + 16, 16)
        for k, (svc, n) in enumerate((("WhatsApp", wa), ("Telegram", tg))):
            yy = TOP + 22 + k * 20
            s.t(x1 - 136, yy + 5, f"{svc} {n} of {total}", 12, c["text"], "end")
            s.r(x1 - 126, yy - 2, 126, 6, c["btn"], rx=3)
            s.r(x1 - 126, yy - 2, 126 * n / total, 6, c["acc"], rx=3)
        s.t(x1, TOP + 70, f"{unopen} can't be opened", 12, c["dim"], "end")
        s.n(x1 - 264, TOP + 32, 51)
        # the limits, always in sight
        s.t(x0, y + 4, "No is no proof that a number is dead, least of all in the USA, where many people don't use WhatsApp.", 13, c["dim"])
        s.t(x0, y + 22, "Yes shows that the number is in use, not whose it is.", 13, c["dim"])
        s.t(x0, y + 40, "The same for Telegram, where No may also mean that the person hides from being found by number.", 13, c["dim"])
        s.n(x0 + 650, y, 52)
        y += 52
        s.t(x0, y + 18, "Numbers without a country code are from", 13)
        bx = x0 + text_w("Numbers without a country code are from") + 22
        s.btn(bx, y, country, w=210, chev=True)
        s.n(bx + 224, y + 13, 38)
        y += 36
        s.l(x0, y, x1, y)
        if not done:
            s.avatar(x0 + 24, y + 28, 20, "ML")
            s.t(x0 + 58, y + 26, "Mario Lizano", 18)
            s.t(x0 + 58, y + 44, "Ventas, Ferretería Ejemplo", 12, c["dim"])
            s.t(x1, y + 28, count, 12, c["dim"], "end")
            s.n(x0 + 190, y + 20, 53)
        y += 54
    fy = H - STAT - (40 if small else 46)
    bottom = fy - (0 if small else 28)                     # the keys line
    line_y = bottom - 32                                   # the Deleted line, outside the scrolling rows
    rows_end = line_y if gone else bottom
    if done:
        mid = SIDE + (W - SIDE) / 2
        s.t(mid, 420, "Nothing left to check", 20, anchor="middle")
        s.t(mid, 448, "WhatsApp: 534 yes, 45 no", 13, c["dim"], "middle")
        s.t(mid, 468, "Telegram: 212 yes, 367 no", 13, c["dim"], "middle")
        s.t(mid, 488, "5 that can't be opened", 13, c["dim"], "middle")
    else:
        rows = [a + b for a, b in zip(NT_MARIO, NT_MARIO_TG)]
        cur = 4 if nocode else 3
        if gone:
            del rows[1]
            cur = 2
        if small and not gone:
            rows, cur = rows[1:], 2        # scrolled so the current number is whole
        step, hh = (59, 25) if small else (61, 25)
        ox, ax0 = (x0 + 196, x0 + 354) if small else (x0 + 290, x0 + 456)
        s.o.append(f'<clipPath id="rows"><rect x="{SIDE}" y="{y - 8}" width="{W - SIDE}" height="{rows_end - y + 8}"/></clipPath><g clip-path="url(#rows)">')
        for i, (lab, num, typ, sub, ans, date, tans, tdate) in enumerate(rows):
            ry = y + i * step
            if ry + 4 > rows_end:
                break
            if i == cur:
                s.r(x0 - 6, ry, x1 - x0 + 12, step - 1, c["acc"], rx=5)
                s.o[-1] = s.o[-1].replace("/>", ' fill-opacity="0.18"/>')
                s.r(x0 - 6, ry, 3, step - 1, c["acc"])
            elif i % 2:
                s.r(x0 - 6, ry, x1 - x0 + 12, step - 1, c["stripe"], rx=5)
            why = nocode and not num.startswith("+")
            if why:
                sub, typ = "", "unknown type"
            s.t(x0 + 48, ry + 21, lab, 13, c["dim"], "end")
            s.t(x0 + 58, ry + 21, num, 13)
            if sub:
                s.t(x0 + 58, ry + 39, sub, 11, c["dim"])
            if not small:
                s.t(x0 + 190, ry + 21, typ, 12, c["dim"])
            s.r(x1 - 26, ry + 4, 26, hh, c["btn"], rx=6)
            s.l(x1 - 18, ry + 4 + hh / 2, x1 - 8, ry + 4 + hh / 2, c["red"], 2)
            if why:
                s.t(ox, ry + 21, "No country code: choose a country above to open it", 12)
                s.n(ox + 320, ry + 18, 57)
                continue
            for k, (svc, a, d) in enumerate((("WhatsApp", ans, date), ("Telegram", tans, tdate))):
                by = ry + 4 + k * (hh + 2)
                s.btn(ox, by, f"Open in {svc}", w=150, h=hh)
                for j, word in enumerate(("Yes", "No")):
                    s.btn(ax0 + j * 52, by, word, w=50, h=hh, primary=word.lower() == a)
                s.t(ax0 + 118, by + 17, d if not small or text_w(d, 12) < 90 else "", 12, c["dim"])
        s.o.append("</g>")
        s.n(ox - 2, y + 4, 54)
        s.n(ox - 2, y + 4 + hh + 12, 59)
        s.n(ax0 - 2, y + 4, 55)
        s.n(x1 - 28, y + 4, 56)
        if y + len(rows) * step > rows_end or (small and not gone):
            s.r(x1 + 5, y + (40 if small and not gone else 2), 4, 90, c["dim"], rx=2)
        if gone:
            s.r(SIDE + 1, line_y, W - SIDE - 1, 32, c["bg"])
            s.l(x0, line_y, x1, line_y)
            s.t(x0 + (14 if small else 58), line_y + 22, "Deleted +506 2200 0131", 13, c["dim"])
            s.btn(ox, line_y + 4, "Put Back", h=25)
            s.n(ox + btn_w("Put Back") + 16, line_y + 18, 56)
    if not small and not done:
        kx = x0
        for k, lab in (("↑ ↓", "number"), ("O", "open"), ("Y", "yes"), ("N", "no"), ("C", "take back"), ("⇧ with O Y N C", "Telegram"),
                       ("←", "previous"), ("→", "next unchecked"), ("⌘Z", "undo")):
            s.t(kx, fy - 10, k, 12, c["text"], bold=True)
            kx += text_w(k, 12) + (16 if k[0] in "⇧⌘←→" else 8)
            s.t(kx, fy - 10, lab, 12, c["dim"])
            kx += text_w(lab, 12) + 16
        s.n(kx + 10, fy - 14, 58)
    s.l(SIDE, fy, W, fy)
    by = fy + (7 if small else 10)
    ux = s.btn(x0, by, "Undo")
    s.n(ux + 14, by + 13, 60)
    s.t(ux + 30, by + 17, "Next:", 13, c["dim"])
    ux = s.btn(ux + 66, by, "Both" if done else "WhatsApp", w=108, chev=True)
    s.n(ux + 14, by + 13, 64)
    bx = s.btns_right(x1, by, [("Close", {}), ("‹ Previous", {}), ("Next Unchecked ›", {"disabled": done})])
    s.n(bx - 14 if not small else bx, by + (13 if not small else 0), 61)
    status(s, "612 contacts, unsaved changes" if gone else "612 contacts", "Recorded: +506 2200 0131 was not found on Telegram." if state == "main" else "")
    s.save(out)
    W, H = full


main_window(LIGHT, "main-light.svg")
main_window(DARK, "main-dark.svg")
main_window(LIGHT, "main-small.svg", small=True)
main_window(LIGHT, "main-menu.svg", menu=True)
for system in ("mac", "linux", "windows"):
    for variant in "AB":
        main_window(LIGHT, f"titlebar-{variant.lower()}-{system}.svg", variant, system, badges=False)
titlebars()
empty_window()
filters_window()
toolbox()
toolbox_step()
wizard_start()
wizard_step()
wizard_preview()
wizard_summary()
editor()
copy_to()
number_types("Mobile", NT_MOBILE, "number-types.svg")
number_types("Business Line", NT_BUSINESS, "number-types-business.svg", tip=0)
number_types("Mobile", [], "number-types-empty.svg")
number_details()
number_filter()
number_filter("WhatsApp", 1, NT_NOT_ON, 5, 50, "number-types-filter-whatsapp.svg",
              ("a number on WhatsApp", "a number not on WhatsApp", "a number not checked"))
check_numbers("number-types-check.svg")
check_numbers("number-types-check-country.svg", state="country")
check_numbers("number-types-check-delete.svg", state="delete")
check_numbers("number-types-check-done.svg", state="done")
check_numbers("number-types-check-small.svg", small=True)
check_numbers("number-types-check-small-delete.svg", state="delete", small=True)
check_numbers("number-types-check-dark.svg", c=DARK)
number_types("Mobile", NT_MOBILE, "number-types-telegram.svg", svc="Telegram")
number_filter("Telegram", 1, NT_NOT_TG, 5, 50, "number-types-filter-telegram.svg",
              ("a number on Telegram", "a number not found on Telegram", "a number not checked"))
number_types("Mobile", NT_MOBILE, "number-types-telegram-dark.svg", svc="Telegram", c=DARK)
number_types_small("number-types-small.svg")
filters_window("filters-small.svg", small=True)
main_window(LIGHT, "main-menu-small.svg", small=True, menu=True)

#!/usr/bin/env python3
"""How far WriteNow's nine fonts reach above and below the baseline (experiment L19).

font-heights.py texts FOLDER: writes FOLDER/<v>.txt for core/examples/wnrewrite, one for each font. Every line of the
font, "HH" in one size and style, stands between two lines "a" of Geneva 12, all with flexible spacing of 1 point, so
that they are as high as their letters reach.
font-heights.py read FOLDER: reads where the lines of FOLDER/<v>.ps were printed, and prints for each font the sizes
with their ascent and descent, the parts of the size that give those of all other sizes, and what styles add."""
import math, re, sys

FONTS = ["Chicago", "Courier", "Geneva", "Helvetica", "Monaco", "New York", "Palatino", "Symbol", "Times"]
STYLES = ["bold", "italic", "bold italic", "outline", "shadow", "outline shadow", "bold outline", "italic shadow",
          "condense", "extend"]
SIZES = range(4, 128)
STYLED = [9, 12, 18, 24, 11, 30, 48]  # The first four have a bitmap font in most.
PAGE = 560
REFERENCE = "flexible=1|a"
UP, DOWN = 12, 3  # Geneva 12 (L4, L5), checked by the references that stand below each other.


def looks():
    return [(size, "") for size in SIZES] + [(size, style) for size in STYLED for style in STYLES]


def pages():
    """The looks that go on each page, between references; each page begins with two of these."""
    out, height = [[]], 0
    for look in looks():
        need = 1.5 * look[0] + 20
        if height + need > PAGE:
            out.append([])
            height = 0
        out[-1].append(look)
        height += need
    return out


def texts(folder):
    for font in FONTS:
        lines = []
        for n, page in enumerate(pages()):
            lines += ["\f" * (n > 0) + REFERENCE, REFERENCE]
            for size, style in page:
                look = f"{font} {size} {style}".strip()
                # Its Return as well, which counts too.
                lines += [f"{look} flexible=1 mark={look.replace(' ', '-')}|HH", REFERENCE]
        name = font.replace(" ", "").lower()
        open(f"{folder}/{name}.txt", "w").write("\n".join(lines) + "\n")


def printed(file):
    """The pages of a print, each with where its lines stand from the top, in order."""
    text = open(file, "rb").read().decode("mac_roman").replace("\r", "\n")
    out, place = [], None
    for row in text.split("\n"):
        if row.startswith("%%Page:"):
            out.append([])
        elif move := re.match(r"(-?\d+) (-?\d+) :M", row):
            place = int(move[2])
        elif place is not None and out and re.search(r"\((a|HH)\)", row):
            if not out[-1] or out[-1][-1] != place:
                out[-1].append(place)
            place = None
    return [page for page in out if page]


def measured(file):
    got = printed(file)
    want = pages()
    assert [len(p) for p in got] == [2 + 2 * len(p) for p in want], f"{file}: {[len(p) for p in got]}"
    out = {}
    for page, looks in zip(got, want):
        assert page[1] - page[0] == UP + DOWN, file
        for k, look in enumerate(looks):
            before, at, after = page[1 + 2 * k:4 + 2 * k]
            out[look] = (at - before - DOWN, after - at - UP)
    return out


def half_up(x):
    return math.floor(x + 0.5)


def half_down(x):
    return math.ceil(x - 0.5)


def parts(sizes):
    """Of ten thousandths of the size, those that give all of these ascents and descents: the ascent is rounded half up,
    the descent half down."""
    fits = []
    for k, rounded in enumerate((half_up, half_down)):
        good = [p for p in range(10001) if all(rounded(p * size / 10000) == both[k] for size, both in sizes.items())]
        fits.append((good[0], good[-1]) if good else None)
    return fits


def read(folder):
    for font in FONTS:
        try:
            got = measured(f"{folder}/{font.replace(' ', '').lower()}.ps")
        except FileNotFoundError:
            continue
        plain = {size: got[size, ""] for size in SIZES}
        large = {size: both for size, both in plain.items() if size > 24}
        fits = parts(large)
        print(font, "parts of 10000, from and to:", *fits)
        if None not in fits:
            up, down = ((a + b) / 20000 for a, b in fits)
            other = {s: both for s, both in plain.items() if both != (half_up(up * s), half_down(down * s))}
            print("  of their own:", " ".join(f"{s}:{a}+{d}" for s, (a, d) in other.items()))
        for style in STYLES:
            adds = {size: tuple(x - y for x, y in zip(got[size, style], plain[size])) for size in STYLED}
            kinds = sorted(set(adds.values()))
            print(f"  {style}:", ", ".join(f"{a:+}{d:+}" + (f" at {[s for s in STYLED if adds[s] == (a, d)]}" if len(kinds) > 1 else "") for a, d in kinds))


if __name__ == "__main__":
    {"texts": texts, "read": read}[sys.argv[1]](sys.argv[2])

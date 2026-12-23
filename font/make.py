#!/usr/bin/env python3
"""make.py: draws classic.ttf, the letters of the Classic appearance, from classic.txt. It needs
fontTools. One dot is a pixel at 16 pixels to the em, so that size, and twice it, is sharp.

Accented letters are put together from a letter and its accent. The feature ss01 changes the digits
into small, thin ones, for the ruler and for page numbers."""
import pathlib
import unicodedata

from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

HERE = pathlib.Path(__file__).parent
DOT, BASE, ASCENT, DESCENT = 64, 10, 13, 3  # units to a dot; rows from the capitals' top to the baseline
ACCENTED = "ÀÁÂÃÄÅÇÈÉÊËÌÍÎÏÑÒÓÔÕÖÙÚÛÜÝàáâãäåçèéêëìíîïñòóôõöùúûüýÿŠšŽž"


def read(text):
    """The dots of each character, as (column, row), and its width."""
    pictures = {}
    for block in text.split("\n\n")[1:]:
        head, *rows = block.strip().split("\n")
        name, top = head.rsplit(" ", 1)
        name = chr(int(name[2:], 16)) if name.startswith("U+") else name
        dots = {(x, y + int(top)) for y, row in enumerate(rows) for x, dot in enumerate(row) if dot == "#"}
        pictures[name] = dots, len(rows[0])
    return pictures


def accented(letter, pictures):
    base, accent = unicodedata.normalize("NFD", letter)
    dots, width = pictures["ı" if base == "i" else base]
    mark, across = pictures[accent]
    right = (width - across + 1) // 2
    down = 0 if accent == "\u0327" or base.islower() else -3
    dots = dots | {(x + right, y + down) for x, y in mark}
    left = min(0, *(x for x, _ in dots))
    return {(x - left, y) for x, y in dots}, max(x for x, _ in dots) + 1 - left


def outline(dots):
    """The dots' outer and inner edges as one path, in units."""
    edges = {}
    for x, y in dots:
        y = BASE - 1 - y
        for (a, b), beside in [(((x, y + 1), (x + 1, y + 1)), (x, y + 1)), (((x + 1, y + 1), (x + 1, y)), (x + 1, y)),
                               (((x + 1, y), (x, y)), (x, y - 1)), (((x, y), (x, y + 1)), (x - 1, y))]:
            if (beside[0], BASE - 1 - beside[1]) not in dots:
                edges.setdefault(a, []).append(b)
    pen = TTGlyphPen(None)
    while edges:
        path = [next(iter(edges))]
        while path[-1] in edges:
            ends = edges[path[-1]]
            path.append(ends.pop())
            if not ends:
                del edges[path[-2]]
        path.pop()
        turns = [p for k, p in enumerate(path)
                 if not (path[k - 1][0] == p[0] == path[(k + 1) % len(path)][0] or path[k - 1][1] == p[1] == path[(k + 1) % len(path)][1])]
        pen.moveTo((turns[0][0] * DOT, turns[0][1] * DOT))
        for p in turns[1:]:
            pen.lineTo((p[0] * DOT, p[1] * DOT))
        pen.closePath()
    return pen.glyph()


pictures = read((HERE / "classic.txt").read_text(encoding="utf-8"))
pictures |= {letter: accented(letter, pictures) for letter in ACCENTED}
pictures |= {" ": (set(), 3), "\u00a0": (set(), 3), "\u2003": (set(), 15), ".notdef": pictures["?"]}
names = {c: c if c == ".notdef" else c.replace(" ", "_") if len(c) > 1 else f"uni{ord(c):04X}" for c in pictures}
builder = FontBuilder(DOT * 16, isTTF=True)
builder.setupGlyphOrder([".notdef", *(n for n in names.values() if n != ".notdef")])
builder.setupCharacterMap({ord(c): n for c, n in names.items() if len(c) == 1})
builder.setupGlyf({names[c]: outline(dots) for c, (dots, _) in pictures.items()})
glyphs = builder.font["glyf"]
builder.setupHorizontalMetrics({names[c]: ((width + 2) * DOT, getattr(glyphs[names[c]], "xMin", 0)) for c, (_, width) in pictures.items()})
builder.setupHorizontalHeader(ascent=ASCENT * DOT, descent=-DESCENT * DOT)
builder.setupNameTable({"familyName": "WriteThen Classic", "styleName": "Regular", "psName": "WriteThenClassic",
                        "copyright": "The WriteThen contributors", "licenseDescription": "Apache License 2.0"})
builder.setupOS2(sTypoAscender=ASCENT * DOT, sTypoDescender=-DESCENT * DOT, sTypoLineGap=0, usWinAscent=ASCENT * DOT,
                 usWinDescent=DESCENT * DOT, sxHeight=7 * DOT, sCapHeight=BASE * DOT)
builder.setupPost()
addOpenTypeFeaturesFromString(builder.font, "feature ss01 {" + "".join(f"sub {names[d]} by small_{d};" for d in "0123456789") + "} ss01;")
builder.font["head"].created = builder.font["head"].modified = 0
builder.font.recalcTimestamp = False
builder.save(HERE / "classic.ttf")

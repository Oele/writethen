#!/usr/bin/env python3
"""mw-files DIR [NAME...]: writes the MacWrite documents that experiments MW2 and MW3 open into DIR,
each as NAME, its data fork, and NAME.rsrc, its resource fork. They are made here byte by byte, as
Apple's Macintosh Technical Notes 11 (versions 2.0 and 2.2) and 12 (version 4.5) describe the format.
"""
import os
import struct
import sys

PLAIN, BOLD, ITALIC, UNDERLINE, OUTLINE, SHADOW, SUPER, SUB = 0, 1, 2, 4, 8, 16, 32, 64
CHICAGO, NEW_YORK, GENEVA, MONACO, TIMES, HELVETICA, COURIER = 0, 2, 3, 4, 20, 21, 22
COMMON = b" etnroaisdlhcfp"


def ruler(left=10, first=None, right=480, just=0, tabs=(360,), spacing=0):
    """In units of the printer's dots, from an inch right of the paper's edge."""
    stops = (tuple(tabs) + (0,) * 10)[:10]
    return "ruler", struct.pack(">hhBBHh10h4x", left, right, just, len(tabs), spacing,
                                left if first is None else first, *stops)


def text(*pieces, status=0, packed=False):
    """A paragraph of pieces, each a text or (text, style, size, font); it ends in a carriage return
    unless it is the last one."""
    return "text", pieces, status | (8 if packed else 0)


def start(*pieces, status=0):
    """A paragraph without a carriage return, wherever it is."""
    return "start", pieces, status


def pack(data, common):
    nibbles = []
    for c in data:
        k = common.find(bytes([c]))
        nibbles += [k] if k >= 0 else [15, c >> 4, c & 15]
    nibbles += [0] * (-len(nibbles) % 4)
    return bytes(a << 4 | b for a, b in zip(nibbles[::2], nibbles[1::2]))


def text_data(pieces, last, packed, common):
    whole, runs = b"", b""
    for piece in pieces:
        words, style, size, font = piece if isinstance(piece, tuple) else (piece, PLAIN, 12, GENEVA)
        words = words if isinstance(words, bytes) else words.encode("mac_roman")
        runs += struct.pack(">HBBH", len(whole), size, style, font)
        whole += words
    if not last:
        whole += b"\r"
    body = pack(whole, common) if packed else whole + bytes(len(whole) % 2)
    return struct.pack(">H", len(whole)) + body + struct.pack(">H", len(runs)) + runs


def picture(rect=(0, 90, 60, 190), frame=(0, 0, 60, 100)):
    """The project's test picture: a frame, a grey upper left quarter and a line down to the right."""
    top, left, bottom, right = frame
    middle = (top + bottom) // 2, (left + right) // 2
    whole = struct.pack(">4h", *frame)
    ops = b"\x11\x01\x01" + struct.pack(">H", 10) + whole + b"\x30" + whole
    ops += b"\x0a" + b"\xaa\x55" * 4 + b"\x34" + struct.pack(">4h", top, left, *middle)
    ops += b"\x20" + struct.pack(">4h", *middle, bottom - 1, right - 1) + b"\xff"
    return "picture", rect[2] - rect[0], struct.pack(">4h", *rect) + struct.pack(">H", len(ops) + 10) + whole + ops


def page_break(height=80):
    return "picture", height, struct.pack(">4h", 0, 0, height, 1000) + b"\0\x0dMAGICPIC\x11\x01\xff"


def print_record(dots=(72, 80), page=(752, 640), paper=(-36, -20, 756, 660), style=0x0100):
    """Down and across: an ImageWriter's US Letter, upright."""
    info = struct.pack(">3h4h", 0, *dots, 0, 0, *page)
    return (struct.pack(">h", 3) + info + struct.pack(">4h", *paper) + struct.pack(">HhhBB", style, 0, 0, 0, 0)
            + info + bytes(16) + struct.pack(">hhh", 1, 9999, 1) + bytes(60))[:120].ljust(120, b"\0")


NOWHERE = (-14, 30, -14, 236, -14, 442)


def document(main, header=None, footer=None, version=6, title=0, shown=(255, 255), rulers=0, active=0,
             start=1, icons=(NOWHERE, NOWHERE), record=None, common=COMMON, counts=None):
    empty = [ruler(), text("")]
    parts = {"main": main, "header": header or empty, "footer": footer or empty}
    record = print_record() if record is None else record
    icons = {"main": NOWHERE, "header": icons[0], "footer": icons[1]}
    data, heights = {}, {}
    for name, paragraphs in parts.items():
        data[name], heights[name] = [], []
        for k, p in enumerate(paragraphs):
            if p[0] == "ruler":
                data[name].append((0, 0, 0x20, p[1]))
            elif p[0] == "picture":
                data[name].append((2, -p[1], 0, p[2]))
            else:
                packed = version == 6 and p[2] & 8
                body = text_data(p[1], p[0] == "start" or k == len(paragraphs) - 1, packed, common)
                data[name].append((1, 16, p[2], body))
    of = [len(data[n]) for n in ("main", "header", "footer")] if counts is None else counts
    if version == 3:
        order = "main", "header", "footer"
        info = b"".join(struct.pack(">hh4x", h, 0) for n in order for _, h, _, _ in data[n])
        paragraphs = b""
        for n in order:
            for kind, _, _, body in data[n]:
                if kind == 1:
                    body += struct.pack(">HBx", 1, 16)
                body += bytes(len(body) % 2)
                paragraphs += struct.pack(">HH", kind, len(body)) + body
        windows = b"".join(struct.pack(">IIhh6h4xBBHH", 0x10000, 0x10000, 0, 0, *icons[n], 255, 0, GENEVA, 0x0C00)
                           for n in order)
        out = struct.pack(">HHHHHBBBBBBhh", 3, 20 + 120 + len(windows) + len(info), *of, title, 0, 0, *shown, rulers,
                          active, start)
        return out + record + windows + info + paragraphs
    out = bytearray(struct.pack(">HHHHBBBBBBhhIHH14x", 6, *of, title, 0, 0, *shown, rulers, active, start, 0, 0, 8)
                    + record + bytes(3 * 46))
    for n, at in (("footer", 160), ("header", 206), ("main", 252)):
        entries, lines = b"", b""
        for kind, height, status, body in data[n]:
            place = len(out)
            out += body + bytes(len(body) % 2)
            entries += struct.pack(">hhIIHH", height, 0, 0, status << 24 | place, len(body), 0)
            lines += struct.pack(">HBB", 2, 16, 0x81) if kind == 1 else struct.pack(">H", 0)
        info = len(out)
        out += entries
        struct.pack_into(">IIhhIHIH6h4sBBHH", out, at, 0x10000, 0x10000, 0, 0, info, len(entries), len(out), len(lines),
                         *icons[n], b"\xff" * 4, 255, 0, 0x0C00, GENEVA)
        out += lines
    struct.pack_into(">I", out, 18, len(out))
    return bytes(out)


def resources(common=COMMON, fonts=(CHICAGO, NEW_YORK, GENEVA, MONACO, TIMES, HELVETICA, COURIER)):
    """A resource fork with the common letters (STR 700) and the list of fonts (STR 801)."""
    strings = {700: bytes([len(common)]) + common,
               801: struct.pack(">H", len(fonts)) + b"".join(struct.pack(">H", f) for f in fonts) + b"\x3f" * len(fonts)}
    data, refs = b"", b""
    for number, value in strings.items():
        refs += struct.pack(">hhII", number, -1, len(data), 0)
        data += struct.pack(">I", len(value)) + value
    types = struct.pack(">H", 0) + b"STR " + struct.pack(">HH", len(strings) - 1, 10)
    maps = bytes(24) + struct.pack(">HH", 28, 28 + len(types) + len(refs)) + types + refs
    head = struct.pack(">IIII", 256, 256 + len(data), len(data), len(maps))
    return head + bytes(240) + data + head + maps[16:]


ALL = {}


def variant(name, *args, fork=True, **more):
    ALL[name] = document(*args, **more), resources(more.get("common", COMMON)) if fork else b""


def body(*paragraphs):
    return [ruler(), *paragraphs]


SENTENCE = "The quick brown fox jumps over the lazy dog, and the dog does not care at all about that. "
variant("bare", body(text("One two."), text("Three.")))
variant("look", body(text("plain ", *((n + " ", s, 12, GENEVA) for n, s in (
    ("bold", BOLD), ("italic", ITALIC), ("underline", UNDERLINE), ("outline", OUTLINE), ("shadow", SHADOW),
    ("super", SUPER), ("sub", SUB), ("both", SUPER | SUB), ("many", BOLD | ITALIC | UNDERLINE | OUTLINE | SHADOW),
    ("last", 128))), "end")))
FONTS = list(range(0, 26)) + [33, 34, 64, 120, 139, 176, 194, 200, 220, 1000, 15011, 65301]
variant("fonts", body(*(text((f"font {n}", PLAIN, 12, n)) for n in FONTS)))
variant("sizes", body(text(*((f"size {n} ", PLAIN, n, GENEVA) for n in (9, 10, 12, 14, 18, 24, 7, 36, 72, 127, 128, 255, 1, 0)))))
variant("raise", body(text(*(p for n in (9, 10, 12, 14, 18, 24) for p in (
    f"a{n}", (f"sup{n}", SUPER, n, GENEVA), (f"sub{n}", SUB, n, GENEVA))))))
variant("align", [q for n in range(5) for q in (ruler(just=n), text(f"just {n} " + SENTENCE * 2))])
variant("justcode", [ruler(just=1)] + [text(f"status {s:02x}", status=s) for s in (0, 1, 2, 3, 0x40, 0x41, 0x42, 0x43)]
        + [ruler(just=2), text("after", status=0x41), text("own")])
MARGINS = [(0, 0, 480), (10, 10, 480), (80, 80, 400), (40, 80, 480), (80, 40, 480), (-40, -40, 520), (0, 0, 560), (33, 17, 471)]
variant("margins", [q for l, f, r in MARGINS for q in (ruler(l, f, r), text(f"{l} {f} {r} " + SENTENCE))])
variant("margins72", [q for l, f, r in MARGINS for q in (ruler(l, f, r), text(f"{l} {f} {r} " + SENTENCE))],
        record=print_record((72, 72), (730, 552), (-31, -30, 761, 582)))
variant("norecord", [ruler(80, 40, 400, tabs=(160,)), text("no\trecord")], record=bytes(120))
variant("tabs", [ruler(tabs=(80, -160, 240, 320)), text("a\tb\t1.5\tc\td"), ruler(tabs=()), text("a\tb\tc"),
                 ruler(tabs=(20, 40, 60, 80, 100, 120, 140, 160, 180, 200)), text("a\tb"),
                 ruler(tabs=(300, 100, 100, -5, 600)), text("a\tb")])
variant("halves", [q for left, first, right, stops in [
            (5, 5, 475, (15, 25, 35, 45, 55, 61, 69, 73, 77, 82)), (15, 20, 465, (-15, -25, -35, -45, -55, -61, -69, -73, -77, -82)),
            (25, 10, 455, (205, 215, -225, -235, 241, 249, -253, -257)), (-5, -10, 485, (95, 105)), (-15, 0, 495, ()), (9, 14, 471, ())]
            for q in (ruler(left, first, right, tabs=stops), text(f"{left} {first} {right}\ta"))])
variant("tabs72", [ruler(9, 9, 477, tabs=(72, -144, 324)), text("a\tb\t1.5\tc")],
        record=print_record((72, 72), (730, 552), (-31, -30, 761, 582)))
variant("spacing", [q for n in (0, 1, 2, 3, 0x8000, 0x8001, 0x8002, 0x10) for q in (ruler(spacing=n), text(f"spacing {n:04x} " + SENTENCE * 2))])
variant("spacingfonts", [q for n in (0, 1, 2, 0x8000, 0x8001, 0x8002) for q in (
    ruler(spacing=n), *(text((f"{n:04x} font {f} size {s} ", PLAIN, s, f)) for f, s in ((GENEVA, 9), (GENEVA, 24), (TIMES, 12), (COURIER, 10))))])
variant("breaks", body(text("one"), page_break(), text("two"), page_break(), page_break(), text(""), text("three"), page_break(), text("")))
variant("breakfirst", body(page_break(), text("one"), page_break()))
variant("breakruler", body(text("one"), page_break(), ruler(80), text("two")))
variant("picture", body(text("above"), picture(), text("below"), picture((0, 10, 30, 210)), text("squashed"),
                        picture((20, 0, 80, 100), (20, 30, 80, 130)), text("elsewhere"), picture((0, 300, 60, 500)), text("wide"), picture()))
variant("picturemargin", [ruler(80, 40, 400), picture((0, 90, 60, 190)), text("x"), ruler(80, 40, 400, just=1), picture((0, 90, 60, 190)), text("end")])
variant("picturenone", body(text("a"), ("picture", 60, b""), text("b"), ("picture", 60, struct.pack(">4h", 0, 10, 60, 110)), text("c")))
variant("chars", body(*(text(f"{n:02x} ".encode() + bytes(range(n, n + 16)).replace(b"\r", b"?")) for n in range(0, 256, 16))))
variant("signs", body(text(("menu: \x11Q \x12 \x13 \x14 end", PLAIN, 12, CHICAGO)), text("menu: \x11Q \x12 \x13 \x14 end")))
variant("innercr", body(text("one\rtwo\r"), text("three"), text(""), text("")))
variant("nocr", body(start("one "), text("two"), start("three"), text(""), start("four "), start(("five ", BOLD, 12, TIMES)), start("six "),
                     text("seven"), start("eight"), start(""), text("nine"), start("ten")))
variant("nocralign", body(start("one ", status=0x41), text("two"), start("three "), text("four", status=0x42), start(""), text("five", status=0x41)))
variant("nocrruler", body(start("one "), ruler(80), text("two"), start("three"), picture(), text("four"), start("five"), page_break(),
                          text("six"), start("seven "), ruler(160)))
variant("packed", body(text(SENTENCE, packed=True), text("Mixed ", ("bold é “q” ", BOLD, 12, GENEVA), "end", packed=True), text("odd", packed=True)))
variant("packedown", body(text(SENTENCE, packed=True)), common=b"zyxwvutsrqponml")
variant("packednofork", body(text(SENTENCE, packed=True)), fork=False)
HEAD = [ruler(0, 0, 480, just=1), text(("Head", BOLD, 12, GENEVA)), text("two")]
FOOT = [ruler(0, 0, 480, tabs=(240,)), text("Foot\tmiddle")]
variant("bands", body(text("body")), HEAD, FOOT)
variant("bandshidden", body(text("body")), HEAD, FOOT, shown=(0, 0))
variant("title", body(text("body"), page_break(), text("next")), HEAD, FOOT, title=255)
variant("icons", body(text("body"), page_break(), text("next")), HEAD, FOOT, icons=((2, 450, 2, 10, 18, 10), (0, 238, -14, 236, -14, 442)))
variant("iconsalone", body(text("body")), [ruler(), text("")], [ruler(), text("")],
        icons=((2, 450, 2, 10, 2, 220), (0, 238, -14, 236, -14, 442)))
variant("bandpicture", body(text("body")), [ruler(), picture(), text("")], [ruler(just=2), text("a"), text("")])
variant("start5", body(text("body")), HEAD, FOOT, start=5)
variant("start0", body(text("body")), HEAD, FOOT, start=0)
variant("landscape", [ruler(right=700), text("wide " + SENTENCE * 2)], record=print_record((72, 72), (576, 752), (-18, -20, 594, 772), 0x0200))
variant("a4", body(text("a4 " + SENTENCE * 2)), record=print_record((72, 80), (806, 623), (-18, -20, 824, 641)))
variant("runs", body(("text", (("start ", BOLD, 12, GENEVA), ("same ", BOLD, 12, GENEVA), ("", ITALIC, 12, GENEVA), ("end", PLAIN, 12, GENEVA)), 0)))
variant("rulers", body(text("one"), ruler(40), ruler(80), text("two"), ruler(120)))
variant("empty", body(text("")))
variant("long", body(*(text(f"{n} " + SENTENCE * 4) for n in range(1, 41))))
variant("old", body(text("One ", ("bold", BOLD, 12, GENEVA), " two."), picture(), text("below"), page_break(), text("next")),
        HEAD, FOOT, version=3)
variant("oldicons", [ruler(80, 40, 400, tabs=(160, -240), spacing=1), text("a\tb\t1.5"), text(SENTENCE * 3)], HEAD, FOOT,
        version=3, title=255, start=4, icons=((2, 450, 2, 10, 18, 10), (0, 238, -14, 236, -14, 442)))


def main(argv):
    if not argv:
        print(__doc__, file=sys.stderr)
        return 2
    os.makedirs(argv[0], exist_ok=True)
    for name in argv[1:] or ALL:
        for end, data in zip(("", ".rsrc"), ALL[name]):
            path = os.path.join(argv[0], name + end)
            # Another run may be reading the file.
            with open(f"{path}.{os.getpid()}", "wb") as f:
                f.write(data)
            os.replace(f"{path}.{os.getpid()}", path)
    if not argv[1:]:
        print(" ".join(ALL))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

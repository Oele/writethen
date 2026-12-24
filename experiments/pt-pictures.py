#!/usr/bin/env python3
"""pt-pictures DIR: writes the pictures with text that experiment PT1 inserts into DIR, each as a PICT
file. They are made here operation by operation, as Inside Macintosh: Imaging With QuickDraw,
appendix A, describes them. A frame goes round each, so that its place can be found on a photograph.
Prints their names."""
import os
import struct
import sys

CHICAGO, NEW_YORK, GENEVA, MONACO, TIMES, HELVETICA, COURIER, SYMBOL = 0, 2, 3, 4, 20, 21, 22, 23
GREY = b"\xaa\x55" * 4


class Picture:
    def __init__(self, height=280, width=440, version=1, at=(0, 0), clip=True):
        self.wide = version == 2
        self.frame = (at[0], at[1], at[0] + height, at[1] + width)
        self.data = struct.pack(">4h", *self.frame)
        if self.wide:
            self.data += struct.pack(">HHH", 0x11, 0x2FF, 0xC00)
            self.data += struct.pack(">hH4i4x", -1, 0xFFFF, 0, 0, width << 16, height << 16)
        else:
            self.data += b"\x11\x01"
        if clip:
            self.clip(*self.frame)
        self.rect(0x30, *self.frame)

    def op(self, code, form="", *values):
        if self.wide:
            self.data += bytes(len(self.data) % 2)
        self.data += struct.pack(">H" if self.wide else ">B", code) + struct.pack(">" + form, *values)
        return self

    def clip(self, *rect):
        return self.op(0x01, "H4h", 10, *rect)

    def rect(self, code, *rect):
        return self.op(code, "4h", *rect)

    def fill(self, pattern, *rect):
        self.op(0x0A)
        self.data += pattern
        return self.rect(0x34, *rect)

    def font(self, number, size=None, face=None):
        self.op(0x03, "h", number)
        if size is not None:
            self.op(0x0D, "h", size)
        if face is not None:
            self.op(0x04, "B", face)
        return self

    def chars(self, text):
        text = text if isinstance(text, bytes) else text.encode("mac_roman")
        self.data += bytes([len(text)]) + text
        return self

    def text(self, y, x, text):
        return self.op(0x28, "hh", y, x).chars(text)

    def right(self, dh, text):
        return self.op(0x29, "B", dh).chars(text)

    def down(self, dv, text):
        return self.op(0x2A, "B", dv).chars(text)

    def on(self, dh, dv, text):
        return self.op(0x2B, "BB", dh, dv).chars(text)

    def named(self, number, name):
        name = name.encode("mac_roman")
        self.op(0x2C, "HhB", 3 + len(name), number, len(name))
        self.data += name
        return self

    def file(self):
        self.op(0xFF)
        return bytes(512) + struct.pack(">H", (len(self.data) + 2) & 0xFFFF) + self.data


def fonts(**given):
    p = Picture(**given).text(20, 10, "No font, no size")
    y = 20
    for font, size in ((3, 12), (3, 9), (2, 14), (20, 18), (21, 12), (22, 10), (4, 9), (23, 12), (1, 12), (999, 12),
                       (21, 0)):
        y += 21
        p.font(font, size).text(y, 10, "Hamburg fonts 123, WAVE fi")
    return p


def faces():
    p = Picture().font(HELVETICA, 12)
    for n, face in enumerate((0, 1, 2, 4, 8, 16, 32, 64, 3, 5, 24, 9)):
        p.op(0x04, "B", face).text(20 + 21 * n, 10, "Hamburg fonts 123").text(20 + 21 * n, 230, "is here")
    return p


def moves():
    """Where the offsets of the short operations count from."""
    p = Picture().on(30, 20, "first").font(HELVETICA, 12, 0)
    p.text(50, 30, "A").right(60, "B, 60 right").down(16, "C, 16 down").on(10, 16, "D, 10 and 16")
    p.op(0x20, "4h", 110, 200, 120, 260).right(100, "E, 100 right after a line")
    p.text(130, 30, "F").op(0x0C, "hh", 20, 10).right(40, "G, origin 20 10").op(0x0C, "hh", -20, -10)
    p.text(170, 30, "H").op(0x0C, "hh", 20, 10).text(170, 80, "I, origin 20 10")
    p.op(0x20, "4h", 175, 80, 175, 140).op(0x0C, "hh", -20, -10)
    return p.text(210, 30, "a longer one first, then").right(200, "J").right(0, "K").down(20, "L").down(0, "M")


def modes(version):
    p = Picture(version=version)
    p.fill(GREY, 1, 120, 279, 200).fill(b"\xff" * 8, 1, 200, 279, 280)
    if version == 2:
        p.op(0x1A, "3H", 0xDDDD, 0, 0).op(0x1B, "3H", 0, 0xAAAA, 0xFFFF)
    p.font(HELVETICA, 14, 1)
    for n, mode in enumerate((0, 1, 2, 3, 4, 5, 6, 7, 36, 49, 9, 33)):
        p.op(0x05, "h", mode).text(20 + 22 * n, 60, "%d Hamburg fonts and more words 123" % mode)
    return p


def ratio():
    p = Picture().font(HELVETICA, 12)
    for n, r in enumerate(((1, 1, 1, 1), (2, 2, 1, 1), (1, 1, 2, 2), (1, 2, 1, 1), (2, 1, 1, 1), (3, 3, 2, 2),
                           (280, 440, 140, 220), (1, 1, 1, 1))):
        p.op(0x10, "4h", *r).text(32 + 32 * n, 10, "Hamburg fonts").down(0, "").text(32 + 32 * n, 250, "is here")
    return p


def extra(version):
    p = Picture(version=version).font(HELVETICA, 12)
    def row(y, what):
        p.text(y, 10, what + " a b c d").text(y, 300, "is here")
    row(20, "plain")
    for n, space in enumerate((4 << 16, 1 << 15, -(2 << 16))):
        p.op(0x06, "i", space)
        row(41 + 21 * n, "space %g" % (space / 65536))
    p.op(0x06, "i", 0)
    for n, each in enumerate((1, 0x100, 0x555, 0x1000)):
        p.op(0x16, "h", each)
        row(104 + 21 * n, "each %x" % each)
    p.op(0x16, "h", 0)
    for n, (between, more) in enumerate(((0, 30 << 16), (0, 60 << 16), (1 << 16, 0))):
        p.op(0x2D, "Hii", 8, between, more)
        row(188 + 21 * n, "justify %d %d" % (between >> 16, more >> 16))
    p.op(0x2D, "Hii", 8, 0, 0)
    row(251, "none")
    return p


def names():
    p = Picture(version=2)
    p.named(1234, "Times").font(1234, 14).text(24, 10, "1234 is Times: Hamburg fonts")
    p.named(HELVETICA, "Courier").font(HELVETICA, 12).text(48, 10, "21 is Courier: Hamburg fonts")
    p.named(2345, "Nobody has this").font(2345, 12).text(72, 10, "2345 is no font: Hamburg fonts")
    p.font(1235, 12).text(96, 10, "1235 has no name: Hamburg fonts")
    p.named(3456, "Helvetica").text(120, 10, "3456 named only: Hamburg fonts")
    return p.font(HELVETICA).text(144, 10, "21 again: Hamburg fonts")


def clipped():
    p = Picture().font(HELVETICA, 14)
    p.clip(10, 30, 24, 100).text(30, 10, "Half of this in the clip")
    p.clip(0, 0, 0, 0).text(60, 10, "None of this")
    p.clip(-5, -5, 300, 460).text(90, 380, "Over the frame's edge").text(4, 200, "Over the top")
    # A region that is no rectangle: two squares, corner to corner.
    p.op(0x01, "H4h", 58, 100, 10, 140, 90)
    p.data += struct.pack(">24h", 100, 10, 50, 0x7FFF, 120, 10, 90, 0x7FFF, 140, 50, 90, 0x7FFF, 0x7FFF,
                          *([0x7FFF] * 11))
    return p.text(125, 10, "Two squares of a clip")


def order():
    p = Picture().font(HELVETICA, 14, 1)
    p.text(30, 10, "Half of this is erased").rect(0x32, 10, 60, 40, 440 - 40)
    p.text(60, 10, "Half of this is inverted").rect(0x33, 45, 60, 68, 260)
    p.rect(0x31, 80, 10, 104, 200).op(0x05, "h", 3).text(96, 14, "White on black").op(0x05, "h", 1)
    p.text(130, 10, "Under a grey box").fill(GREY, 115, 60, 135, 200)
    p.fill(GREY, 150, 10, 174, 200).text(166, 14, "On a grey box")
    p.op(0x05, "h", 2).text(200, 10, "Twice in xor").text(200, 60, "Twice in xor").op(0x05, "h", 1)
    return p.text(230, 10, "Last").rect(0x33, 212, 5, 236, 30).rect(0x33, 216, 5, 232, 30)


def signs():
    p = Picture().font(HELVETICA, 12)
    for n, text in enumerate((b"a return\rin it", b"\rone before", b"a tab\tin it", b"a zero\0in it", b"delete\x7fin it",
                              b"no-break\xcaspace", b"\xd2caf\x8e\xd3 \xc7\xd8\xc8 \xf0", b"low \x01\x02\x03\x1f signs")):
        p.text(20 + 21 * n, 10, text).text(20 + 21 * n, 200, "is here")
    return p


def off():
    """A frame that starts elsewhere, and no clip."""
    p = Picture(120, 300, at=(107, 57), clip=False).font(GENEVA, 12)
    return p.text(130, 70, "In a frame at 107, 57").down(30, "and lower").text(220, 250, "Over the right edge")


def jpeg():
    """A photograph as QuickTime puts it into a picture: compressed, and after it, for a Mac without
    QuickTime, the words that say what is needed, with a PnSize that says how long they are."""
    import io
    from PIL import Image
    photo = Image.new("RGB", (160, 120))
    photo.putdata([(x * 255 // 159, y * 255 // 119, 255 if (x // 20 + y // 20) % 2 else 0)
                   for y in range(120) for x in range(160)])
    out = io.BytesIO()
    photo.save(out, "JPEG", quality=90)
    data = out.getvalue()
    p = Picture(version=2).font(HELVETICA, 12).text(20, 10, "before")
    # Its length, version, matrix, matte, mode, source, accuracy and mask; then what the image is.
    head = struct.pack(">H9iI4hH4hII", 0, 1 << 16, 0, 0, 0, 1 << 16, 0, 40 << 16, 60 << 16, 1 << 30, 0, 0, 0, 0, 0, 0,
                       0, 0, 120, 160, 768, 0)
    image = struct.pack(">I4s6xH", 86, b"jpeg", 0) + struct.pack(">HH4sIIHHIIIH", 1, 1, b"none", 0, 768, 160, 120,
                                                                 72 << 16, 72 << 16, len(data), 1)
    image += bytes([12]) + b"Photo - JPEG".ljust(31) + struct.pack(">Hh", 24, -1)
    body = head + image + data
    p.op(0x8200, "I", len(body))
    p.data += body + bytes(len(body) % 2)
    words = Picture(version=2)
    words.data = b""
    words.op(0x0C, "hh", 0, 0).font(HELVETICA, 12, 0).text(100, 60, "QuickTime and a decompressor are needed")
    words.op(0x00)
    p.op(0x07, "HH", 0xAE, len(words.data)).data += words.data
    return p.text(200, 10, "after")


ALL = {
    "fonts": fonts, "fonts2": lambda: fonts(version=2), "faces": faces, "moves": moves, "modes": lambda: modes(1),
    "modes2": lambda: modes(2), "ratio": ratio, "extra": lambda: extra(1), "extra2": lambda: extra(2),
    "names": names, "clipped": clipped, "order": order, "signs": signs, "off": off, "jpeg": jpeg,
}

if __name__ == "__main__":
    folder = sys.argv[1]
    os.makedirs(os.path.join(folder, ".finf"), exist_ok=True)
    for name, make in ALL.items():
        with open(os.path.join(folder, name), "wb") as f:
            f.write(make().file())
        with open(os.path.join(folder, ".finf", name), "wb") as f:
            f.write(b"PICTttxt" + bytes(24))
    print(*ALL)

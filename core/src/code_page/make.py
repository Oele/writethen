#!/usr/bin/env python3
"""make.py: writes pairs.z, the characters of two bytes in the sets of Windows for Japanese (932), simplified Chinese
(936), Korean (949) and traditional Chinese (950), as Python knows them.

Of each set it has the characters whose first byte is 0x81 to 0xfe and whose second is 0x40 to 0xfe, in that order:
first the high bytes of all, then the low ones. 0 stands for none. The whole is deflated."""
import pathlib
import zlib

data = b""
for page in (932, 936, 949, 950):
    codes = []
    for first in range(0x81, 0xFF):
        for second in range(0x40, 0xFF):
            char = bytes([first, second]).decode(f"cp{page}", "replace")
            private = "\ue000" <= char[0] <= "\uf8ff"
            codes.append(ord(char) if len(char) == 1 and char != "\ufffd" and not private else 0)
    data += bytes(code >> 8 for code in codes) + bytes(code & 0xFF for code in codes)
deflate = zlib.compressobj(9, zlib.DEFLATED, -15)
pathlib.Path(__file__).with_name("pairs.z").write_bytes(deflate.compress(data) + deflate.flush())

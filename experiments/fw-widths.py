#!/usr/bin/env python3
"""fw-widths FILE.ps: how many pixels wide the paragraph of FW1's document `widths` is in each font and size,
from where its right-aligned lines start on paper; a space for every place where a line wraps is added. These
are the numbers of ffi/src/classic.rs."""
import re, sys

FONTS = ["Geneva", "New York", "Times", "Helvetica", "Courier", "Monaco", "Palatino", "Chicago"]
SIZES = [9, 10, 11, 12, 13, 14, 16, 18, 20, 24, 72]
RIGHT = 540 - 30  # The margin, from the edge of what the printer can print on.

text = open(sys.argv[1], "rb").read().decode("mac_roman").replace("\r", "\n")
lines, place = [], None
for row in text.split("\n"):
    if move := re.match(r"(-?\d+) (-?\d+) :M", row):
        place = int(move[1]), int(move[2])
    elif place and (shown := re.search(r"\((.*)\)[A-Z]$", row)) and "setjob" not in row:
        lines.append((RIGHT - place[0], shown[1]))
        place = None
# Each paragraph: "nn", "n n" and the text, whose first line begins with We.
at = 0
for font in FONTS:
    row = []
    for size in SIZES:
        (tight, _), (loose, _) = lines[at:at + 2]
        at += 2
        end = next((k for k in range(at, len(lines)) if lines[k][1].strip() == "nn"), len(lines))
        row.append(sum(width for width, _ in lines[at:end]) + (end - at - 1) * (loose - tight))
        at = end
    print(f"{font:10}", *row)

#!/usr/bin/env python3
"""pt-frame IMAGE: prints left, top, right and bottom of the framed picture on a photograph: the first
and the last row with 150 black pixels or more next to each other, a few points apart at least."""
import sys

from PIL import Image

image = Image.open(sys.argv[1]).convert("L")
width, height = image.size
pixels = image.load()
rows = []
for y in range(60, height):
    start = None
    for x in range(width + 1):
        black = x < width and pixels[x, y] < 64
        if black and start is None:
            start = x
        if not black and start is not None:
            if x - start >= 150:
                rows.append((y, start, x))
            start = None
rows = [row for row in rows if row[1] == rows[0][1] and row[2] == rows[0][2]]
print(rows[0][1], rows[0][0], rows[0][2], rows[-1][0] + 1)

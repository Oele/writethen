#!/usr/bin/env python3
"""fw-texts DIR: writes the texts of experiment FW1 into DIR, for core/examples/wnrewrite: an ordinary letter
in six fonts, rows of bars that show where each character stands, and lines of every kind."""
import sys

LETTER = """Dear Margaret,

Thank you for your letter of the 14th, which reached me on Thursday morning together with the photographs. You were right about the garden: from the upstairs window one can see all of it, the pond included, and the old apple tree looks better than I had dared to hope after the storm in March.

We have been busy here. John has finished painting the kitchen, in a colour that the shop calls "Winter Wheat" and that everyone else calls yellow, and the children go back to school on Monday. Emma will be in the fifth grade this year. She has decided that she wants to play the violin, so I have been calling around to find out what it costs to rent one; it seems to be about $18.50 a month, with the first two weeks free.

About the meeting in October: I spoke with Mr. Fitzgerald at the library, and he can let us have the large room on Saturday the 17th, from 9:30 until noon. There are chairs for forty people, a slide projector and a small kitchen where we could make coffee. He needs to know by the end of next week whether we want it. Could you ask the others and give me a call? I am at home most evenings after seven.

I am sending you a copy of the list we made last year, with the names that I know have changed. Would you please look it over, add whoever is missing, and send it back to me? If it is easier for you I can also pick it up when I come through town on the 28th; William's train does not leave before a quarter past four, so there would be time for lunch.

Give my love to your mother, and tell her that the recipe worked beautifully, even with half the sugar.

With kind regards,
Judith"""
BODY = [p for p in LETTER.split("\n") if len(p) > 200]
FONTS = {"geneva": "Geneva", "newyork": "New York", "times": "Times", "helvetica": "Helvetica", "courier": "Courier",
         "monaco": "Monaco"}

def write(name, lines):
    with open(f"{sys.argv[1]}/{name}.txt", "w", encoding="utf-8") as out:
        out.write("\n".join(lines))

def look(font, size):
    # In New York and Monaco a Return in Geneva 12, as wnrewrite leaves it, changes a line's height (FW2).
    return f"{font} {size}" + (f" mark={font.replace(' ', '-')}-{size}" if font in ("New York", "Monaco") else "")

for name, font in FONTS.items():
    lines = [f"{look(font, 12)}|{p}" for p in LETTER.split("\n")]
    for size in (9, 10, 11, 14, 18):
        lines += [f"{look(font, size)}|{p}" for p in BODY[:3]]
    lines += [f"{look(font, 12)}|" + BODY[2].replace("large room", "<bold|large room>").replace("forty people", "<italic|forty people>")
              .replace("next week", "<bold italic|next week>").replace("the library", "<outline|the library>")]
    write(name, lines)

# Each bar is a line one pixel wide: a photograph shows where every one stands.
bars = "|" * 60
looks = ["Times 12", "Times 11", "Times 14", "Times 17", "Helvetica 12", "Helvetica 11", "Helvetica 10", "Courier 12",
         "Geneva 12", "Geneva 11", "New York 12", "New York 11", "Monaco 12", "Palatino 12"]
lines = [f"{look}|{bars}" for look in looks]
lines += [f"Times 12 tabs=l3,c5|{'|' * 7}\t{'|' * 21}\t{'|' * 13}", f"Times 12 tabs=r3,d5|\t{'|' * 21}\t{'|' * 7}.{'|' * 5}"]
lines += [f"Times 12 {how}|{'|' * n}" for how in ("center", "right") for n in (10, 11, 12, 13)]
lines += [f"Times 12|{'|' * 7}<Helvetica 11|{'|' * 7}>{'|' * 7}<Times 12 bold|{'|' * 7}>{'|' * 7}"]
write("bars", lines)

lines = []
for look in ("Times 12", "Helvetica 11", "Geneva 12"):
    lines += [f"{look} justify|{BODY[1]}", f"{look} center|{BODY[0][:150]}", f"{look} right|{BODY[2][:150]}",
              f"{look} tabs=l2.5,r5,d6.5|Violin\tto rent\tby the month\t$18.50 each", f"{look} justify|Room:\t{BODY[2][:230]}"]
lines += ["Times 12 justify|" + BODY[1].replace("Winter Wheat", "<bold|Winter Wheat>").replace("fifth grade", "<Helvetica 12|fifth grade>")]
write("set", lines)

# One paragraph of the letter as a measure: right-aligned, each line starts where its width says, and so do an
# n and two of them with and without a space between, which gives the width of a space (fw-widths.py).
lines = []
for font in [*FONTS.values(), "Palatino", "Chicago"]:
    for size in (9, 10, 11, 12, 13, 14, 16, 18, 20, 24, 72):
        lines += [f"{font} {size} right mark={font.replace(' ', '-')}-{size}|{text}" for text in ("nn", "n n", BODY[1])]
write("widths", lines)

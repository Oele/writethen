#!/usr/bin/env python3
"""Makes english.txt, the word list for Check Spelling, from one of SCOWL's word lists.

make.py LIST > english.txt, where LIST has a word on each line. The list here was made from
American English, size 60, of SCOWL 2020.12.07 (Debian's package wamerican). The words are put in
lower case, for capitals do not count when spelling is checked, and possessives are left out,
for a word with 's is right if the word itself is (spec/spelling.md).
"""

import sys

words = set()
with open(sys.argv[1], encoding="utf-8") as lines:
    for line in lines:
        word = line.strip().lower().replace("\u2019", "'").removesuffix("'s")
        if word:
            words.add(word)
print("# English words for Check Spelling, made with make.py from SCOWL; see COPYRIGHT.")
print("\n".join(sorted(words)))

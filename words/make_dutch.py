#!/usr/bin/env python3
"""Makes dutch.txt, the word list for Check Spelling in Dutch, from OpenTaal's.

make_dutch.py FOLDER > dutch.txt, where FOLDER is OpenTaal's word list, version 2.20.23
(https://github.com/OpenTaal/opentaal-wordlist). It takes a minute.

Dutch writes a compound as one word, and makes new ones all the time. So the core
(core/src/spelling/dutch.rs) takes a word for right too when it is one or two first parts and a last
part. Which words may be those, and with which letters between them, this script finds in the list
itself, which has some 185,000 compounds: "stads" and "stad" both stand before a noun there,
but "stads" twenty times as often. Then it makes slips in the list's words and drops the parts that
would let many of them pass: "veer", for one, makes "veer|trekken" of a slip in "vertrekken".

Each line has a word: "kast" as it is, "+kast" if it may also be a last part, "kast+" a first one. "*"
before it: a part that is no word itself; "-" before it: a slip that people make, which the parts would
let pass. A capital in a word is to be there in the text too. Words that the core finds without the
list are left out: compounds of its parts, "foto's" (dutch.rs has the rule) and numbers. What OpenTaal
does not have and WriteThen's users do need is in MORE, with its marks.
"""

import random
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

folder = Path(sys.argv[1])
VOWELS = "aeiouyäëïöüáéíóúàèìòùâêîôûåæø"
# Two vowels that would be read as one sound: a compound has a hyphen between them ("zee-eend").
CLASH = "aa ae ai au ee ei eu ie ii ij oe oi oo ou ui uu".split()
# What stands before verbs. Of these only the places make new nouns too ("tussenhalte").
BEFORE_VERBS = """aan achteruit af be bij dicht door er ge goed heen her hier in klaar kwijt langs los mee mis na
    naar neer nee om ont op open over rond samen stand stil terug thuis toe uit vast ver vol voort vooruit voorbij
    vrij waar daar wan weer weg""".split()
PLACES = "achter binnen boven buiten onder over tegen tussen voor".split()
# Parts that the list has no word for, and first parts of three letters, which are not looked for.
LAST = """achtig achtige delig delige ganger gangers gewijs gewijze jarig jarige lievend lievende talig talige vormig
    vormige voudig voudige werend werende zijdig zijdige""".split()
FIRST = """eendags eenmans eier geestes hersen kinder kleer kortetermijn langetermijn meerjaren nano runder stief
    vrijetijds wieler ijs bas bos bus gas jas kas mes vis was zes""".split()
TENS = "twintig dertig veertig vijftig zestig zeventig tachtig negentig".split()
ONES = "een twee drie vier vijf zes zeven acht negen".split()
TEENS = "tien elf twaalf dertien veertien vijftien zestien zeventien achttien negentien".split()
NUMBERS = ONES + TEENS + TENS + [o + ("ën" if o[-1] == "e" else "en") + t for o in ONES for t in TENS]
MORE = "emoji+ +trackpad+ +trackpads+ uiterlijken Edge Legal".split()
HUNDREDS = ["honderd"] + [n + "honderd" for n in ONES[1:] + TEENS[1:]]


def lines(name):
    return (folder / name).read_text(encoding="utf-8").splitlines()


# The words as Check Spelling meets them: a hyphen, a space or a full stop parts them.
entries = [w for line in lines("wordlist.txt") for w in re.findall(r"[^\W_]+(?:'[^\W_]+)*", line)]
entries = {w for w in entries if not re.fullmatch(r"\d+(e|de|ste)?", w)}
small = {w for w in entries if not any(c.isupper() for c in w)}
small |= {h + n for h in HUNDREDS for n in NUMBERS if len(n) == 3}
names = {w.lower(): w for w in sorted(sorted(entries - small), key=lambda w: sum(c.isupper() for c in w), reverse=True)}
names = {low: w for low, w in names.items() if low not in small}
words = {w for w in small if w.isalpha() and len(w) > 2 and any(c in VOWELS for c in w)}


def short(word):
    """A long vowel is written with one letter when a syllable follows: "boom", "bom-en"."""
    return word[:-2] + word[-1] if len(word) > 3 and word[-2] == word[-3] and word[-2] in "aeou" else word


def plurals(word):
    stems = {word, short(word), word + word[-1]}
    if word[-1] in "fs":
        stems |= {s[:-1] + {"f": "v", "s": "z"}[word[-1]] for s in (word, short(word))}
    ends = {s + "en" for s in stems} | {word + "s", word + "n", word + "ën"}
    return (ends | ({word[:-4] + "heden"} if word.endswith("heid") else set())) & words


def small_ones(word):
    ends = {word + "je", word + "tje", word + "pje", word + "etje", word + word[-1] + "etje"}
    ends = (ends | ({word[:-1] + "kje"} if word.endswith("ng") else set())) & words
    return ends | {w + "s" for w in ends if w + "s" in words}


# The nouns: what has a diminutive or a plural that OpenTaal lists as one, or ends like one.
listed = {line.split()[0] for line in lines("experimenteel/nouns-meervouden.txt") if line.strip()} & words
ENDS = re.compile("(ing|heid|teit|schap|tie|sie|isme|age|uur|eur|ist|iek|ment|loog|graaf|theek|aat|ade|ide|ine|aan)$")
nouns = set(listed)
for word in words:
    tiny, more = small_ones(word), plurals(word)
    if tiny or more & listed or ENDS.search(word) and (more or len(word) > 6):
        nouns |= {word} | tiny | more


def bases(part):
    """The words that a first part can be a form of."""
    if part in words:
        yield part
    if part[-1] == "s" and part[:-1] in words and part[-2] not in "sxz":
        yield part[:-1]
    if part[-2:] == "en" and part[:-2] in words:
        yield part[:-2]
    if part[-1] == "e":
        yield from {part[:-1], part + "n", part[:-2] if part[-2] == part[-3] else part} & words


# How often each stands in the list's words as a first part before a noun, and as a last part after a
# first one, and how many words end so at all.
first, last, end = Counter(), Counter(), Counter()
known = {}
for word in words:
    for i in range(3, len(word) - 2):
        a, b = word[:i], word[i:]
        end[b] += 1
        if b in words and (a not in BEFORE_VERBS or a in PLACES):
            if a not in known:
                known[a] = sorted(set(bases(a)))
            if known[a]:
                first[a] += b in nouns
                last[b] += a not in PLACES
forms = defaultdict(set)
for a in known:
    for base in known[a]:
        forms[base].add(a)
for base in sorted(forms):
    for more in plurals(base):
        forms[base] = forms[base] | forms.get(more, set())


def all_forms(part):
    return max((sum(first[f] for f in forms[b]) for b in known.get(part) or bases(part)), default=0)


# A short part has to be seen more often; a form of a word that is rare beside its others is none.
FIRST_SEEN, LAST_SEEN = {3: 10, 4: 3}, {4: 10, 5: 3}
firsts = {
    a
    for a in known
    if (len(a) > 3 or a in nouns and a[-1] != "s")
    and first[a] >= max(FIRST_SEEN.get(len(a), 1), 0.15 * all_forms(a))
}
firsts |= {n for n in nouns if len(n) > 5 and all_forms(n) < 3} | set(FIRST)
lasts = {b for b in words if len(b) > 3 and last[b] >= max(LAST_SEEN.get(len(b), 1), end[b] / 2)}
lasts |= {n for n in nouns if len(n) > 5 and end[n] < 3} | set(LAST)


def seams(word, start=3):
    for i in range(start, len(word) - 3):
        if word[:i] in firsts and word[i - 1 : i + 1] not in CLASH:
            yield i


def compound(word):
    """The rule of core/src/spelling/dutch.rs."""
    for i in seams(word):
        rest = word[i:]
        if rest in lasts or any(rest[j:] in lasts for j in seams(rest, 4)):
            return True
    return False


# Slips in the list's words: a letter left out, doubled or swapped with the next one.
chance = random.Random(11)
SLIPS = 4  # in each word
passed = []
for word in sorted(w for w in words if len(w) > 4):
    for _ in range(SLIPS):
        i, kind = chance.randrange(len(word) - 1), chance.randrange(3)
        slip = word[:i] + ("", word[i] * 2, word[i + 1] + word[i])[kind] + word[i + 1 + (kind == 2) :]
        if slip not in small:
            passed += [(slip[:j], slip[j:]) for j in seams(slip) if slip[j:] in lasts]
for _ in range(2):
    passed = [(a, b) for a, b in passed if a in firsts and b in lasts]
    slips = Counter(a for a, _ in passed)
    firsts -= {a for a in slips if slips[a] > 0.5 * max(1, first[a])}
    slips = Counter(b for _, b in passed)
    lasts -= {b for b in slips if slips[b] > 0.5 * max(1, last[b])}
# A noun of which nothing is known needs no mark if it is itself a compound: its own parts do.
for n in sorted(nouns, key=len, reverse=True):
    rare = [marks for marks, seen in ((firsts, first), (lasts, last)) if n in marks and not seen[n]]
    for marks in rare:
        marks.discard(n)
    if not compound(n):
        for marks in rare:
            marks.add(n)
firsts |= set(HUNDREDS)
lasts |= {n for n in NUMBERS if len(n) > 3}

DIGRAPHS = "aa ee oo uu au eu ou ie oe ui ei ij".split()


def apostrophe(word):
    """The other rule there: "foto's", but "cadeaus"."""
    stem = word[:-2]
    if word[-2:] != "'s" or not stem:
        return False
    after_vowel = stem[-1] in "aiouy" and stem[-2:] not in DIGRAPHS
    return (after_vowel or not any(c in VOWELS for c in stem)) and (stem in small or compound(stem))


slips = {line.split("\t")[0] for line in lines("elements/corrections.tsv")}
slips = {w for w in slips - small - set(names) if w.isalpha() and w == w.lower() and compound(w)}
out = {w: "-" + w for w in slips}
for word in small | set(names) | firsts | lasts:
    marks = ("*" * (word not in small and word not in names), "+" * (word in lasts), "+" * (word in firsts))
    if any(marks) or word in names or not (compound(word) or apostrophe(word)):
        out[word] = marks[0] + marks[1] + names.get(word, word) + marks[2]
out |= {line.strip("+").lower(): line for line in MORE}
print("# Dutch words for Check Spelling, made with make_dutch.py from OpenTaal's list 2.20.23; see COPYRIGHT.")
print("#language nl")
print("\n".join(out[w] for w in sorted(out)))
print("#end")

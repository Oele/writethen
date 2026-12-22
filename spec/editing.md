# Editing

What typing and deleting do to formats and rulers. Experiment E1 builds small documents with the keyboard and saves them as WriteNow documents and as RTF; each variant was run once. The core's `session` tests replay E1's logged actions and compare text, alignment and character formats with the documents WriteNow saved (all 8 agree).

## The format typed text gets

| Variant | What was done | Result |
|---|---|---|
| afterbold | "Alpha **bravo** charlie.", "X" typed right after "bravo" | "**bravoX**": the X is bold |
| beforebold | the same, "Y" typed right before "bravo" | "Alpha Y**bravo**": the Y is plain |
| firstbold | "**bravo** charlie.", "W" typed at the very start of the paragraph | "**Wbravo**": the W is bold |
| replace | "bravo" selected (Shift-Option-Left from its end) and replaced by "Z" | "Alpha **Z** charlie.": the Z is bold |
| emptied | "Alpha **bravo**" all selected, deleted, then "Z" typed | "Z" plain |

Typed text takes the format of the character before the insertion point, or at the start of a paragraph the format of its first character. Text typed over a selection takes the format of the first selected character; so does text typed after everything was deleted.

## Paragraphs

- Return in the middle of a centred paragraph gives two centred paragraphs (split).
- Deleting the mark between an empty paragraph and the one after it, with Delete at the start of the second or with forward delete in the empty one, leaves one paragraph with the second paragraph's ruler (joinback, joinfwd: both were meant to join two filled paragraphs, but the insertion point was not where the experiment expected, see below).

## Leaving the ruler

With the ruler active (spec/ruler.md), a click in the text makes the ruler inactive and does nothing else: the insertion point is then at the start of the paragraph the ruler applied to, not where the click was. In all three variants that relied on it (joinback, joinfwd, split), text typed next went to the start of the paragraph.

## Open questions

- Which ruler the joined paragraph keeps when both paragraphs have text (E1 run again).
- A selection of mixed formats replaced by typing (E1's mixed variant).
- Formats of pasted text, and of text typed after a Style command at an insertion point that then moves.

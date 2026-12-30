// Look & Feel: what the page says of its two looks where the user chooses between them (dialogs.js): two sentences at
// most, as the pictures tell the rest. The Mac application has its own in mac/Sources/WriteThen/LookChoice.swift. The
// pictures are made by docs/guide/pictures.sh, for both; the one of another language has its code behind the name,
// look-modern-nl.png.

export const LOOKS = [
  { name: "Modern", picture: "look-modern.png", lines: [
    "Looks like the other programs of today.",
    "Its keys and its Undo work as they do there.",
  ] },
  { name: "Classic", picture: "look-classic.png", lines: [
    "Looks like a program of 1990, in black and white.",
    "Its keys and its Undo are those of WriteNow.",
  ] },
];

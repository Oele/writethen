// Look & Feel: what the page says of its two looks where the user chooses between them (dialogs.js). What becomes
// different between them gets its line here, and for the Mac application in
// mac/Sources/WriteThen/LookChoice.swift. The pictures are made by docs/guide/pictures.sh, for both; the one of
// another language has its code behind the name, look-modern-nl.png.

export const LOOKS = [
  { name: "Modern", picture: "look-modern.png", lines: [
    "Looks like the other programs of today.",
    "The page fills the window, with the ruler above it.",
    "What you select turns blue.",
    "Its keys and its Undo are those of other programs today.",
  ] },
  { name: "Classic", picture: "look-classic.png", lines: [
    "Looks like a program of 1990: black and white, with letters of its own.",
    "The document is a window on a desk, which you drag by its title.",
    "What you select turns white on black.",
    "Its keys and its Undo are those of WriteNow.",
  ] },
];

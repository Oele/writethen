// File ▸ Save As Default Document (spec/export.md): what a new document starts with.

import { base64, bytesOf } from "./core.js";
import { alertBox } from "./dialogs.js";
import { host, keep, kept } from "./host.js";

const KEPT = "writethen.default-document";

export function newDocument(Session) {
  const start = kept(KEPT);
  return (start && Session.startingWith(bytesOf(start))) || Session.create();
}

/** A text file's document, which looks as a new one would. */
export function textDocument(Session, text, breaks) {
  const start = kept(KEPT);
  return (start && Session.openTextLike(bytesOf(start), text, breaks)) || Session.openText(text, breaks);
}

/** Asks as WriteNow does, or in Modern in words that say what it is. The way back to a document as WriteThen makes one
    is a button of its own: WriteNow has none. */
export async function saveAsDefault(session, name, classic) {
  const [there, yes, back] = [!!kept(KEPT), ...(classic ? ["Replace", "Restore Original"] : ["Begin Like This", "Begin Empty Again"])];
  const answer = classic
    ? await alertBox(`Replace existing WriteThen Default Document with “${name}”?`, ["Cancel", yes, ...(there ? [back] : [])])
    : await alertBox(`Do you want every new document to begin like “${name}”, with all its words?`, ["Cancel", yes, ...(there ? [back] : [])],
      there ? "Now they begin like the document for which you chose this before."
        : "Its styles, paper and margins go with it. Choose this command once more to begin empty again.");
  const text = answer === yes ? base64(session.bytes("default_document")) : null;
  if ((text || answer === back) && !(await keep(KEPT, text))) {
    alertBox(host ? "WriteThen cannot keep it: there is no room for it, or none is allowed."
      : "The browser does not keep it: there is no room for it, or none is allowed.", ["OK"]);
  }
}

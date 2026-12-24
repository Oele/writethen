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

/** Asks as WriteNow does. The way back to a document as WriteThen makes one is a button of its own:
    WriteNow has none. */
export async function saveAsDefault(session, name) {
  const more = kept(KEPT) ? ["Restore Original"] : [];
  const answer = await alertBox(`Replace existing WriteThen Default Document with “${name}”?`, ["Cancel", "Replace", ...more]);
  const text = answer === "Replace" ? base64(session.bytes("default_document")) : null;
  if ((text || answer === "Restore Original") && !(await keep(KEPT, text))) {
    alertBox(host ? "WriteThen cannot keep it: there is no room for it, or none is allowed."
      : "The browser does not keep it: there is no room for it, or none is allowed.", ["OK"]);
  }
}

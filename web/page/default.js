// File ▸ Save As Default Document (spec/export.md): what a new document starts with. The browser
// keeps it.

import { base64, bytesOf } from "./core.js";
import { alertBox } from "./dialogs.js";

const KEPT = "writethen.default-document";
const kept = () => {
  try { return localStorage.getItem(KEPT); } catch { return null; }
};

export function newDocument(Session) {
  const start = kept();
  return (start && Session.startingWith(bytesOf(start))) || Session.create();
}

/** Asks as WriteNow does. The way back to a document as WriteThen makes one is a button of its own:
    WriteNow has none. */
export async function saveAsDefault(session, name) {
  const more = kept() ? ["Restore Original"] : [];
  const answer = await alertBox(`Replace existing WriteThen Default Document with “${name}”?`, ["Cancel", "Replace", ...more]);
  try {
    if (answer === "Replace") localStorage.setItem(KEPT, base64(session.bytes("default_document")));
    else if (answer === "Restore Original") localStorage.removeItem(KEPT);
  } catch {
    alertBox("The browser does not keep it: there is no room for it, or none is allowed.", ["OK"]);
  }
}

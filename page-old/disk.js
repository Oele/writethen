// The user's own files, where the browser lets a page write in them once the user agrees: Chrome and Edge, with the
// File System Access API. Elsewhere, and where the browser refuses it, as in a frame of another site or by a setting,
// documents come in through an input and go out as downloads (writethen.js).

import { Unreadable, host } from "./host.js";

/** Whether the browser has refused one of its dialogs. */
let refused = false;
const isFramed = () => {
  try {
    return !top.document;
  } catch {
    return true;
  }
};
/** Whether the page can ask with the browser's dialogs which file is meant, and write in it. */
export const writes = () => !host && !refused && typeof window.showSaveFilePicker === "function" && !isFramed();

let down = false; // whether a key is
for (const [event, now] of [["keydown", true], ["keyup", false]]) window.addEventListener(event, () => (down = now), true);
window.addEventListener("blur", () => (down = false));
/** What the browser asks takes the keyboard. A key that is still down then goes on there, as a Return that answers at
    once; and Chrome opens its own Save Page As… too, as long as it has not heard that the page took ⌘S. A Mac does not
    tell that a key is let go while Command is held. */
const letGo = () => down && new Promise((then) => {
  setTimeout(then, 400);
  window.addEventListener("keyup", () => setTimeout(then), { once: true, capture: true });
});

/** One of the browser's dialogs: what it gives, null for Cancel, or undefined if the browser refuses it. */
async function ask(dialog, options) {
  await letGo();
  try {
    return await window[dialog](options);
  } catch (error) {
    if (error.name === "AbortError") return null;
    // Not for good if the click was only too long ago.
    refused = navigator.userActivation?.isActive !== false;
    return undefined;
  }
}
/** The file to open: of any kind, as those of an old Macintosh have no extension. */
export async function pickOpen() {
  const picked = await ask("showOpenFilePicker", {});
  return picked && picked[0];
}
/** Where a file is to go, with a name proposed, of a `kind` as dialogs.js has it, and in the folder where the file
    `beside` is. The browser empties a file that is there already: it has to be written at once. */
export const pickPlace = (suggestedName, { label, mime, extension }, beside) => ask("showSaveFilePicker", {
  suggestedName, types: [{ description: label, accept: { [mime]: [extension] } }], ...(beside && { startIn: beside }),
});

/** What the file of a handle is now. */
export const fileOf = (handle) => handle.getFile().catch((cause) => {
  throw new Unreadable(`“${handle.name}” cannot be read.`, { cause });
});

const digest = async (bytes) => new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
/** A document's own file: its handle, and what it `was` when it was read or written here last. A copy for after a crash
    keeps it like this (recover.js). */
export const ownFile = async (handle, bytes) => ({ handle, was: await digest(bytes) });

/** Puts bytes in such a file: null, or why not: "refused" by the user or the browser, "changed" by another program,
    which does not matter with `anyhow`, "gone", or "failed". Until the end the browser writes in another file beside it,
    so it always is the old one or the new one, whole. */
export async function writeFile(own, bytes, anyhow = false) {
  const { handle } = own;
  const mode = { mode: "readwrite" };
  try {
    if ((await handle.queryPermission(mode)) !== "granted") {
      await letGo();
      if ((await handle.requestPermission(mode)) !== "granted") return "refused";
    }
  } catch {
    return "refused"; // It only asks when something was clicked just now.
  }
  let out;
  try {
    const before = anyhow ? null : await handle.getFile();
    if (before && (await digest(await before.arrayBuffer())).some((n, k) => n !== own.was[k])) return "changed";
    out = await handle.createWritable();
    await out.write(bytes);
    if (before) {
      const now = await handle.getFile();
      if (now.lastModified !== before.lastModified || now.size !== before.size) {
        await out.abort();
        return "changed";
      }
    }
    await out.close();
  } catch (error) {
    out?.abort().catch(() => {});
    return error.name === "NotFoundError" ? "gone" : "failed";
  }
  own.was = await digest(bytes);
  return null;
}

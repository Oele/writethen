// The program the page is in, if it is in one: desktop/ gives WriteThen windows of its own, with the
// computer's files, fonts, clipboard and printers. In a browser `host` is null, and the page does
// what a page can.

/** Set by the program before the page's first script (desktop/src/window.rs). */
const start = globalThis.writethenHost;

const address = (what) => `host/${encodeURIComponent(JSON.stringify(what))}`;

/** Asks the program (desktop/src/ask.rs): its answer, or null where it has none, as after Cancel. */
async function ask(what, body) {
  const answer = await fetch(address(what), { method: "POST", body });
  if (!answer.ok) throw new Error(await answer.text());
  return answer.status === 204 ? null : answer;
}
const told = async (what, body) => (await (await ask(what, body))?.json()) ?? null;

/** The same while the page waits, so that nothing the user does comes before it is done. */
function askNow(what, body) {
  const request = new XMLHttpRequest();
  request.open("POST", address(what), false);
  request.send(body);
  return { status: request.status, text: request.responseText };
}
/** Puts bytes in a file: null, or what went wrong. */
function put(what, bytes) {
  const { status, text } = askNow(what, bytes);
  return status === 204 ? null : { changed: status === 409, message: text };
}

/** A file of the computer, with what the page needs of a browser's File. The program knows where it
    is; one without a name, for which that is null, is a new document that nobody has saved. */
class HostFile {
  constructor({ file, name, type }) {
    Object.assign(this, { id: file, name, type: type ?? "" });
  }
  async arrayBuffer() {
    return (await ask({ ask: "read", file: this.id })).arrayBuffer();
  }
}
/** A file that the browser gave a name of, but not what is in it. */
export class Unreadable extends Error {}
/** The bytes of a file, the computer's or a browser's File. What asked for them ends if they cannot be
    read, and the page says so (writethen.js). */
export async function contents(file) {
  try {
    return new Uint8Array(await file.arrayBuffer());
  } catch (error) {
    throw file instanceof HostFile ? error : new Unreadable(`“${file.name}” cannot be read.`, { cause: error });
  }
}
const file = async (what) => {
  const given = await told(what);
  return given && new HostFile(given);
};

export const host = start ? {
  /** What a new document is called here in English, and the languages of the computer, the first one first. */
  untitled: start.untitled,
  languages: start.languages,
  /** The file this window was opened for, or null; or a copy that was left behind, as `back` with its
      bytes, its own file and what is in that. */
  opened: async () => {
    const given = await told({ ask: "opened" });
    if (!given?.back) return given && new HostFile(given);
    const { back, name } = given;
    const bytes = async (from) => new Uint8Array(await new HostFile({ file: from, name }).arrayBuffer());
    const own = back.own === null ? null : new HostFile({ file: back.own, name });
    const saved = own && (await bytes(back.own).catch(() => null));
    return { back: { ...back, name, named: !!own, own, saved, bytes: await bytes(given.file) } };
  },
  // The dialogs: a document to open, and another file.
  open: () => file({ ask: "open" }),
  choose: (title) => file({ ask: "choose", title }),
  /** The files of the drop that the page was just told of. WebView2 shows them to the page, and tells the program where
      they are if the page passes them on; WebKitGTK has told that already. */
  dropped: async (files) => {
    window.chrome?.webview?.postMessageWithAdditionalObjects("dropped", files);
    return (await told({ ask: "dropped" })).map((given) => new HostFile(given));
  },
  /** The document that a letter calls `name`, if it is beside the letter. */
  find: (name) => file({ ask: "find", name }),
  /** A window for a file, or with a new document. */
  show: (given) => ask({ ask: "show", file: given?.id }),
  /** The window with the guide. */
  guide: () => ask({ ask: "guide" }),
  /** For the end of the View menu: the documents' `windows` in the order they were made, each as {window, name, front};
      and whether the program can do `cleanUp` and `sendBehind` now. */
  windows: () => JSON.parse(askNow({ ask: "windows" }).text),
  raise: (window) => ask({ ask: "raise", window }),
  sendBehind: () => ask({ ask: "send-behind" }),
  cleanUp: (arrangement) => ask({ ask: "clean-up", arrangement }),
  /** One with letters, as bytes, that nobody has saved yet. */
  letters: (bytes) => ask({ ask: "letters" }, bytes),
  /** The document of this window is now that of a file, or of none. */
  adopt: (given) => askNow({ ask: "adopt", file: given?.id }),
  /** The document has changes that are not saved, or has none any more. */
  changed: (changed) => ask({ ask: "changed", changed }),
  /** Whether its file is one of a program for mail, which nobody finds again: Save asks for a place first. */
  lent: () => JSON.parse(askNow({ ask: "lent" }).text),
  /** Saves in that file: null, or {changed, message}. `changed`: another program has changed the
      file, and `replace` was not said. */
  save: (bytes, replace) => put({ ask: "save", replace }, bytes),
  /** The copy of the document while that is not saved: bytes, with its name and format; and how it goes, or
      is left for another version. */
  keepCopy: (bytes, { name, format }) => ask({ ask: "keep-copy", name, format }, bytes),
  dropCopy: () => ask({ ask: "drop-copy" }),
  /** The page begins to show a copy, or has done it: if it ends between the two, `back.tried` is set the
      next time. */
  tryCopy: (now) => ask({ ask: "try-copy", now }),
  leaveCopy: () => ask({ ask: "leave-copy" }),
  /** Asks where, with the type of this number in `types` chosen: {file, name, type, own}, or null; `own` is whether
      that is the document's present file. */
  saveAs: (name, types, chosen) => told({ ask: "save-as", name, types, chosen }),
  /** Puts bytes there; with `own` it is the document's file from then on. */
  write: ({ file }, bytes, own) => put({ ask: "write", file, own }, bytes),
  /** The region that the system was set to, as in "NL", or "". */
  region: () => start.region,
  kept: async (name) => (await (await ask({ ask: "kept", name }))?.text()) ?? null,
  fonts: () => told({ ask: "fonts" }),
  /** Whether the web view leaves a screen reader without some of what the page tells it (reader.js). */
  mute: start.mute,
  /** Whether the system said at the start that something reads the screen aloud, and whether it does now; the page gives
      that more of the text at a time (reader.js). */
  read: start.read,
  isRead: async () => (await told({ ask: "is-read" })) ?? false,
  /** Has a screen reader say something. */
  say: (text) => ask({ ask: "say" }, text),
  /** The clipboard: {all, text, rtf} to copy; to paste {all, text, rtf, image, files}, `rtf` and
      `image` in base 64, and `files` the pictures among those that were copied where the computer shows its files. */
  copy: (clip) => askNow({ ask: "copy" }, JSON.stringify(clip)),
  clipboard: () => {
    const { files, ...found } = JSON.parse(askNow({ ask: "clipboard" }).text);
    return { ...found, files: files.map((given) => new HostFile(given)) };
  },
  /** Prints the page's print view, so many pages on paper of this size in points. */
  print: (width, height, pages) => ask({ ask: "print", width, height, pages }),
  /** Whether it prints one sheet at a time, and the present one: which page it is, from 0, and that it is the nth, from
      0, of so many. */
  sheets: start.sheet !== undefined,
  sheet: () => start.sheet,
  close: () => ask({ ask: "close" }),
  /** The page cannot go on: the window can only close, and its document open again from the copy. */
  stopped: () => ask({ ask: "stopped" }),
  quit: () => ask({ ask: "quit" }),
  /** Whether this window is the one to ask which look the user wants. */
  asksLook: () => told({ ask: "asks-look" }),
  /** `ask` is called when the window is to close; it calls `close` if it may. With `quits` every window was asked. */
  onclose: (ask) => (start.onclose = (quits) => void ask(quits)),
  /** `ask` is called before that for Quit, in one window after the other: whether this one may close. */
  onquit: (ask) => (start.onquit = ask),
  /** `heard` gets the name of what another window has kept. */
  onkept: (heard) => (start.onkept = (name, text) => {
    start.kept[name] = text;
    heard(name);
  }),
} : null;

/** What was kept under a name, by the program or by the browser, or null. */
export function kept(name) {
  if (host) return start.kept[name] ?? null;
  try { return localStorage.getItem(name); } catch { return null; }
}

/** Keeps a text for the next time, or with null forgets it: whether that worked. */
export async function keep(name, text) {
  try {
    if (host) {
      start.kept[name] = text;
      await (text === null ? ask({ ask: "forget", name }) : ask({ ask: "keep", name }, text));
    } else if (text === null) localStorage.removeItem(name);
    else localStorage.setItem(name, text);
    return true;
  } catch {
    return false;
  }
}

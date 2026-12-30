// The copy that is kept of a changed document until it is saved or given up, to bring it back after a
// crash or a power cut. The program round the page keeps it in a file (desktop/src/recover.rs), a browser
// in IndexedDB, for each tab its own. It never leaves the computer. It may not disturb the work either:
// where nothing can be kept, nothing is, and nobody is told.

import { IOS } from "./core.js";
import { host } from "./host.js";

/** A copy is made when nothing has changed for this long, in milliseconds. On an iPhone and an iPad the browser never asks
    whether the page may go, and a finger easily lets it: there is less time in which something is lost. */
const QUIET = IOS ? 1_000 : 3_000;
/** While someone goes on typing there is one this often. */
const LONGEST = IOS ? 5_000 : 30_000;
/** What a copy looks like. Whoever changes that takes the next number, and still reads the older ones: that of a Word
    document is another, as those that know the first one only would save WriteNow's file in its place. */
export const [FORMAT, OF_WORD] = [1, 2];
export const isKnown = (format) => format === FORMAT || format === OF_WORD;

/** Calls `f` before anything that the user does in the page. That the page shows its document anew says nothing of that:
    it does so by itself in a window of another size, and until the next page has come after it was let go. */
export function onUser(f) {
  for (const kind of ["keydown", "beforeinput", "pointerdown", "click", "cut", "paste", "drop"]) window.addEventListener(kind, f, true);
}

const formatOf = ({ word }) => (word ? OF_WORD : FORMAT);

const STORE = "copies";
/** Marks the copy of a tab that was closed on purpose: a page that goes has no time for the database. */
const CLOSED = "writethen.closed.";
/** Marks a copy that is being shown: if that ended a page, the next one asks before it tries. */
const TRIED = "writethen.tried.";

/** The copies in the browser. A tab holds a lock as long as it lives, however it ends, so that no other
    takes its copy for one that was left behind. */
const browser = {
  id: null,
  database: null,
  /** There is no database, as in some private windows. */
  broken: false,
  /** Those this version cannot read. */
  passed: new Set(),

  open: () => new Promise((resolve, reject) => {
    const asked = indexedDB.open("writethen", 1);
    asked.onupgradeneeded = () => asked.result.createObjectStore(STORE, { keyPath: "id" });
    asked.onsuccess = () => {
      // Safari can lose it, and the user can throw away what the browser keeps: the next copy opens it anew.
      asked.result.onclose = () => (browser.database = null);
      resolve(asked.result);
    };
    asked.onerror = () => reject(asked.error);
  }),
  async ask(mode, what) {
    const database = await (this.database ??= this.open()).catch((error) => {
      this.broken = true;
      throw error;
    });
    return new Promise((resolve, reject) => {
      // Strict: on the disk, not on its way there.
      const work = database.transaction(STORE, mode, { durability: "strict" });
      const asked = what(work.objectStore(STORE));
      work.oncomplete = () => resolve(asked.result);
      work.onabort = () => reject(work.error);
    });
  },
  /** Takes the lock of a tab: a function that gives it back, or null while that tab lives. */
  hold: (id) => new Promise((resolve, reject) => {
    navigator.locks.request(`writethen-copy-${id}`, { ifAvailable: true }, (lock) => {
      if (lock) return new Promise((release) => resolve(release));
      resolve(null);
    }).catch(reject);
  }),

  async put(bytes, about) {
    if (!this.id) {
      const id = crypto.randomUUID();
      if (await this.hold(id)) this.id = id;
    }
    const put = (own) => this.ask("readwrite", (copies) => copies.put({ ...about, own, id: this.id, format: formatOf(about), when: Date.now(), bytes }));
    // Without its file (disk.js) where the browser does not keep that.
    await put(about.own).catch((error) => (about.own ? put(null) : Promise.reject(error)));
  },
  drop() {
    this.trying(false);
    return this.ask("readwrite", (copies) => copies.delete(this.id));
  },
  trying(now) {
    if (now) localStorage.setItem(TRIED + this.id, "");
    else localStorage.removeItem(TRIED + this.id);
  },
  /** The tab goes, and its document was saved or given up. */
  close() {
    localStorage.setItem(CLOSED + this.id, "");
    return this.drop();
  },
  /** The page is back after all, from the browser's memory. */
  reopen() {
    localStorage.removeItem(CLOSED + this.id);
  },

  /** Forgets what tabs have marked that are gone. */
  async sweep() {
    for (const name of Object.keys(localStorage).filter((name) => name.startsWith(CLOSED))) {
      const id = name.slice(CLOSED.length);
      const release = await this.hold(id);
      if (!release) continue;
      await this.ask("readwrite", (copies) => copies.delete(id));
      localStorage.removeItem(name);
      release();
    }
  },
  /** The copies there are: first those that this version can read and that have not ended a page yet, and of
      them the newest. */
  async list() {
    const all = (await this.ask("readonly", (copies) => copies.getAll())).filter(({ id }) => !this.passed.has(id));
    const tried = ({ id }) => localStorage.getItem(TRIED + id) !== null;
    const strange = (copy) => (!isKnown(copy.format) ? 2 : tried(copy) ? 1 : 0);
    return all.sort((a, b) => strange(a) - strange(b) || b.when - a.when);
  },
  /** One whose tab is gone, for this tab from now on; null if there is none. */
  async take() {
    for (const { id } of await this.list()) {
      const release = await this.hold(id);
      if (!release) continue;
      const copy = await this.ask("readonly", (copies) => copies.get(id));
      if (copy && localStorage.getItem(CLOSED + id) === null) {
        this.id = id;
        this.release = release;
        copy.tried = localStorage.getItem(TRIED + id) !== null;
        return copy;
      }
      release();
    }
    return null;
  },
  /** Leaves it as it is, for another tab or another version. */
  leave() {
    this.passed.add(this.id);
    this.id = null;
    this.release();
  },
  /** Whether there is another one to bring back. */
  async more() {
    const held = new Set((await navigator.locks.query()).held.map(({ name }) => name));
    return (await this.list()).some(({ id, format }) => isKnown(format) && !held.has(`writethen-copy-${id}`));
  },
};

const program = {
  put: (bytes, about) => host.keepCopy(bytes, { ...about, format: formatOf(about) }),
  drop: () => host.dropCopy(),
  trying: (now) => host.tryCopy(now),
  leave: () => host.leaveCopy(),
};

/** The page tells whether its document has changed, gives the copy (null while it is as it was the last
    time) and what it is called; `untouched` is whether another document may take its place. `show` shows
    a copy that was left behind, calls its other argument when that has worked, and asks the user: true if it
    stays, false if it is to go, and null if it is to be left alone, as when this version cannot read it. */
export function buildRecovery({ changed, copy, about, untouched, show }) {
  const place = host ? program : navigator.locks && window.crypto?.randomUUID ? browser : { broken: true };
  let since = null; // when the first change came that is not in the copy
  let timer;
  let there = false; // whether there is a copy, or one on its way
  let busy = false;
  let last = Promise.resolve();
  let offered = false; // the user has not answered yet whether to keep what was brought back
  let asked = false; // the browser has asked whether the page may go, and the user did nothing since
  let stays = false; // and is there after all
  let made = null; // when the copy that is there was made
  let over = false;

  /** One after the other, and nothing goes wrong. */
  const then = (job) => (last = last.then(job).catch(() => {}));

  function make() {
    if (over || since === null || place.broken) return;
    if (busy) return wait(QUIET);
    // One that goes makes none; when it is still there a while after the question, the user stays.
    if (asked && !stays) {
      stays = true;
      return wait(QUIET);
    }
    since = null;
    if (!changed()) return clean();
    const bytes = copy();
    if (!bytes) return;
    [there, busy] = [true, true];
    const called = about();
    const now = Date.now();
    then(() => place.put(bytes, called).then(() => (made = now))).then(() => (busy = false));
  }
  function wait(time) {
    clearTimeout(timer);
    // Not between two keys, where the browser can tell.
    timer = setTimeout(() => (window.requestIdleCallback ? requestIdleCallback(make, { timeout: QUIET }) : make()), time);
  }

  /** Something may have changed, or been saved. */
  function touched() {
    if (!changed()) return clean();
    const now = performance.now();
    since ??= now;
    wait(Math.max(0, Math.min(QUIET, since + LONGEST - now)));
  }

  /** There is nothing to save. But while the user is asked about a copy, that is of the empty document behind the
      question, which is shown anew when the window gets another size: the copy is still the only one there is. */
  const clean = () => offered || forget();

  /** The document was saved or given up. */
  function forget() {
    clearTimeout(timer);
    since = null;
    if (!there) return;
    [there, made] = [false, null];
    then(() => place.drop());
  }

  /** Shows a copy that was left behind, which is this page's from now on: whether it, or a new document,
      has the window now. */
  async function bring(left) {
    [there, offered, made] = [true, true, left.when];
    const keeps = await show(left, (now) => place.trying(now));
    offered = false;
    if (keeps === null) {
      there = false;
      await place.leave();
    } else if (!keeps) forget();
    return keeps;
  }

  /** Looks in the browser for what was left behind: one document for this tab, and a tab for the next. */
  async function look() {
    if (place !== browser) return;
    await browser.sweep();
    for (;;) {
      if (!untouched()) return;
      const left = await browser.take();
      if (!left) return;
      if (!untouched()) return browser.leave();
      if (await bring(left)) break;
      await last;
    }
    if (await browser.more()) window.open(location.href, "_blank", "noopener");
  }

  /** The page can only be left, and not because the user is done with the document: the copy stays as it
      is. When it was made, or null. */
  function stop() {
    clearTimeout(timer);
    over = true;
    return made;
  }

  // It may be the last that is heard of a page on a telephone.
  document.addEventListener("visibilitychange", () => document.hidden && make());
  if (!host) {
    window.addEventListener("beforeunload", () => {
      asked = !over && changed() && !offered;
      stays = false;
    });
    // Who does something here stayed.
    onUser(() => (asked = false));
    window.addEventListener("pagehide", (e) => {
      if (over || !browser.id || (changed() && !asked)) return;
      try {
        if (e.persisted) localStorage.setItem(CLOSED + browser.id, "");
        else browser.close().catch(() => {});
      } catch { /* Then it is brought back once too often. */ }
    });
    window.addEventListener("pageshow", (e) => e.persisted && browser.id && browser.reopen());
  }
  return { touched, forget, bring, stop, look: () => look().catch(() => {}) };
}

// The page on a server of its own, and patience, for every browser it is tried in.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";

/** How long something may take to come about, in milliseconds: the computer may be busy. */
export const PATIENCE = 20_000;
const SITE = fileURLToPath(new URL("../../target/web/", import.meta.url));
const TYPES = {
  html: "text/html; charset=utf-8", js: "text/javascript", css: "text/css", wasm: "application/wasm", svg: "image/svg+xml",
  txt: "text/plain; charset=utf-8", ttf: "font/ttf", png: "image/png",
};

/** What a page asked the program round it for (web/page/host.js), one word each, the newest last: the server
    answers in the program's stead, as one that has no fonts of its own, and one window. */
export const asked = [];
export const answers = {
  fonts: [], lent: false, windows: { windows: [{ window: 0, name: "Untitled", front: true }], cleanUp: true, sendBehind: false },
};

/** Files that the server does not give for a while, as if the network were gone. Playwright's setOffline does not hold
    for what the worker fetches. */
export const gone = new Set();

/** What the server waits for before it gives a file, by its name, or answers one of those words: a function that gets
    the question and what is sent with it, and may give another answer: bytes, a status, or what goes as JSON; for a file
    a status only; until the end of the test. In a page that is there already it is better than Playwright's `page.route`:
    Chromium says that it has begun before the page knows of it, and what the page asks for next may go past it. */
export const held = new Map();

/** Serves target/web, with `head` before everything else in the page: its address, and `close`, after which
    nothing answers there. `hear` gets what a page posts to it. */
export async function serve(head = "", hear = () => {}) {
  const server = createServer(async (request, response) => {
    const { pathname } = new URL(request.url, "http://localhost");
    if (request.method === "POST") {
      const [, what] = pathname.split("/host/");
      const question = what && JSON.parse(decodeURIComponent(what));
      if (question) asked.push(question.ask);
      // Null from a page that went away while it was sending, as at the end of a test.
      const sent = await new Response(request).arrayBuffer().then(Buffer.from, () => null);
      if (!sent) return;
      if (!question) {
        hear(String(sent));
        return response.end();
      }
      const { ask } = question;
      const answer = (await held.get(ask)?.(question, sent)) ?? answers[ask] ?? 204;
      if (typeof answer === "number") response.statusCode = answer;
      else response.write(answer instanceof Uint8Array ? answer : JSON.stringify(answer));
      return response.end();
    }
    const name = pathname === "/" ? "index.html" : pathname.slice(1);
    if (gone.has(name)) return request.socket.destroy();
    const status = await held.get(name)?.();
    if (typeof status === "number") return response.writeHead(status).end();
    const known = /^[\w-]+(\/[\w-]+)*(\.\w+)?$/.test(name);
    let content = known && (await readFile(SITE + name).catch(() => null));
    if (head && name === "index.html") content = String(content).replace("<title>", `${head}<title>`);
    response.writeHead(content ? 200 : 404, { "content-type": TYPES[name.split(".").at(-1)] ?? "application/octet-stream" });
    response.end(content || "");
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const close = () => new Promise((resolve) => (server.close(resolve), server.closeAllConnections()));
  return { address: `http://127.0.0.1:${server.address().port}/`, close };
}

/** Waits until `get` gives what is wanted, and fails with what it gave last. */
export async function becomes(what, get, wanted) {
  const end = Date.now() + PATIENCE;
  for (;;) {
    const actual = await get();
    if (isDeepStrictEqual(actual, wanted)) return;
    if (Date.now() > end) {
      const message = `${what}: ${JSON.stringify(actual)} instead of ${JSON.stringify(wanted)}`;
      throw new assert.AssertionError({ message, actual, expected: wanted, operator: "becomes" });
    }
    await new Promise((resolve) => setTimeout(resolve, 40));
  }
}

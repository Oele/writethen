// The page without a network, and as an application of the computer.

import assert from "node:assert/strict";
import { CHROMIUM, pageTest } from "./page.mjs";
import { held } from "./site.mjs";

pageTest("without a network", async (tab) => {
  const { page } = tab;
  await tab.kept();
  await page.context().setOffline(true);
  await tab.reload();
  await tab.type("No network here");
  await tab.shows("No network here");
  // The word list is asked for only now.
  await tab.menu("Edit", "Check Spelling…");
  await page.locator("#spelling").waitFor();
  assert.equal(await page.evaluate(async () => (await fetch("words/english.txt")).ok), true);
  // And the pictures of the two looks, for the window at the first start.
  const pictures = ["look-modern.png", "look-classic.png"];
  assert.deepEqual(await page.evaluate((all) => Promise.all(all.map(async (name) => (await fetch(name)).ok)), pictures), [true, true]);
  await page.context().setOffline(false);
});

pageTest("while its server is in trouble the page is what it was the last time", async (tab) => {
  await tab.kept();
  const files = ["index.html", "writethen.js", "style.css", "writethen_web.wasm", "guide/index.html"];
  for (const file of files) held.set(file, () => 503);
  await tab.reload();
  await tab.type("All the same");
  await tab.shows("All the same");
  assert.equal(await tab.page.evaluate(async () => (await fetch("guide/")).ok), true);
});

pageTest("where the browser can keep nothing the page opens from the network", async (tab) => {
  await tab.kept();
  const [worker] = tab.page.context().serviceWorkers();
  await worker.evaluate(() => (caches.open = () => Promise.reject(new DOMException("Unexpected internal error.", "UnknownError"))));
  await tab.reload();
  await tab.type("All the same");
  await tab.shows("All the same");
}, { skip: !CHROMIUM }); // Playwright does not reach its worker.

pageTest("the description for installing it", async (tab) => {
  const { page } = tab;
  const described = await page.evaluate(async () => (await fetch(document.querySelector("link[rel=manifest]").href)).json());
  assert.equal(described.name, "WriteThen");
  assert.deepEqual(Object.values(described.file_handlers[0].accept).flat(), [".wn", ".mw", ".rtf", ".docx", ".txt", ".text"]);
  const icon = await page.evaluate(async (icon) => (await fetch(icon)).ok, described.icons[0].src);
  assert.equal(icon, true);
});

pageTest("a file the computer opens with it", async (tab) => {
  const { page } = tab;
  await page.addInitScript(() => Object.defineProperty(window, "launchQueue", { value: { setConsumer: (f) => { window.launch = f; } } }));
  await tab.reload();
  const launch = (name, text) => page.evaluate(([name, text]) => {
    window.launch({ files: [{ getFile: async () => new File([text], name) }] });
  }, [name, text]);
  await launch("note.txt", "From the desktop");
  await tab.shows("From the desktop");
  await tab.type("X");
  // A changed document asks, once.
  await launch("letter.rtf", "{\\rtf1 Another}");
  await tab.answer("Cancel");
  await tab.shows("XFrom the desktop");
  await launch("letter.rtf", "{\\rtf1 Another}");
  await tab.answer("Don’t Save");
  await tab.shows("Another");
});

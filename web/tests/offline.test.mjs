// The page without a network, and as an application of the computer.

import assert from "node:assert/strict";
import { pageTest } from "./page.mjs";

pageTest("without a network", async (tab) => {
  const { page } = tab;
  await page.evaluate(() => navigator.serviceWorker.ready);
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

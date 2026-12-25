// Look & Feel: the two pop-ups at the right of the menu bar, and the window that has the user choose once.

import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";
import { answers, asked } from "./site.mjs";

const TITLE = "Look & Feel";
const pops = (tab) => tab.page.locator("#pop-ups .menu > button");
/** What the pop-ups show, and what a screen reader calls them. */
const shown = (tab) => pops(tab).evaluateAll((all) => all.flatMap((b) => [b.textContent, b.ariaLabel]));
const look = (tab) => tab.page.evaluate(() => (document.documentElement.dataset.appearance === "classic" ? "Classic" : "Modern"));
const choose = async (tab, which, item) => {
  await pops(tab).nth(which).click();
  await tab.page.locator("#pop-ups .open .items button").getByText(item, { exact: true }).click();
};
const items = (tab) => tab.page.locator("#menus .open .items button").evaluateAll((all) =>
  all.map((b) => `${b.ariaChecked === "true" ? "✓ " : ""}${b.firstChild.textContent}`));
/** The name of the dialog that is open, or its message. */
const open = (tab) => tab.page.evaluate(() => {
  const box = document.getElementById("dialog");
  return box.open ? box.ariaLabel ?? box.querySelector("p").textContent : null;
});
const chosen = (tab) => tab.dialog.locator("input:checked").evaluate((input) => [input.closest("label").querySelector("b").textContent, input === document.activeElement]);

pageTest("two pop-ups show how large the pages are and the look, and change both", async (tab) => {
  assert.deepEqual(await shown(tab), ["100%", "Zoom: 100%", "Modern", "Look & Feel: Modern"]);
  await pops(tab).first().click();
  assert.deepEqual(await items(tab), ["50%", "75%", "✓ 100%", "125%", "150%", "200%", "300%", "400%", "Fit Width"]);
  await tab.press("Escape");
  for (const name of ["Modern", "Classic"]) {
    await choose(tab, 1, name);
    assert.equal(await look(tab), name);
    await choose(tab, 0, "150%");
    assert.deepEqual(await shown(tab), ["150%", "Zoom: 150%", name, `Look & Feel: ${name}`]);
    // Whatever else does it shows there too.
    await tab.menu("View", "Zoom In");
    assert.equal((await shown(tab))[0], "200%");
    await choose(tab, 0, "Fit Width");
    // Classic's window may get another width by it, and the pages with that.
    await becomes("the zoom that fits", () => tab.page.evaluate(() =>
      document.querySelector("#pop-ups button").textContent === `${Math.round(window.writethen.pages.zoom * 100)}%`), true);
    await pops(tab).first().click();
    assert.equal((await items(tab)).at(-1), "✓ Fit Width");
    await tab.press("Escape");
  }
  await tab.type("Seeds");
  await tab.shows("Seeds");
  await tab.reload();
  assert.equal((await shown(tab))[2], "Classic", "it is kept");
  await tab.menu("File", "WriteThen Preferences…");
  await tab.field(TITLE).selectOption({ label: "Modern" });
  await tab.answer("OK");
  assert.equal((await shown(tab))[2], "Modern");
});

pageTest("the pop-ups stay at the right, and a long name gives way", async (tab) => {
  const places = () => tab.page.evaluate(() => ["#menus", "#menus .name", "#pop-ups"].map((name) => document.querySelector(name).getBoundingClientRect().toJSON()));
  const [bar] = await places();
  await tab.choose("#file", `${"seeds ".repeat(60)}.rtf`, "{\\rtf1 Beans}");
  await tab.shows("Beans");
  await tab.type("a");
  await tab.shows("aBeans");
  for (const width of [1000, 500]) {
    await tab.page.setViewportSize({ width, height: 640 });
    const [now, name, pops] = await places();
    assert.ok(Math.abs(pops.right - width) < 5, "at the right");
    assert.ok(name.right <= pops.left + 1 || name.bottom <= pops.top + 1, "the name before or above them");
    if (width === 1000) assert.equal(now.height, bar.height, "in one row");
    const edited = tab.page.locator("#menus .name span").last();
    if (width === 1000) assert.ok((await edited.boundingBox()).x > name.x + 60, "what is said behind the name stays");
    assert.ok(now.right <= width);
  }
});

pageTest("the pop-ups by keyboard: with the menus, and as a part of the window", async (tab) => {
  const at = () => tab.page.evaluate(() => document.activeElement.ariaLabel ?? document.activeElement.textContent);
  await tab.press("F10", "End");
  assert.equal(await at(), "Look & Feel: Modern");
  await tab.press("ArrowLeft");
  assert.equal(await at(), "Zoom: 100%");
  await tab.press("ArrowRight", "Enter", "ArrowDown");
  assert.equal(await at(), "Classic");
  await tab.press("Enter");
  assert.equal(await look(tab), "Classic");
  assert.equal(await tab.page.locator("#said").textContent(), "Classic", "a screen reader hears it");
  await tab.type("a");
  await tab.press("⇧F6");
  assert.equal(await at(), "Zoom: 100%");
  await tab.press("ArrowDown", "ArrowDown", "ArrowDown", "ArrowDown", "Enter");
  assert.equal((await shown(tab))[0], "125%");
  await tab.press("⇧F6", "F6");
  await tab.type("b");
  await tab.shows("ab");
});

const FIRST = { chosen: false };
/** The answer is kept when the window has closed, which is a moment after the key. */
const isKept = (tab) => becomes("the answer is kept", () => tab.page.evaluate(() => localStorage.getItem("writethen.look-chosen") !== null), true);
/** The page asks for nothing, and the text has the keyboard. */
async function silent(tab) {
  await tab.page.waitForTimeout(300);
  assert.deepEqual([await open(tab), await tab.page.evaluate(() => document.activeElement.id)], [null, "keys"]);
}

pageTest("its pictures are in the language of the page", async (tab) => {
  await becomes("the window", () => tab.page.evaluate(() => document.querySelector("dialog").open), true);
  const pictures = () => tab.dialog.locator("img").evaluateAll((all) =>
    Promise.all(all.map((i) => i.decode().then(() => [i.getAttribute("src"), i.naturalWidth, i.naturalHeight]))));
  assert.deepEqual(await pictures(), [["look-modern-nl.png", 672, 504], ["look-classic-nl.png", 672, 504]]);
  const words = (await tab.dialog.innerText()).split("\n").filter((line) => line.trim());
  assert.deepEqual(words, [
    "Modern of Klassiek?", "Je documenten zijn in allebei hetzelfde.",
    "Modern", "Ziet eruit als andere programma’s van nu.", "Sneltoetsen en Ongedaan maken werken ook zoals daar.",
    "Klassiek", "Ziet eruit als een programma uit 1990, in zwart-wit.", "Sneltoetsen en Ongedaan maken werken zoals in WriteNow.",
    "Je kunt altijd opnieuw kiezen, rechtsboven in het venster.", "OK",
  ]);
  // Each language of the program has its own.
  const missing = await tab.page.evaluate(async () => {
    const others = window.writethen.session.constructor.languages().map(({ code }) => code).filter((code) => code !== "en");
    const names = others.flatMap((code) => [`look-modern-${code}.png`, `look-classic-${code}.png`]);
    const there = await Promise.all(names.map((name) => fetch(name).then((answer) => answer.ok)));
    return names.length ? names.filter((_, k) => !there[k]) : ["no other language"];
  });
  assert.deepEqual(missing, []);
}, { ...FIRST, locale: "nl-NL" });

pageTest("the first time the user chooses a look, once: Return and Escape take Modern", async (tab, more) => {
  await becomes("the window", () => open(tab), TITLE);
  assert.deepEqual(await chosen(tab), ["Modern", true]);
  const pictures = await tab.dialog.locator("img").evaluateAll((all) => Promise.all(all.map((i) => i.decode().then(() => [i.naturalWidth, i.naturalHeight, i.width]))));
  assert.deepEqual(pictures, [[672, 504, 336], [672, 504, 336]], "two pixels to the point");
  // Another tab does not ask as well.
  const other = await more();
  await silent(other);
  await tab.press("Enter");
  await isKept(tab);
  await isKept(other);
  assert.equal(await look(tab), "Modern");
  for (const one of [tab, other]) {
    await one.reload();
    await silent(one);
  }
  await tab.page.evaluate(() => localStorage.removeItem("writethen.look-chosen"));
  await other.page.close();
  await tab.reload();
  await becomes("once more", () => open(tab), TITLE);
  await tab.press("Escape");
  await isKept(tab);
  assert.equal(await look(tab), "Modern", "Escape is an answer");
  await tab.reload();
  await silent(tab);
}, FIRST);

pageTest("Classic by the keyboard, and with the mouse Modern again", async (tab) => {
  await becomes("the window", () => open(tab), TITLE);
  await tab.press("ArrowRight", "Enter");
  await becomes("the look", () => look(tab), "Classic");
  await tab.reload();
  await silent(tab);
  assert.equal(await look(tab), "Classic");
  for (const [leave, after] of [[() => tab.press("Escape"), "Classic"], [() => tab.answer("OK"), "Modern"]]) {
    await tab.page.evaluate(() => localStorage.removeItem("writethen.look-chosen"));
    await tab.reload();
    await becomes("the window", () => open(tab), TITLE);
    assert.deepEqual(await chosen(tab), ["Classic", true]);
    await tab.dialog.locator("label", { hasText: "Modern" }).locator("img").click();
    await leave();
    await isKept(tab);
    assert.equal(await look(tab), after);
  }
}, FIRST);

pageTest("who has Classic already is asked with that, and who has chosen by another way is not asked", async (tab) => {
  await becomes("the window", () => open(tab), TITLE);
  await tab.page.evaluate(() => localStorage.setItem("writethen.preferences", '{"classic":true}'));
  await tab.reload();
  await becomes("the window", () => open(tab), TITLE);
  assert.deepEqual(await chosen(tab), ["Classic", true]);
  // Nothing is chosen by going away.
  await tab.reload();
  await becomes("the window", () => open(tab), TITLE);
  await tab.press("Enter");
  await isKept(tab);
  await tab.page.evaluate(() => localStorage.removeItem("writethen.look-chosen"));
  await choose(tab, 1, "Modern");
  await tab.reload();
  await silent(tab);
}, FIRST);

pageTest("in a program one window asks, which the program tells it", async (tab) => {
  const { page } = tab;
  await page.addInitScript(() => (window.writethenHost = { region: "US", kept: {} }));
  asked.length = 0;
  await tab.open();
  await becomes("the question", async () => asked.includes("asks-look"), true);
  await silent(tab);
  answers["asks-look"] = true;
  try {
    await tab.reload();
    await becomes("the window", () => open(tab), TITLE);
    await tab.press("Enter");
    await becomes("it is kept", async () => asked.includes("keep"), true);
  } finally {
    delete answers["asks-look"];
  }
}, FIRST);

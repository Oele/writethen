import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

const press = (tab, label) => tab.page.locator("#spelling button").filter({ hasText: new RegExp(`^${label}$`) }).click();
/** The word found, and the guesses or the message. */
const shown = async (tab) => {
  const guesses = tab.page.locator("#spelling .guesses");
  const buttons = await guesses.locator("button").allTextContents();
  return [await tab.selected(), buttons.length ? buttons.join(" ") : await guesses.textContent()];
};

pageTest("Check Spelling… from word to word", async (tab) => {
  await tab.type("The quikc brown fox jmps over the lazzy dog. Teh zork end.");
  await tab.press("⌘ArrowUp", "⌘e");
  await tab.page.locator("#spelling form").waitFor();
  await press(tab, "Check");
  await becomes("the first", () => shown(tab), ["quikc", "quick"]);
  await press(tab, "quick");
  // The guesses are the words one change away, in the order spec/spelling.md gives.
  await becomes("it goes on", () => shown(tab), ["jmps", "jumps amps imps umps"]);
  await press(tab, "Ignore");
  await becomes("Ignore", () => shown(tab), ["lazzy", "lazy jazzy lizzy"]);
  await press(tab, "lazy");
  await becomes("a word with a capital has guesses with one", async () => {
    const [word, guesses] = await shown(tab);
    return [word, guesses.split(" ")[0], guesses.split(" ").every((g) => /^[A-Z][a-z]*$/.test(g))];
  }, ["Teh", "The", true]);
  await press(tab, "The");
  await becomes("the last", async () => (await shown(tab))[0], "zork");
  await press(tab, "Learn");
  await becomes("the end", async () => (await shown(tab))[1], "No more misspelled words were found.");
  await tab.shows("The quick brown fox jmps over the lazy dog. The zork end.");

  // The word learned is known in the next document, the one ignored is not.
  await tab.page.locator("#spelling .close").click();
  await tab.menu("File", "New");
  await tab.answer("Don’t Save");
  await tab.shows("");
  await tab.type("zork jmps");
  await tab.menu("Edit", "Check Spelling…");
  await press(tab, "Check");
  await becomes("in the next document", async () => (await shown(tab))[0], "jmps");
  // And on the next visit.
  await tab.reload();
  await tab.type("zork wrod");
  await tab.press("⌘e");
  await press(tab, "Check");
  await becomes("after a reload", async () => { const [word, guesses] = await shown(tab); return [word, guesses.split(" ")[0]]; }, ["wrod", "word"]);
});

pageTest("typing goes on while the spelling panel is open", async (tab) => {
  await tab.type("wrod");
  await tab.press("⌘e");
  await tab.page.locator("#spelling form").waitFor();
  await press(tab, "Check");
  await becomes("the word is selected", () => tab.selected(), "wrod");
  await tab.type("word");
  await tab.shows("word");
  assert.equal(await tab.page.locator("#spelling").isVisible(), true);
});

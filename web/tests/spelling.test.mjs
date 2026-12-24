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

pageTest("Load… puts a list of the user's beside the English one", async (tab) => {
  const message = () => tab.page.locator("#spelling .guesses").textContent();
  const check = async (wanted) => {
    await tab.press("⌘ArrowUp", "⌘ArrowUp");
    await press(tab, "Check");
    await becomes("the first unknown word", async () => (await shown(tab))[0], wanted);
  };
  await tab.type("My fiets and huis wrod");
  await tab.press("⌘e");
  await check("fiets");
  await tab.choose("#words-file", "letter.txt", "Dear Sir,\nHere it is.\n");
  await tab.asked("“letter.txt” is not a list of words, with one word on each line.");
  await tab.answer("OK");
  await tab.choose("#words-file", "nederlands.txt", "Fiets\r\nhuis\r\nre\u00ebel\r\n");
  await becomes("what it says", message, "nederlands.txt: 3 words beside the English ones.");
  await check("wrod");
  // It is there on the next visit too, until it is taken away.
  await tab.reload();
  await tab.type("My fiets and huis wrod");
  await tab.press("⌘e");
  await check("wrod");
  await press(tab, "Remove nederlands.txt");
  await becomes("what it says", message, "nederlands.txt is not used any more.");
  await check("fiets");
  await tab.reload();
  await tab.type("My fiets");
  await tab.press("⌘e");
  await check("fiets");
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

// SP4 (spec/spelling.md): a selected word, right or wrong, is shown with its guesses.
pageTest("⌘E on a selected word, then from word to word; Forget", async (tab) => {
  const dimmed = () => tab.page.locator("#spelling .guesses button:disabled").allTextContents();
  await tab.type("The lazy quikc jmps");
  await tab.press("⌘ArrowUp", "⇧⌥ArrowRight", "⌘e");
  await becomes("a right word", dimmed, ["The"]);
  await tab.press("⌘e"); // Check Next, as the window is the last thing used.
  await becomes("the first wrong word", () => shown(tab), ["quikc", "quick"]);
  await tab.menu("Edit", "Check Next");
  await becomes("the second", async () => (await shown(tab))[0], "jmps");
  assert.deepEqual(await dimmed(), []);

  await tab.press("⌘ArrowUp");
  await press(tab, "Forget");
  await press(tab, "Check");
  await becomes("a word of the list that is forgotten", async () => (await shown(tab))[0], "The");
  await press(tab, "Learn");
  await becomes("and learned again", async () => (await shown(tab))[0], "quikc");
});

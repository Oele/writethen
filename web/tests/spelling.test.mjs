import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { becomes, pageTest } from "./page.mjs";
import { gone, held } from "./site.mjs";

const press = (tab, label) => tab.page.locator("#spelling button").filter({ hasText: new RegExp(`^${label}$`) }).click();
/** The word found, and the guesses or the message. */
const shown = async (tab) => {
  const guesses = tab.page.locator("#spelling .guesses");
  const buttons = await guesses.locator("button").allTextContents();
  return [await tab.selected(), buttons.length ? buttons.join(" ") : await guesses.textContent()];
};

/** The window has its words, and in Modern it shows what it began with. */
const begun = (tab) => becomes("the window has its words", () => tab.page.locator("#spelling").evaluate((panel) =>
  !panel.querySelector(".buttons button").disabled
    && (document.documentElement.dataset.appearance === "classic" || !!panel.querySelector(".guesses").textContent)), true);

/** The browser has the user's own list, which it writes a moment after the page has it. */
const listIsKept = (tab) => becomes("the list is kept", () => tab.page.evaluate(async () => !!(await caches.match("own-words"))), true);

pageTest("Check Spelling… from word to word", async (tab) => {
  await tab.type("The quikc brown fox jmps over the lazzy dog. Teh zork end.");
  await tab.press("⌘Home", "⌘e");
  await tab.page.locator("#spelling form").waitFor();
  await becomes("the first, at once", () => shown(tab), ["quikc", "quick"]);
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
  await becomes("in the next document", async () => (await shown(tab))[0], "jmps");
  // And on the next visit.
  await tab.reload();
  await tab.type("zork wrod");
  await tab.press("⌘e");
  await becomes("after a reload", async () => { const [word, guesses] = await shown(tab); return [word, guesses.split(" ")[0]]; }, ["wrod", "word"]);
});

pageTest("what two tabs learn is all kept", async (tab, open) => {
  const start = async (page, text) => {
    await page.type(text);
    await page.press("⌘Home", "⌘e");
  };
  const learns = async (page, word) => {
    await becomes("the word", async () => (await shown(page))[0], word);
    await press(page, "Learn");
  };
  await start(tab, "zork blarf frobz");
  await learns(tab, "zork");
  const other = await open();
  await start(other, "zork quuxy blarf");
  await learns(other, "quuxy");
  await learns(other, "blarf");
  // Here "blarf" was found before the other tab learned it, and "frobz" is new to both.
  await press(tab, "Check");
  await learns(tab, "frobz");
  assert.deepEqual((await tab.page.evaluate(() => localStorage["writethen.learned"])).trim().split("\n"), ["blarf", "frobz", "quuxy", "zork"]);
});

for (const look of ["Modern", "Classic"]) pageTest(`the panel's buttons keep their place however many guesses there are, in ${look}`, async (tab) => {
  const { page } = tab;
  await tab.look(look);
  await tab.type("The quikc brown fox jmps over the lan dog. Zorkle end.");
  await tab.press("⌘Home", "⌘e");
  await begun(tab);
  if (look === "Classic") await press(tab, "Check");
  // Where they are, how high the window for the text is, and how many lines of guesses there are.
  const place = () => page.locator("#spelling .buttons").evaluate((buttons) => [
    buttons.getBoundingClientRect().y, document.querySelector("#desk canvas").getBoundingClientRect().height,
    new Set([...document.querySelectorAll("#spelling .guesses button")].map((b) => b.getBoundingClientRect().y)).size,
  ]);
  const [y, height, first] = await place();
  assert.equal(first, 1);
  const lines = [];
  for (const word of ["jmps", "lan", "Zorkle", ""]) {
    await press(tab, "Ignore");
    await becomes("the next", async () => (await shown(tab))[0], word || "Zorkle");
    const [now, room, most] = await place();
    assert.deepEqual([now, room], [y, height], `${word}: ${await shown(tab)}`);
    lines.push(most);
  }
  assert.ok(Math.max(...lines) > 1 && lines.includes(0), `the words have none, one line and more: ${lines}`);
  // Of more than two lines the others are a scroll away, and nothing is wider than the panel.
  const cut = await page.locator("#spelling .guesses").evaluate((g) => [g.scrollWidth - g.clientWidth, getComputedStyle(g).overflowY]);
  assert.deepEqual(cut, [0, "auto"]);
}, { width: 700, height: 600 });

pageTest("Load… puts a list of the user's beside WriteThen's own", async (tab) => {
  const message = () => tab.page.locator("#spelling .guesses").textContent();
  const check = async (wanted) => {
    await begun(tab);
    await tab.press("⌘Home", "⌘Home");
    await press(tab, "Check");
    await becomes("the first unknown word", async () => (await shown(tab))[0], wanted);
  };
  await tab.type("My fiets would never stand beside that huis, wrod");
  await tab.press("⌘e");
  await check("fiets");
  await tab.choose("#words-file", "letter.txt", "Dear Sir,\nHere it is.\n");
  await tab.asked("“letter.txt” is not a list of words, with one word on each line.");
  await tab.answer("OK");
  await tab.choose("#words-file", "nederlands.txt", "Fiets\r\nhuis\r\nre\u00ebel\r\n");
  await becomes("what it says", message, "nederlands.txt: 3 words, for every language.");
  await check("wrod");
  // It is there on the next visit too, until it is taken away.
  await listIsKept(tab);
  await tab.reload();
  await tab.type("My fiets would never stand beside that huis, wrod");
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
  await becomes("the word is selected", () => tab.selected(), "wrod");
  await press(tab, "Check");
  await tab.type("word");
  await tab.shows("word");
  assert.equal(await tab.page.locator("#spelling").isVisible(), true);
});

pageTest("Return is Check while nothing was done in the text since", async (tab) => {
  await tab.type("wrod jmps wrod");
  await tab.press("⌘Home", "⌘e");
  const word = async () => (await shown(tab))[0];
  await becomes("the first", word, "wrod");
  await tab.press("Enter");
  await becomes("the second", word, "jmps");
  assert.equal(await tab.text(), "wrod jmps wrod");
  // What is typed in the word's place is text, and the Return after it too.
  await tab.type("jumps");
  await tab.press("Enter");
  assert.equal(await tab.text(), "wrod jumps\n wrod");
  await press(tab, "Check");
  await becomes("the last", () => tab.selected(), "wrod");
  // After an arrow key it is a key of the text again.
  await tab.press("ArrowRight", "Enter");
  assert.equal(await tab.text(), "wrod jumps\n wrod\n");
});

pageTest("a check that was opened by accident stops when somebody types on", async (tab) => {
  await tab.type("wrod and some more text");
  const guesses = () => tab.page.locator("#spelling .guesses button").count();
  const opened = async () => {
    await tab.press("F7");
    await becomes("the first word", async () => [await tab.selected(), await guesses() > 0], ["wrod", true]);
  };
  await opened();
  await tab.type(" and");
  assert.equal(await tab.text(), "wrod and some more text and");
  assert.equal(await guesses(), 0, "nor has the window guesses for a word that is not selected");
  // Backspace only goes back, and Escape shuts the window too.
  await opened();
  await tab.press("Backspace");
  assert.deepEqual([await tab.text(), await tab.selected()], ["wrod and some more text and", ""]);
  await opened();
  await tab.press("Escape");
  assert.equal(await tab.page.locator("#spelling").isVisible(), false);
  await tab.type("!");
  assert.equal(await tab.text(), "wrod and some more text and!");
  // Once Check was asked for, what is typed takes the place of the word, as that of any selected text.
  await opened();
  await press(tab, "Check");
  await tab.type("word");
  assert.equal(await tab.text(), "word and some more text and!");
});

pageTest("with nothing wrong Check Spelling… says so, and the text stays where it is", async (tab) => {
  await tab.fill("Some text\n".repeat(120));
  await tab.press("⌘Home");
  const desk = () => tab.page.evaluate(() => document.getElementById("desk").scrollTop);
  await tab.page.evaluate(() => { document.getElementById("desk").scrollTop = 700; });
  await becomes("scrolled", desk, 700);
  await tab.press("F7");
  await becomes("the message", async () => (await shown(tab))[1], "No more misspelled words were found.");
  assert.deepEqual([await desk(), await tab.selected()], [700, ""]);
  // The words of another language may come later.
  await tab.page.evaluate(() => window.writethen.act((s) => s.call("spelling", 7)));
  assert.deepEqual([await desk(), (await tab.told("spelling_json")).message], [700, "No more misspelled words were found."]);
  await tab.type("A ");
  assert.equal((await tab.text()).startsWith("A Some text"), true);
});

pageTest("in Classic Check Spelling waits for Check, and Return goes into the text", async (tab) => {
  await tab.type("wrod");
  await tab.press("⌘Home", "⌘e");
  await tab.page.locator("#spelling form").waitFor();
  assert.equal(await tab.selected(), "");
  await press(tab, "Check");
  await becomes("the word", () => tab.selected(), "wrod");
  await tab.press("Enter");
  await becomes("in its place", () => tab.text(), "\n");
}, { classic: true });

// SP4 (spec/spelling.md): a selected word, right or wrong, is shown with its guesses.
pageTest("⌘E on a selected word, then from word to word; Forget", async (tab) => {
  const dimmed = () => tab.page.locator("#spelling .guesses button:disabled").allTextContents();
  await tab.type("The lazy quikc jmps");
  await tab.press("⌘Home", "⇧⌥ArrowRight", "⌘e");
  await becomes("a right word", dimmed, ["The"]);
  await tab.press("⌘e"); // Check Next, as the window is the last thing used.
  await becomes("the first wrong word", () => shown(tab), ["quikc", "quick"]);
  await tab.menu("Edit", "Check Next");
  await becomes("the second", async () => (await shown(tab))[0], "jmps");
  assert.deepEqual(await dimmed(), []);

  await tab.press("⌘Home");
  await press(tab, "Forget");
  await press(tab, "Check");
  await becomes("a word of the list that is forgotten", async () => (await shown(tab))[0], "The");
  await press(tab, "Learn");
  await becomes("and learned again", async () => (await shown(tab))[0], "quikc");
});

pageTest("a word learned in one tab is known in another, which forgets none by learning its own", async (tab, open) => {
  const other = await open();
  for (const [one, word] of [[tab, "zork"], [other, "wrod"]]) {
    await one.page.bringToFront();
    await one.type(word);
    await one.press("⌘Home", "⌘e");
    await becomes("the word", async () => (await shown(one))[0], word);
    await press(one, "Learn");
    await becomes("the end", async () => (await shown(one))[1], "No more misspelled words were found.");
  }
  await becomes("both are kept", () => tab.page.evaluate(() => localStorage["writethen.learned"].split(/\s+/).filter(Boolean).sort().join()), "wrod,zork");
});

/** The pop-up with the languages. */
const languages = (tab) => tab.page.locator("#spelling").getByLabel(/^(Language|Taal)/);
/** The first word that Check stops at from the document's start. */
const stopsAt = async (tab, wanted, check = "Check") => {
  await begun(tab);
  await tab.press("⌘a", "ArrowLeft");
  await press(tab, check);
  await becomes("the first unknown word", async () => (await shown(tab))[0], wanted);
};
/** The lists that the page has asked for since. */
const fetched = (tab) => {
  const all = [];
  tab.page.on("request", (request) => /words\/\w+\.txt/.test(request.url()) && all.push(request.url().split("/").at(-1)));
  return all;
};

for (const classic of [false, true]) pageTest(`the language to check in, in ${classic ? "Classic" : "Modern"}`, async (tab) => {
  await tab.type("Those fiets of zork knows a wiell");
  await tab.press("⌘Home", "⌘e");
  assert.deepEqual(await languages(tab).locator("option").allTextContents(), ["Automatic", "English", "Nederlands"]);
  assert.equal(await languages(tab).inputValue(), "");
  await stopsAt(tab, "fiets");
  // What is selected is looked up in the other list: there it is right, and the only one that it shows.
  await languages(tab).selectOption({ label: "Nederlands" });
  await becomes("the word in Dutch", () => tab.page.locator("#spelling .guesses button:disabled").allTextContents(), ["fiets"]);
  // The keyboard is the text's again, and what was learned is so in both.
  await tab.press("ArrowRight");
  await stopsAt(tab, "Those");
  await press(tab, "Ignore");
  await becomes("the next", async () => (await shown(tab))[0], "zork");
  await press(tab, "Learn");
  await becomes("and the next", async () => (await shown(tab))[0], "knows");
  // A list of the user's goes beside this one too.
  await tab.choose("#words-file", "mine.txt", "knows\n");
  await becomes("what it says", () => tab.page.locator("#spelling .guesses").textContent(), "mine.txt: 1 words, for every language.");
  await press(tab, "Check");
  await becomes("the last", async () => { const [word, all] = await shown(tab); return [word, all.split(" ").includes("wiel")]; }, ["wiell", true]);
  // On the next visit it is as it was.
  await listIsKept(tab);
  await tab.reload();
  await tab.type("fiets zork knows wiell");
  await tab.press("⌘e");
  await becomes("the language kept", () => languages(tab).inputValue(), "nl");
  await stopsAt(tab, "wiell");
  await languages(tab).selectOption("en");
  await becomes("the word in English", async () => (await shown(tab))[0], "wiell");
  await stopsAt(tab, "fiets");
  await press(tab, "Ignore");
  await becomes("what was learned, and the user's list, count here too", async () => (await shown(tab))[0], "wiell");
}, { classic });

pageTest("on a Dutch computer the words are Dutch, and come with the first right click", async (tab) => {
  const { page } = tab;
  assert.ok(!JSON.parse(await readFile(new URL("../../target/web/files.json", import.meta.url), "utf8")).includes("words/dutch.txt"));
  const files = fetched(tab);
  await tab.reload();
  await tab.type("Een fietsenmaker verkoopt een fietsemaker");
  // Longer than the page waits to fetch the English ones.
  await page.evaluate(() => new Promise((resolve) => (window.requestIdleCallback ?? setTimeout)(() => setTimeout(resolve, 500))));
  assert.deepEqual(files, []);
  await page.keyboard.press("Shift+F10");
  await page.locator("#context").waitFor();
  assert.equal(await page.locator("#context").getByText("fietsenmaker").count(), 0, "no guesses yet");
  await page.keyboard.press("Escape");
  await becomes("the guesses", async () => (await tab.told("guesses_json"))[0], "fietsenmaker");
  assert.deepEqual(files, ["dutch.txt"]);
  await page.keyboard.press("Shift+F10");
  await page.locator("#context").getByText("fietsenmaker").click();
  await tab.shows("Een fietsenmaker verkoopt een fietsenmaker");
  await tab.press("⌘e");
  await becomes("nothing is chosen", () => languages(tab).inputValue(), "");
  // The English ones are not needed for it.
  assert.deepEqual(files, ["dutch.txt"]);
}, { locale: "nl-NL", worker: "block" });

pageTest("the Dutch words without a network: once they were there they stay", async (tab) => {
  const { page } = tab;
  const LIST = "words/dutch.txt";
  const opened = async (code) => {
    await tab.press("⌘e");
    await page.locator("#spelling form").waitFor();
    await becomes("the language", () => languages(tab).inputValue(), code);
  };
  await tab.kept();
  gone.add(LIST);
  try {
    // The page is in Dutch, but nobody has chosen that for the spelling, and two words may be anything: so English will do.
    await tab.type("het fiets");
    await opened("");
    await stopsAt(tab, "het", "Controleren");
    await languages(tab).selectOption("nl");
    await tab.asked("De woordenlijst kon niet worden geladen.");
    await tab.answer("OK");
    await becomes("what was chosen before", () => languages(tab).inputValue(), "");
    await becomes("the word again", async () => (await shown(tab))[0], "het");
    gone.delete(LIST);
    await languages(tab).selectOption("nl");
    await becomes("the word in Dutch", () => page.locator("#spelling .guesses button:disabled").allTextContents(), ["het"]);
    await becomes("it is kept", () => page.evaluate(async (list) => !!(await caches.match(list)), LIST), true);
    gone.add(LIST);
    await tab.reload();
    await tab.type("een fietz");
    await opened("nl");
    await stopsAt(tab, "fietz", "Controleren");
    // What the browser says itself of a file that did not come.
    tab.faults = tab.faults.filter((fault) => !/dutch\.txt|Failed to load resource|served by service worker is an error/.test(fault));
  } finally {
    gone.delete(LIST);
  }
}, { locale: "nl" });

pageTest("while the words are fetched the panel waits, and can be shut", async (tab) => {
  const { page } = tab;
  let come;
  const later = new Promise((resolve) => (come = resolve));
  held.set("words/dutch.txt", () => later);
  const files = fetched(tab);
  await tab.type("het fietz");
  await tab.press("⌘Home", "⌘e");
  await stopsAt(tab, "het");
  await languages(tab).selectOption("nl");
  await becomes("what it says", () => page.locator("#spelling .guesses").textContent(), "The word list is being fetched…");
  assert.equal(await page.locator("#spelling button").filter({ hasText: /^Check$/ }).isDisabled(), true);
  // The first language again, and then once more the other: it is asked for only once.
  await languages(tab).selectOption("en");
  await becomes("the word", async () => (await shown(tab))[0], "het");
  await languages(tab).selectOption("nl");
  await page.locator("#spelling .close").click();
  await tab.press("⌘e");
  come();
  await becomes("the word in Dutch", () => page.locator("#spelling .guesses button:disabled").allTextContents(), ["het"]);
  await stopsAt(tab, "fietz");
  assert.deepEqual(files.filter((name) => name === "dutch.txt"), ["dutch.txt"]);
}, { worker: "block" });

pageTest("another language can be chosen while the panel waits for the words of the first", async (tab) => {
  const { page } = tab;
  const [english, dutch] = ["english", "dutch"].map((name) => {
    let come;
    const later = new Promise((resolve) => (come = resolve));
    held.set(`words/${name}.txt`, () => later);
    return come;
  });
  await page.evaluate(() => localStorage.setItem("writethen.spelling-language", "en"));
  await tab.reload();
  await tab.type("een fietz");
  await tab.press("⌘e");
  await becomes("what it says", () => page.locator("#spelling .guesses").textContent(), "The word list is being fetched…");
  await languages(tab).selectOption("nl");
  await Promise.all([page.waitForEvent("requestfinished", (request) => request.url().endsWith("/english.txt")), english()]);
  dutch();
  await becomes("the word in Dutch", async () => (await shown(tab))[0], "fietz");
  assert.deepEqual([await page.locator("#spelling").isVisible(), await languages(tab).inputValue()], [true, "nl"]);
  // Nor is anything said of the first, of which it needs no words any more.
  assert.equal(await tab.asks(), null);
}, { worker: "block" });

pageTest("nor does it matter whose words are there first", async (tab) => {
  const { page } = tab;
  const [english, dutch] = ["english", "dutch"].map((name) => {
    let come;
    const later = new Promise((resolve) => (come = resolve));
    held.set(`words/${name}.txt`, () => later);
    return come;
  });
  await page.evaluate(() => localStorage.setItem("writethen.spelling-language", "en"));
  await tab.reload();
  // The browser takes its time to say whether there is a list of the user's: the longer for whom asks after `later`.
  await page.evaluate(() => {
    const { match } = Cache.prototype;
    globalThis.asked = [];
    globalThis.come = [];
    globalThis.later = () => (globalThis.until = new Promise((resolve) => come.push(resolve)));
    later();
    Cache.prototype.match = async function (what) {
      if (what === "own-words") {
        asked.push(come.length);
        await until;
      }
      return match.call(this, what);
    };
  });
  const asked = (when) => becomes("it asks for a list of the user's", () => page.evaluate((n) => globalThis.asked.includes(n), when), true);
  await tab.type("een fietz");
  await tab.press("⌘e");
  await becomes("what it says", () => page.locator("#spelling .guesses").textContent(), "The word list is being fetched…");
  await languages(tab).selectOption("nl");
  english();
  await asked(1);
  await page.evaluate(() => void globalThis.later());
  dutch();
  await asked(2);
  // The panel gets its words now, and whoever chose the other language has to wait.
  await page.evaluate(() => globalThis.come[0]());
  await page.waitForTimeout(500);
  await page.evaluate(() => globalThis.come[1]());
  await becomes("the word in Dutch", async () => (await shown(tab))[0], "fietz");
  assert.equal(await tab.asks(), null);
}, { worker: "block" });

pageTest("until a language to check in is chosen the page's own goes first", async (tab) => {
  const { page } = tab;
  const speak = async (menu, item, field, name) => {
    await tab.menu(menu, item);
    await tab.field(field).selectOption({ label: name });
    await tab.answer("OK");
  };
  const word = () => page.locator("#spelling .guesses button:disabled").allTextContents();
  await tab.type("het fiets");
  await tab.press("⌘e");
  await stopsAt(tab, "het");
  // With the panel open it shows at once. By two words nothing tells what the paragraph is in.
  await speak("File", "WriteThen Preferences…", "Language", "Nederlands");
  await becomes("the word in Dutch", word, ["het"]);
  await becomes("the pop-up", () => languages(tab).locator("option:checked").textContent(), "Automatisch");
  await languages(tab).selectOption("en");
  await becomes("the word in English", async () => (await shown(tab))[0], "het");
  await page.locator("#spelling .close").click();
  await tab.reload();
  await speak("Bestand", "Voorkeuren voor WriteThen…", "Taal", "English");
  await tab.type("een fietz");
  await tab.press("⌘e");
  await becomes("kept", () => languages(tab).inputValue(), "en");
  await languages(tab).selectOption("nl");
  await stopsAt(tab, "fietz");
});

const DUTCH = "De regen kwam gisteren met bakken naar beneden en de wind was kouwd.";
const ENGLISH = "The rain came down yesterday and the wind was colld.";
/** The word that Check stops at next, with a guess that is among those for it. */
const next = async (tab, wrong, guess) => {
  await press(tab, "Check");
  await stands(tab, wrong, guess);
};
const stands = async (tab, wrong, guess) => {
  await becomes(wrong, async () => {
    const [word, all] = await shown(tab);
    return [word, all.split(" ").includes(guess)];
  }, [wrong, true]);
};

pageTest("each paragraph is checked in the language that it is in", async (tab) => {
  const { page } = tab;
  const files = fetched(tab);
  for (const text of [ENGLISH, DUTCH]) {
    await tab.type(text);
    await tab.press("Enter");
  }
  await tab.type("was watter");
  await tab.press("⌘Home", "⌘e");
  await page.locator("#spelling form").waitFor();
  await stands(tab, "colld", "cold");
  await next(tab, "kouwd", "koud");
  await next(tab, "watter", "water");
  assert.equal((await shown(tab))[1].split(" ").includes("hatter"), false, "it goes by the Dutch before it");
  await next(tab, "colld", "cold");
  assert.deepEqual(files.filter((name) => name === "dutch.txt"), ["dutch.txt"]);
  // Chosen, it is one language for all.
  await languages(tab).selectOption("en");
  await tab.press("ArrowRight");
  await press(tab, "Check");
  await becomes("a Dutch word", async () => (await shown(tab))[0], "regen");
  await languages(tab).selectOption({ label: "Automatic" });
  await becomes("it is right again", () => page.locator("#spelling .guesses button:disabled").allTextContents(), ["regen"]);
  await tab.reload();
  await tab.type(DUTCH);
  await tab.press("⌘e");
  await becomes("the choice kept", () => languages(tab).inputValue(), "");
}, { worker: "block" });

pageTest("the other language's words come once a text calls for them", async (tab) => {
  const { page } = tab;
  const files = fetched(tab);
  const dutch = () => files.filter((name) => name === "dutch.txt").length;
  await tab.type(ENGLISH);
  await tab.press("⌘e");
  await next(tab, "colld", "cold");
  assert.equal(dutch(), 0, "not for an English one");
  // Written while the panel is open: Check asks for them at the first word, and goes on to the wrong one.
  await tab.press("⌘End", "Enter");
  await tab.type(DUTCH);
  await tab.press("⌘Home");
  await next(tab, "colld", "cold");
  await next(tab, "kouwd", "koud");
  assert.equal(dutch(), 1);
  // A right click asks for them as well, and has the guesses the next time.
  await tab.reload();
  await tab.type("Een fietsenmaker verkoopt gisteren een fietsemaker");
  await page.keyboard.press("Shift+F10");
  await page.locator("#context").waitFor();
  await page.keyboard.press("Escape");
  await becomes("the guesses", async () => (await tab.told("guesses_json"))[0], "fietsenmaker");
  assert.equal(dutch(), 2);
}, { worker: "block" });

pageTest("without the other language's words it says so once, and checks with what there is", async (tab) => {
  gone.add("words/dutch.txt");
  try {
    // The page looks for the words by itself in a quiet moment, which may come after that.
    await tab.page.addInitScript(() => {
      window.quiet = [];
      window.requestIdleCallback = (then) => window.quiet.push(then);
    });
    await tab.reload();
    await tab.type(DUTCH);
    await tab.press("⌘Home", "⌘e");
    await tab.asked("The word list could not be loaded.");
    await tab.answer("OK");
    await tab.page.evaluate(() => window.quiet.splice(0).forEach((then) => then()));
    await stopsAt(tab, "regen");
    await tab.press("⌘e");
    await becomes("the next", async () => (await shown(tab))[0], "kwam");
    assert.equal(await tab.dialog.isVisible(), false);
    // The panel opened again tries again.
    gone.delete("words/dutch.txt");
    await tab.page.locator("#spelling .close").click();
    await tab.press("⌘e");
    await becomes("the word in Dutch", () => tab.page.locator("#spelling .guesses button:disabled").allTextContents(), ["kwam"]);
    tab.faults = tab.faults.filter((fault) => !/dutch\.txt|Failed to load resource/.test(fault));
  } finally {
    gone.delete("words/dutch.txt");
  }
}, { worker: "block" });

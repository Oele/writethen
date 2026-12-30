// What a screen reader finds, and WriteThen by the keys alone.
import assert from "node:assert/strict";
import { CHROMIUM, becomes, pageTest } from "./page.mjs";

/** The field that a screen reader reads, by the name it has for one. */
const field = (tab) => tab.page.getByRole("textbox", { name: "Document text" });
/** Its text with the selection between bars. */
const read = (tab) => field(tab).evaluate(({ value, selectionStart: from, selectionEnd: to }) =>
  `${value.slice(0, from)}|${from === to ? "" : `${value.slice(from, to)}|`}${value.slice(to)}`);
const said = (tab) => tab.page.getByRole("status").filter({ hasNotText: "Preparing" }).innerText();

pageTest("a screen reader finds the text, line by line, and what is selected", async (tab) => {
  await tab.type(`${"The quick brown fox jumps over the lazy dog. ".repeat(3)}\nTwo`);
  const text = "The quick brown fox jumps over the lazy dog. The quick brown fox jumps \n"
    + "over the lazy dog. The quick brown fox jumps over the lazy dog. \nTwo";
  assert.equal((await read(tab)).replace("|", ""), text);
  assert.equal(await read(tab), `${text}|`);
  await tab.press("⇧ArrowLeft", "⇧ArrowLeft");
  assert.equal(await read(tab), text.replace("Two", "T|wo|"));
  assert.equal(await field(tab).evaluate((f) => f.selectionDirection), "backward");
  await tab.press("ArrowUp", "⌘ArrowLeft");
  assert.equal(await read(tab), text.replace("\nover", "\n|over"));
  // In a dialog and back.
  await tab.menu("Edit", "Count…");
  await tab.answer("OK");
  assert.equal(await read(tab), text.replace("\nover", "\n|over"));
  // It stands where the insertion point is, for a magnifier.
  const line = (await tab.view()).lines[1];
  const [canvas, at] = [await tab.page.locator("#view").boundingBox(), await field(tab).boundingBox()];
  const top = await tab.page.evaluate(() => window.writethen.pages.top);
  assert.ok(Math.abs(at.x - canvas.x - line.pieces[0].x) < 2 && Math.abs(at.y + top - canvas.y - line.top) < 2);
});

pageTest("where the insertion point comes to is said", async (tab) => {
  await tab.type("Alpha");
  assert.equal(await said(tab), "");
  await tab.press("⇧⌘n");
  assert.equal(await said(tab), "Footnote 1");
  await tab.press("⌘d");
  assert.equal(await said(tab), "Page 1");
  assert.equal(await read(tab), "Alpha[footnote 1]|");
  await tab.press("⇧⌘b");
  assert.equal(await said(tab), "Page 2");
  await tab.press("⇧⌘t");
  await tab.answer("OK");
  assert.equal(await said(tab), "Table, row 1, column 1", "where a new one begins");
  await tab.press("Tab", "Tab");
  assert.equal(await said(tab), "Table, row 1, column 3");
});

pageTest("what is done to the field is done to the document", async (tab) => {
  await tab.type("The quikc 🦊 fox");
  const select = (from, to) => field(tab).evaluate((f, [from, to]) => f.setSelectionRange(from, to), [from, to]);
  await select(4, 9);
  await becomes("selected by the reader", () => tab.selected(), "quikc");
  await select(0, 16);
  await becomes("all of it", () => tab.selected(), "The quikc 🦊 fox");
  await select(16, 16);
  await becomes("and nothing", () => tab.selected(), "");
  /** As a keyboard does that corrects words, and a voice. */
  const becomesText = (text, caret) => field(tab).evaluate((f, [text, caret]) => {
    f.value = text;
    f.setSelectionRange(caret, caret);
    f.dispatchEvent(new InputEvent("input", { inputType: "insertReplacementText" }));
  }, [text, caret]);
  await becomesText("The quick 🦊 fox", 9);
  assert.equal(await tab.text(), "The quick 🦊 fox");
  await becomesText("The quick 🦝 fox", 12);
  assert.equal(await tab.text(), "The quick 🦝 fox");
  assert.equal(await read(tab), "The quick 🦝| fox");
  await becomesText("The quick  fox", 10);
  assert.equal(await tab.text(), "The quick  fox");
  await tab.page.keyboard.insertText("brown");
  assert.equal(await read(tab), "The quick brown| fox");
});

// Safari does so as it asks whether the page may download: what was typed after the first Save came at the start.
pageTest("a browser that forgets where the field was as a document is saved moves nothing", async (tab) => {
  await tab.type("Dear Ann");
  await tab.press("ArrowLeft", "Shift+ArrowLeft");
  await tab.saved(async () => {
    await tab.press("⌘s");
    await tab.answer("Save");
  });
  const where = () => field(tab).evaluate((f) => [f.selectionStart, f.selectionEnd, f.selectionDirection]);
  for (const time of ["once", "and again"]) {
    await field(tab).evaluate((f) => new Promise((resolve) => {
      document.addEventListener("selectionchange", () => setTimeout(resolve), { once: true });
      f.setSelectionRange(0, 0);
    }));
    await becomes(time, where, [6, 7, "backward"]);
  }
  await tab.type("m");
  await tab.shows("Dear Amn");
});

pageTest("what an input method makes of some keys comes when it is done", async (tab) => {
  await tab.type("The quick brown fox");
  await tab.press("ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowLeft");
  const cdp = await tab.page.context().newCDPSession(tab.page);
  await cdp.send("Input.imeSetComposition", { text: "に", selectionStart: 1, selectionEnd: 1 });
  await cdp.send("Input.imeSetComposition", { text: "日本", selectionStart: 2, selectionEnd: 2 });
  assert.equal(await tab.text(), "The quick brown fox");
  await cdp.send("Input.insertText", { text: "日本" });
  await becomes("composed", () => tab.text(), "The quick brown日本 fox");
}, { skip: !CHROMIUM });

pageTest("how letters look is said when a command changes it", async (tab) => {
  await tab.type("Alpha ");
  await tab.press("⌘b");
  assert.equal(await said(tab), "Bold on");
  await tab.type("bravo");
  await tab.press("⌘b");
  assert.equal(await said(tab), "Bold off");
  await tab.menu("Size", "14 Point");
  assert.equal(await said(tab), "14 point");
  await tab.menu("Font", "Courier");
  assert.equal(await said(tab), "Courier");
  await tab.press("ArrowLeft", "ArrowLeft");
  assert.equal(await said(tab), "Courier", "going through the text says nothing of it");
});

/** What has the keyboard: its role and its name. */
const focused = (tab) => tab.page.evaluate(() => {
  const { activeElement: e } = document;
  const text = () => e.querySelector("title")?.textContent ?? e.textContent.replace(e.querySelector("kbd")?.textContent, "");
  return `${e.getAttribute("role") ?? e.localName} ${e.getAttribute("aria-label") ?? (e.title || text())}`;
});
const text = "textarea Document text";

pageTest("the menus by the keys", async (tab) => {
  await tab.type("Alpha");
  await tab.press("F10");
  assert.equal(await focused(tab), "menuitem File");
  await tab.press("ArrowLeft", "ArrowLeft");
  assert.equal(await focused(tab), "menuitem Zoom: 100%");
  await tab.press("ArrowLeft", "ArrowLeft", "ArrowLeft");
  assert.equal(await focused(tab), "menuitem Style");
  const style = tab.page.getByRole("menuitem", { name: "Style" });
  assert.equal(await style.getAttribute("aria-expanded"), "false");
  await tab.press("ArrowDown");
  assert.equal(await style.getAttribute("aria-expanded"), "true");
  assert.equal(await focused(tab), "menuitemradio Plain Text");
  await tab.press("ArrowDown", "ArrowDown");
  assert.equal(await focused(tab), "menuitemcheckbox Italic");
  await tab.press("s");
  assert.equal(await focused(tab), "menuitemcheckbox Shadow", "to the next one with that letter");
  await tab.press("End");
  assert.equal(await focused(tab), "menuitemradio Subscript");
  await tab.press("ArrowDown", "b", "Enter");
  assert.equal(await focused(tab), text, "back in the text");
  assert.equal(await said(tab), "Bold on");
  assert.equal(await tab.text(), "Alpha", "nothing was typed");

  await tab.press("F10", "Enter");
  const bold = tab.page.getByRole("menuitemcheckbox", { name: "Bold" });
  assert.deepEqual(await Promise.all(["aria-checked", "aria-keyshortcuts"].map((a) => bold.getAttribute(a))), ["true", "Control+B"]);
  assert.equal(await tab.page.getByRole("group", { name: "Underline" }).getByRole("menuitemradio").count(), 7);
  await tab.press("ArrowRight");
  assert.equal(await focused(tab), "menuitemradio Document View", "the next menu is open too");
  await tab.press("Escape");
  assert.equal(await focused(tab), "menuitem View");
  assert.equal(await tab.page.locator("#menus .open").count(), 0);
  await tab.press("Escape");
  assert.equal(await focused(tab), text);
  // Opened with the mouse it takes the arrows too.
  await tab.page.locator("#menus button", { hasText: "Size" }).first().click();
  assert.equal(await focused(tab), text);
  await tab.press("ArrowDown", "ArrowDown", "Space");
  assert.deepEqual([await said(tab), await focused(tab)], ["10 point", text]);
});

pageTest("the ruler and the other parts of the window by the keys", async (tab) => {
  const ruler = async () => (await tab.told("format_json")).ruler;
  await tab.type("Alpha");
  await tab.press("F6");
  assert.equal(await focused(tab), "button Align left");
  assert.equal(await tab.page.getByRole("button", { name: "Align left" }).getAttribute("aria-pressed"), "true");
  await tab.press("Tab", "Tab", "Space");
  assert.equal((await ruler()).alignment, 2);
  assert.equal(await focused(tab), text);

  // A tab from its well, on the next whole inch; moved by a sixteenth, and thrown away.
  const before = await ruler();
  const well = tab.page.getByRole("button", { name: "Right tab", exact: true });
  await well.focus();
  await tab.press("Enter");
  assert.equal(await focused(tab), "slider Right tab");
  const added = (await ruler()).tabs.find((t) => !before.tabs.some((b) => b.at === t.at));
  assert.deepEqual([added.kind, added.at % 72], [2, 0]);
  const slider = tab.page.getByRole("slider", { name: "Right tab" });
  assert.equal(await slider.getAttribute("aria-valuetext"), String(added.at / 72));
  await tab.press("ArrowLeft", "ArrowLeft");
  assert.ok((await ruler()).tabs.some((t) => t.at === added.at - 9), "two sixteenths of an inch");
  await tab.press("⌥ArrowRight");
  assert.ok((await ruler()).tabs.some((t) => t.at === added.at - 8), "a point");
  await tab.press("Delete");
  assert.deepEqual((await ruler()).tabs, before.tabs);
  assert.match(await focused(tab), /^slider /, "the nearest one has the keyboard");
  await tab.page.getByRole("slider", { name: "Left margin" }).focus();
  await tab.press("ArrowRight", "ArrowRight");
  assert.deepEqual([(await ruler()).left, await focused(tab)], [before.left + 9, "slider Left margin"]);
  await tab.press("Escape");
  assert.equal(await focused(tab), text);

  // It keeps the keyboard when the ruler is drawn anew.
  const margin = tab.page.getByRole("slider", { name: "Left margin" });
  await margin.focus();
  const place = () => margin.evaluate((e) => e.getBoundingClientRect().left);
  const wide = await place();
  await tab.page.setViewportSize({ width: 900, height: 700 });
  await becomes("the ruler in a narrower window", async () => (await place()) < wide, true);
  assert.equal(await focused(tab), "slider Left margin");
  await tab.press("Escape");

  // With a panel open and in a table there is more to go to, and Shift goes back.
  await tab.press("⌘f", "Escape", "⇧⌘t");
  await tab.answer("OK");
  await tab.menu("Edit", "Find/Replace…");
  await tab.page.locator("#keys").focus();
  const ways = [];
  for (let k = 0; k < 5; k++) {
    await tab.press("F6");
    ways.push(await focused(tab));
  }
  assert.deepEqual(ways, ["button Align left", "button Add Columns", "input Find text:", "menuitem Zoom: 100%", text]);
  await tab.press("⇧F6", "⇧F6", "⇧F6");
  assert.equal(await focused(tab), "button Add Columns");
});

pageTest("the dialogs have names, and pictures to choose from go by the arrows", async (tab) => {
  const name = (role = "dialog") => tab.page.getByRole(role).getAttribute("aria-label");
  await tab.press("⇧⌘t");
  assert.equal(await name(), "Insert Table");
  // From the field that has the keyboard first.
  await tab.press("⇧Tab", "ArrowRight", "ArrowDown", "Space");
  assert.equal(await tab.dialog.locator(".formats [aria-pressed=true]").getAttribute("aria-label"), "Format 6");
  await tab.press("Tab");
  assert.equal(await tab.dialog.getByLabel("Columns").evaluate((e) => e === document.activeElement), true);
  await tab.press("Escape");
  await tab.menu("Format", "Insert Date/Time…");
  assert.equal(await name(), "Insert Date/Time");
  assert.equal(await tab.page.getByRole("radiogroup", { name: "As a marker, which" }).getByRole("radio").count(), 2);
  await tab.press("Escape");
  await tab.choose("#file", "nothing.bin", [0, 1, 2, 255]);
  const alert = tab.page.getByRole("alertdialog");
  await alert.waitFor();
  const message = await alert.locator("p").first().innerText();
  assert.equal(await tab.page.getByRole("alertdialog", { name: message }).count(), 1, "a message is read out");
});

pageTest("Return in Insert Table takes the format that has the keyboard", async (tab) => {
  await tab.press("⇧⌘t", "⇧Tab", "ArrowRight", "Enter");
  assert.equal(await tab.page.getByRole("dialog").count(), 0);
  assert.equal(await focused(tab), text);
  assert.equal((await tab.told("reading_json")).place, "Table, row 1, column 1");
});

pageTest("the preview and the clipboard have names", async (tab) => {
  await tab.type("Alpha bravo");
  await tab.press("⌘a", "⌘c");
  await tab.menu("Edit", "Show Clipboard");
  await tab.page.locator("#clipboard").getByRole("img", { name: "Alpha bravo" }).waitFor();
  await tab.menu("File", "Print Preview");
  assert.equal(await tab.page.getByRole("group", { name: "Pages" }).evaluate((e) => e === document.activeElement), true);
  await tab.page.locator("#preview").getByRole("img", { name: "Page 1" }).waitFor();
  assert.equal(await tab.page.getByRole("button", { name: "One Page" }).getAttribute("aria-pressed"), "true");
  await tab.press("Escape");
  assert.equal(await focused(tab), text);
});

pageTest("the clipboard's panel is said while the browser still asks whether the page may see what is copied", async (tab) => {
  await tab.page.evaluate(() => (navigator.clipboard.read = () => new Promise(() => {})));
  await tab.menu("Edit", "Show Clipboard");
  await becomes("what is said", () => said(tab), "Clipboard");
});

pageTest("a panel that opens is said, as the text keeps the keyboard", async (tab) => {
  assert.equal(await field(tab).getAttribute("aria-describedby"), "ways", "how to go somewhere else");
  await tab.type("Alpha");
  await tab.page.evaluate(() => {
    const place = document.getElementById("said");
    window.heard = [];
    new MutationObserver(() => window.heard.push(place.textContent)).observe(place, { childList: true, characterData: true, subtree: true });
  });
  await tab.press("⌘e");
  await becomes("what opens, and what is in it", () => tab.page.evaluate(() => window.heard), ["Check Spelling", "No more misspelled words were found."]);
  assert.equal(await focused(tab), text);
  await tab.menu("Edit", "Show Clipboard");
  await becomes("the next", () => said(tab), "Clipboard");
  await tab.press("⌘b");
  await becomes("a command", () => said(tab), "Bold on");
  await tab.menu("Edit", "Hide Clipboard");
  assert.equal(await said(tab), "Bold on", "one that closes is not");
});

pageTest("how to go somewhere else is said once, and not lost while the window opens", async (tab) => {
  for (const [since, left] of [[1000, "ways"], [6000, null]]) {
    await tab.page.evaluate((now) => (performance.now = () => now), since);
    await tab.press("F10", "Escape");
    assert.equal(await field(tab).getAttribute("aria-describedby"), left, `after ${since} ms`);
  }
});

pageTest("in a program whose view tells a screen reader too little the page does it", async (tab) => {
  const { page } = tab;
  const told = [];
  await page.addInitScript(() => (window.writethenHost = { region: "US", kept: {}, mute: true }));
  await page.route("**/host/**", async (route) => {
    const { ask } = JSON.parse(decodeURIComponent(route.request().url().split("/host/")[1]));
    if (ask === "say") told.push(route.request().postData());
    await route.fulfill(ask === "fonts" ? { json: [] } : { status: 204 });
  });
  await page.reload();
  await tab.ready();
  const last = () => told.at(-1);
  // How the field changes, and whether anybody hears that it was without the keyboard for a moment.
  const heard = await page.evaluateHandle(() => {
    const heard = [];
    const keys = document.getElementById("keys");
    keys.addEventListener("input", (e) => heard.push(`${e.inputType} ${e.data}`));
    for (const kind of ["blur", "focus"]) keys.addEventListener(kind, () => heard.push(kind));
    return heard;
  });
  const lately = () => heard.evaluate((heard) => heard.splice(0));

  await tab.type("One");
  await lately();
  await tab.press("Enter", "Tab");
  assert.equal(await read(tab), "One\n\t|");
  const [line, sign] = await lately();
  assert.ok(/^insert(Text|LineBreak|Paragraph) /.test(line) && sign === "insertText \t", `typed in the field too: ${line}, ${sign}`);
  assert.equal(await tab.text(), "One\n\t", "and not once more in the document");
  await tab.press("⌘z", "⌘z", "⌘z");
  assert.deepEqual([await read(tab), await tab.text()], ["|", ""]);
  await tab.press("⌘b");
  await becomes("how letters look", last, "Bold on");

  await tab.type("One");
  await tab.press("⇧⌘b");
  await tab.type("Two");
  await becomes("the page", last, "Page 2");
  assert.equal(await read(tab), "Two|");
  await lately();
  await tab.press("ArrowUp");
  await becomes("and the one before", last, "Page 1");
  assert.match(await read(tab), /One/);
  assert.deepEqual(await lately(), [], "another page comes in silence");
  assert.equal(await focused(tab), text);
  await tab.type("x");
  assert.match(await tab.text(), /x/, "the field has the keyboard still");

  // WebKitGTK's name for ⇧Tab.
  await tab.press("⇧⌘t");
  await tab.answer("OK");
  await tab.press("Tab", "Tab", "Tab");
  const place = async () => (await tab.told("reading_json")).place;
  const before = await place();
  await tab.press("Tab");
  assert.notEqual(await place(), before);
  await page.evaluate(() => document.activeElement.dispatchEvent(
    new KeyboardEvent("keydown", { key: "Unidentified", code: "Tab", shiftKey: true, bubbles: true, cancelable: true })));
  assert.equal(await place(), before);
}, { worker: "block" });

pageTest("the guesses for the first wrong word are said, though their panel has just come", async (tab) => {
  await tab.type("A wrod");
  await tab.press("⌘e");
  await becomes("with commas between them", async () => /^word, /i.test(await said(tab)), true);
});

/** The page as the program on Windows has it. */
const inProgram = async (tab, answers = {}) => {
  await tab.page.addInitScript(() => (window.writethenHost = { region: "US", kept: {} }));
  await tab.page.route("**/host/**", async (route) => {
    const { ask } = JSON.parse(decodeURIComponent(route.request().url().split("/host/")[1]));
    const json = ask === "fonts" ? [] : answers[ask];
    await route.fulfill(json === undefined ? { status: 204 } : { json });
  });
  await tab.page.reload();
  await tab.ready();
};

pageTest("on Windows the page is an application, whose menus Alt goes to", async (tab) => {
  const role = () => tab.page.evaluate(() => document.body.getAttribute("role"));
  assert.equal(await role(), null, "not in a browser");
  await inProgram(tab);
  assert.equal(await role(), "application");
  await tab.type("One");
  const at = () => tab.page.evaluate(() => document.activeElement.textContent);
  await tab.page.keyboard.press("Alt");
  assert.ok(await tab.page.evaluate(() => document.querySelector("#menus").contains(document.activeElement)));
  await tab.page.keyboard.press("Alt");
  assert.equal(await focused(tab), text, "and back");
  await tab.page.keyboard.press("Alt+e");
  assert.match(await at(), /Undo/, "the first of Edit");
  await tab.press("Escape", "Escape");
  await tab.page.keyboard.press("Alt+ArrowLeft");
  assert.equal(await focused(tab), text, "Alt held for something else");
  assert.equal(await tab.text(), "One");
}, { worker: "block" });

pageTest("where something reads the screen aloud the field goes on after the page", async (tab) => {
  const answers = { "is-read": false };
  await inProgram(tab, answers);
  const lines = () => field(tab).inputValue().then((text) => text.trimEnd().split("\n").length);
  await tab.page.evaluate(() => {
    window.writethen.act((s) => s.say("type", Array.from({ length: 100 }, (_, n) => `Line ${n + 1}`).join("\r")));
  });
  await tab.press("⌘Home");
  const page = await lines();
  assert.ok(page > 30 && page < 50, `a page: ${page}`);
  // It has been started since.
  answers["is-read"] = true;
  await tab.page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await becomes("all", lines, 100);
  await field(tab).evaluate((f, n) => {
    const at = f.value.split("\n").slice(0, n).join("\n").length + 1;
    f.setSelectionRange(at, at);
  }, page);
  await becomes("the place is said as before", () => said(tab), "Page 2");
  await tab.type("x");
  assert.ok((await tab.text()).includes(`\nxLine ${page + 1}\n`));
  assert.equal(await field(tab).inputValue(), await tab.page.evaluate(() => window.writethen.session.json("reading_json").text));
}, { worker: "block" });

pageTest("a long text in the field changes as typing changes it", async (tab) => {
  await inProgram(tab, { "is-read": true });
  await tab.page.evaluate(() => {
    window.dispatchEvent(new Event("focus"));
    window.writethen.act((s) => s.say("type", "It goes on until the line is full. ".repeat(600)));
  });
  await tab.press("⌘ArrowUp");
  await becomes("much text", async () => (await field(tab).inputValue()).length > 15000, true);
  const same = () => tab.page.evaluate(() => {
    const { text, start, end } = window.writethen.session.json("reading_json");
    const f = document.getElementById("keys");
    return [f.value === text, f.selectionStart === start, f.selectionEnd === end];
  });
  await tab.type("Some more words, so that the lines break elsewhere");
  assert.deepEqual(await same(), [true, true, true]);
  await tab.press("Enter", "⌘b");
  await tab.type("Bold");
  await tab.press("Backspace", "ArrowDown", "Shift+ArrowDown", "Delete", "⌘z");
  assert.deepEqual(await same(), [true, true, true]);
}, { worker: "block" });

pageTest("the definition of a style is told when the keyboard comes to it", async (tab) => {
  await tab.press("⇧⌘y");
  assert.match(await tab.page.getByRole("group", { name: "Definition" }).getAttribute("aria-description"), /^Font = \w+, Size = 12 pt\., /);
});

pageTest("what Count counts is told with its dialog", async (tab) => {
  await tab.type("One two");
  await tab.menu("Edit", "Count…");
  const told = await tab.page.evaluate(() => document.getElementById("dialog").getAttribute("aria-describedby").split(" ")
    .map((id) => document.getElementById(id).textContent).join(" "));
  assert.match(told, /^In the entire document Words:2/);
  await tab.answer("OK");
});

pageTest("the text has the keyboard after the system's dialog for a file", async (tab) => {
  await inProgram(tab);
  await tab.type("One");
  // By the keys: a click in the menus leaves the keyboard in the text.
  for (const [letter, name] of [["i", /^Insert Document/], ["o", /^Open/]]) {
    await tab.press("F10", "Home", "ArrowDown", letter);
    assert.match(await tab.page.evaluate(() => document.activeElement.textContent), name);
    await tab.press("Enter");
    await becomes(`when none was chosen: ${name}`, () => focused(tab), text);
  }
}, { worker: "block" });

pageTest("what Find has found is said, as the keyboard stays in the panel", async (tab) => {
  await tab.type("One fish\nTwo fish here");
  await tab.press("⌘ArrowUp", "⌘f");
  await tab.type("two");
  await tab.press("Enter");
  await becomes("with the rest of its line", () => said(tab), "Two fish here");
});

pageTest("the field looks as the letters at the insertion point do", async (tab) => {
  const looks = () => field(tab).evaluate((f) => {
    const { fontWeight, fontStyle, textAlign, textDecorationLine } = getComputedStyle(f);
    return [fontWeight, fontStyle, textAlign, textDecorationLine];
  });
  await tab.type("One");
  assert.deepEqual(await looks(), ["400", "normal", "left", "none"]);
  await tab.press("⌘b", "⌘i", "⌘u");
  assert.deepEqual(await looks(), ["700", "italic", "left", "underline"]);
});

/** The texts in the window that stand out too little from what is behind them: less than 4.5 to 1 (WCAG 2, 1.4.3).
    What is dimmed because it cannot be used does not count. */
const faint = (tab) => tab.page.evaluate(() => {
  const rgba = (colour) => {
    const [r, g, b, a = 1] = colour.match(/[\d.]+/g).map(Number);
    return [r, g, b, a];
  };
  const over = ([r, g, b, a], under) => [r, g, b].map((n, k) => n * a + under[k] * (1 - a));
  const light = (colour) => {
    const [r, g, b] = colour.map((n) => n / 255).map((n) => (n <= 0.04045 ? n / 12.92 : ((n + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const behind = (e) => {
    if (!e) return [255, 255, 255];
    const colour = rgba(getComputedStyle(e).backgroundColor);
    return colour[3] === 1 ? colour.slice(0, 3) : over(colour, behind(e.parentElement));
  };
  const found = [];
  const texts = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (texts.nextNode()) {
    const e = texts.currentNode.parentElement;
    if (!texts.currentNode.data.trim() || !e.checkVisibility({ visibilityProperty: true })) continue;
    if (e.closest("option, textarea, #said, :disabled, .items .outline, .items .shadow") || e.querySelector(":disabled")) continue;
    let opacity = 1;
    for (let up = e; up; up = up.parentElement) opacity *= getComputedStyle(up).opacity;
    const style = getComputedStyle(e);
    const [r, g, b, a] = rgba(e instanceof SVGElement ? style.fill : style.color);
    const ground = behind(e);
    const [x, y] = [light(over([r, g, b, a * opacity], ground)), light(ground)];
    const ratio = (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
    if (ratio < 4.5) found.push(`${texts.currentNode.data.trim()}: ${ratio.toFixed(2)}`);
  }
  return found;
});

for (const look of ["Modern", "Classic"]) {
  pageTest(`every text can be read, ${look}`, async (tab) => {
    if (look === "Classic") {
      await tab.menu("File", "WriteThen Preferences…");
      await tab.field("Look & Feel").selectOption({ label: look });
      await tab.answer("OK");
    }
    await tab.type("Alpha");
    for (const [title, item] of [["Edit", "Find/Replace…"], ["Edit", "Show Clipboard"], ["Edit", "Check Spelling…"], ["Custom", "New…"]]) {
      await tab.menu(title, item);
      assert.deepEqual(await faint(tab), [], item);
    }
    await tab.page.locator("#styles").getByRole("button", { name: "Cancel" }).click();
    for (const title of ["File", "Edit", "Format", "Custom", "Size", "Style", "View", "100%", look]) {
      await tab.page.locator("#menus .menu > button", { hasText: title }).click();
      // With the first command under the pointer.
      await tab.page.locator("#menus .open .items button:enabled").first().hover();
      assert.deepEqual(await faint(tab), [], title);
      await tab.press("Escape");
    }
    for (const [title, item] of [["File", "Page Setup…"], ["File", "About WriteThen…"], ["Edit", "Count…"], ["Style", "Color…"]]) {
      await tab.menu(title, item);
      assert.deepEqual(await faint(tab), [], item);
      await tab.press("Escape");
    }
  });
}

pageTest("the window in which one chooses a look can be read", async (tab) => {
  await becomes("the window", () => tab.dialog.isVisible(), true);
  assert.deepEqual(await faint(tab), []);
}, { chosen: false });

pageTest("the insertion point stands still for whoever asks for less motion", async (tab) => {
  await tab.type("Alpha");
  const picture = () => tab.page.evaluate(() => document.getElementById("view").toDataURL());
  // It shows after whatever is done, for half a second.
  const first = await tab.page.evaluate(() => {
    window.writethen.act(() => {});
    return document.getElementById("view").toDataURL();
  });
  await becomes("blinking", async () => (await picture()) !== first, true);
  await tab.page.emulateMedia({ reducedMotion: "reduce" });
  // It shows from then on, without a key.
  await becomes("the insertion point", async () => (await picture()) === first, true);
  for (let k = 0; k < 13; k++) {
    await tab.page.waitForTimeout(100);
    assert.equal((await picture()) === first, true, "it stands still");
  }
});

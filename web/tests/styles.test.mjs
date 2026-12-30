import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

/** The definition in the style dialog, line by line; "—" for a dotted line. */
const definition = (tab) => tab.page.locator("#styles .definition > *").evaluateAll((lines) =>
  lines.map((line) => (line.tagName === "HR" ? "—" : line.textContent.trim())));
const affects = (tab, label) => tab.page.locator("#styles fieldset label").filter({ hasText: label }).locator("input");
const names = async (tab, kind) => (await tab.told("styles_json"))[kind].map((style) => style.name);
const ok = (tab) => tab.page.locator("#styles button[type=submit]").click();
const PARAGRAPH = ["Body Style", "Footer Style", "Footnote Style", "Header Style", "Table Style"];

pageTest("a paragraph style, defined with the menus, the keys and the ruler", async (tab) => {
  await tab.type("A heading");
  await tab.press("Enter");
  await tab.type("Some text with a word in it.");
  await tab.press("⌘Home");
  await tab.menu("Custom", "New…");
  const panel = tab.page.locator("#styles");
  await panel.waitFor();
  assert.equal(await panel.locator("input").first().inputValue(), "Paragraph Style-1");
  assert.deepEqual(await names(tab, "paragraph"), PARAGRAPH);
  await tab.type("Heading"); // The name is selected.
  await tab.menu("Size", "24 Point");
  await tab.press("⌘b");
  await tab.page.getByTitle("Centre", { exact: true }).click();
  await tab.menu("Style", "Condense");
  await becomes("the definition", () => definition(tab), [
    "Font = Geneva", "Size = 24 pt.", "Style = Bold", "Condense", "Color = Black", "Super/Subscript = None", "—",
    "Left margin = 1 in.", "First line indent = 1 in.", "Right margin = 1 in.", "Alignment = Center",
    "Line spacing = 16 pt. Flexible", "Tabs = 1.5 in. Left", "2 in. Left", "6 in. Left",
  ]);
  await panel.locator("label", { hasText: "Base this style on:" }).locator("select").selectOption({ label: "Body Style" });
  const based = ["Based on: Body Style", "with the following changes:", "—", "Size = 24 pt.", "Style = Bold", "Condense"];
  await becomes("based on another", () => definition(tab), [...based, "—", "Alignment = Center"]);
  await affects(tab, "Alignment").click();
  await becomes("without the alignment", () => definition(tab), based);
  // What is set while the panel is open is the style's own, whatever its box said.
  await affects(tab, "Size").click();
  await becomes("without the size", () => definition(tab), based.filter((line) => !line.startsWith("Size")));
  await tab.menu("Size", "24 Point");
  await becomes("with it again", () => definition(tab), based);
  assert.equal(await affects(tab, "Size").isChecked(), true);
  await affects(tab, "Alignment").click();
  await tab.page.getByTitle("Centre", { exact: true }).click();
  await ok(tab);
  await panel.waitFor({ state: "hidden" });
  assert.deepEqual(await names(tab, "paragraph"), [...PARAGRAPH.slice(0, 4), "Heading", "Table Style"]);
  assert.equal(await tab.undoes(), "Undo New Style");
  const look = (p) => [p.text, p.size, p.style];
  assert.deepEqual(await tab.pieces(look), [["A heading", 24, 33], ["Some text with a word in it.", 12, 0]]);
  assert.equal((await tab.ruler()).alignment, 2);
  // The keyboard is the text's again.
  await tab.type("!");
  await becomes("typing goes on", async () => (await tab.text()).includes("!"), true);
});

pageTest("a style gets another base, but not one that is based on it", async (tab) => {
  await tab.type("Alpha");
  const panel = tab.page.locator("#styles");
  const popup = (label) => panel.locator("label", { hasText: label }).locator("select");
  const options = (label, which = "option") => popup(label).locator(which).evaluateAll((all) => all.map((o) => o.textContent.trim()));
  // The names are set in by how deep they are.
  const choose = async (label, name) => popup(label).selectOption(await popup(label).locator("option", { hasText: new RegExp(`^\\s*${name}$`) }).getAttribute("value"));
  const base = "Base this style on:", next = "Next paragraph use:";
  for (const [name, on] of [["One", "Body Style"], ["Two", "One"]]) {
    await tab.menu("Custom", "New…");
    await panel.waitFor();
    await tab.type(name);
    await choose(base, on);
    await ok(tab);
    await panel.waitFor({ state: "hidden" });
  }
  await tab.press("⇧⌘e");
  await panel.locator(".list button", { hasText: "One" }).dblclick();
  await panel.locator("h2", { hasText: "Paragraph Style" }).waitFor();
  assert.deepEqual(await options(base), ["None", ...PARAGRAPH]);
  assert.deepEqual(await options(next), ["This Style", ...PARAGRAPH.slice(0, 4), "One", "Two", "Table Style"]);
  assert.deepEqual(await options(next, "option:disabled"), ["One"]);
  await choose(base, "Header Style");
  await becomes("what differs", () => definition(tab), ["Based on: Header Style", "with the following changes:", "—", "Alignment = Left"]);
  await ok(tab);
  await panel.waitFor({ state: "hidden" });
  const depths = async () => (await tab.told("styles_json")).paragraph.map((s) => [s.name, s.depth]);
  await becomes("below it", depths,
    [["Body Style", 0], ["Footer Style", 1], ["Footnote Style", 1], ["Header Style", 1], ["One", 2], ["Two", 3], ["Table Style", 1]]);
  await tab.press("⌘z");
  await becomes("Undo", async () => (await depths())[4], ["One", 1]);
});

pageTest("two clicks on a style edit it where no double click follows, as in Firefox", async (tab) => {
  await tab.press("⇧⌘e");
  const panel = tab.page.locator("#styles");
  const row = panel.locator(".list button", { hasText: "Header Style" });
  for (const detail of [1, 2]) await row.dispatchEvent("click", { detail });
  await panel.locator("h2", { hasText: "Paragraph Style" }).waitFor();
  assert.equal(await panel.getByLabel("Name:").inputValue(), "Header Style");
});

pageTest("a style is renamed, with a name that no other has", async (tab) => {
  await tab.type("Alpha");
  const panel = tab.page.locator("#styles");
  for (const name of ["One", "Two"]) {
    await tab.menu("Custom", "New…");
    await panel.waitFor();
    await tab.type(name);
    await ok(tab);
    await panel.waitFor({ state: "hidden" });
  }
  await tab.press("⇧⌘e");
  await panel.locator(".list button", { hasText: "One" }).dblclick();
  const name = panel.getByLabel("Name:");
  await name.waitFor();
  assert.equal(await name.inputValue(), "One");
  await name.fill("");
  assert.equal(await panel.locator("button[type=submit]").isDisabled(), true);
  await name.fill("Two");
  await ok(tab);
  await tab.dialog.getByText("another style with this name").waitFor();
  await tab.answer("OK");
  assert.equal(await panel.isVisible(), true);
  await name.fill("Uno");
  await ok(tab);
  await panel.waitFor({ state: "hidden" });
  assert.deepEqual(await names(tab, "paragraph"), [...PARAGRAPH, "Two", "Uno"]);
  // Body Style keeps its name, and is based on none.
  await tab.press("⇧⌘e");
  await panel.locator(".list button", { hasText: "Body Style" }).dblclick();
  await panel.locator("h2", { hasText: "Paragraph Style" }).waitFor();
  assert.equal(await name.isDisabled(), true);
  assert.equal(await panel.locator("label", { hasText: "Base this style on:" }).locator("select").isDisabled(), true);
});

pageTest("the size and raise keys work while a style is defined", async (tab) => {
  await tab.type("Alpha");
  const defined = async () => (await definition(tab)).filter((l) => /^(Size|Super)/.test(l));
  for (const [look, height] of [["Modern", "-4 pt."], ["Classic", "1 pt."]]) {
    await tab.look(look);
    await tab.menu("Custom", "New…");
    await tab.page.locator("#styles").waitFor();
    await tab.press("⌘k", "⌘k", "⌘j", "⌘h", "⌘h", "⌘l");
    await becomes(`the definition in ${look}`, defined, ["Size = 13 pt.", `Super/Subscript = ${height}`]);
    await tab.press("Escape");
    await tab.page.locator("#styles").waitFor({ state: "hidden" });
  }
});

pageTest("the list of styles, and a transparent character style", async (tab) => {
  await tab.type("A heading");
  await tab.press("Enter");
  await tab.type("Some text");
  await tab.press("⇧⌘e");
  const panel = tab.page.locator("#styles");
  await panel.locator(".list button", { hasText: "Footnote Number" }).click();
  await becomes("its definition", () => definition(tab), ["Size = 9 pt.", "Super/Subscript = 4 pt."]);
  await tab.press("Escape");
  await panel.waitFor({ state: "hidden" });

  await tab.press("⌘a");
  await tab.menu("Custom", "New…", 1);
  await panel.waitFor();
  assert.equal(await panel.locator("h2").textContent(), "Character Style");
  await tab.menu("Style", "Transparent");
  await tab.press("⌘i");
  await becomes("the definition", () => definition(tab),
    ["Font = Geneva", "Size = 12 pt.", "Style = Italic", "(other styles transparent)", "Color = Black", "Super/Subscript = None"]);
  await affects(tab, "Size").click();
  await becomes("without the size", async () => (await definition(tab)).some((l) => l.startsWith("Size")), false);
  await tab.press("Enter");
  await panel.waitFor({ state: "hidden" });
  assert.deepEqual(await names(tab, "character"), ["No Character Style", "Character Style-1"]);
  assert.deepEqual(await tab.pieces((p) => [p.text, p.size, p.style]), [["A heading", 12, 2], ["Some text", 12, 2]]);
  await tab.press("⌘z");
  await becomes("undone", () => names(tab, "character"), ["No Character Style"]);
  assert.deepEqual(await tab.pieces((p) => p.style), [0, 0]);
});

pageTest("an edited style leaves or takes back what was changed by hand, as the preferences say", async (tab) => {
  const styles = () => tab.pieces((p) => [p.text, p.size, p.style]);
  const edit = async (size) => {
    await tab.press("⇧⌘e");
    await tab.page.locator("#styles .list button", { hasText: "Body Style" }).dblclick();
    await tab.page.locator("#styles h2", { hasText: "Paragraph Style" }).waitFor();
    await tab.menu("Size", size);
    await ok(tab);
    await tab.page.locator("#styles").waitFor({ state: "hidden" });
  };
  await tab.type("Alpha ");
  await tab.press("⌘b");
  await tab.type("bravo");
  await edit("18 Point");
  await becomes("the bold word stays bold", styles, [["Alpha ", 18, 0], ["bravo", 18, 1]]);
  await tab.menu("File", "WriteThen Preferences…");
  assert.equal(await tab.field("Keep changes by hand").isChecked(), true);
  await tab.field("Keep changes by hand").uncheck();
  await tab.answer("OK");
  await edit("24 Point");
  await becomes("it becomes as the style is", styles, [["Alpha bravo", 24, 0]]);
  await tab.press("⌘z");
  await becomes("Undo", styles, [["Alpha ", 18, 0], ["bravo", 18, 1]]);
});

pageTest("the styles at the bottom of the window", async (tab) => {
  const bar = tab.page.locator("#style-bar");
  const shown = () => tab.page.locator("#style-bar select").evaluateAll((all) => all.map((s) => s.selectedOptions[0]?.textContent.trim() ?? ""));
  const room = () => tab.page.locator("#desk").evaluate((desk) => desk.clientHeight);
  await tab.type("Alpha bravo.");
  await tab.press("Enter");
  await tab.type("Charlie.");
  assert.equal(await bar.isVisible(), false, "a new document has none");
  const before = await room();
  await tab.menu("Custom", "New…");
  await tab.press("⌘b");
  await ok(tab);
  await bar.waitFor();
  assert.deepEqual(await shown(), ["Paragraph Style-1", "No Character Style"]);
  assert.ok((await room()) < before, "it takes some of the window");
  await bar.locator("select").nth(0).selectOption({ label: "Body Style" });
  await becomes("another style", shown, ["Body Style", "No Character Style"]);
  await tab.press("⌘z");
  await becomes("Undo", shown, ["Paragraph Style-1", "No Character Style"]);
  await bar.locator("select").nth(1).selectOption({ label: "New Character Style…" });
  await tab.page.locator("#styles h2", { hasText: "Character Style" }).waitFor();
  assert.equal(await bar.locator("select:disabled").count(), 2);
  await ok(tab);
  await becomes("the new style", shown, ["Paragraph Style-1", "Character Style-1"]);
  // The name of each stands above it.
  const names = bar.locator("label > span");
  assert.deepEqual(await names.allInnerTexts(), ["Paragraph Style", "Character Style"]);
  await tab.look("Classic");
  assert.equal(await names.first().isVisible(), false);
  await tab.press("⌘a");
  await tab.menu("Custom", "Body Style");
  await becomes("empty in Classic", shown, ["Body Style", ""]);
});

pageTest("a function key applies the style that has it, and with Option opens it", async (tab) => {
  const panel = tab.page.locator("#styles");
  const key = panel.locator("label", { hasText: "Key:" }).locator("select");
  const sizes = () => tab.pieces((p) => p.size);
  await tab.type("Alpha");
  await tab.press("Enter");
  await tab.type("Bravo");
  await tab.press("⇧⌘y");
  await tab.menu("Size", "18 Point");
  assert.deepEqual((await key.locator("option").allTextContents()).filter((text) => text.includes("instead")),
    ["Ctrl+0 (instead of Zoom to 100%)", "Ctrl+Shift+S (instead of Save As)", "F7 (instead of Check Spelling)"]);
  await key.selectOption({ label: "F7 (instead of Check Spelling)" });
  await ok(tab);
  await tab.press("ArrowUp", "ArrowUp");
  await becomes("the first paragraph as it was", sizes, [12, 18]);
  await tab.press("F7");
  await becomes("in the style", sizes, [18, 18]);

  // Another style cannot have the same key, and one it does not have stays as it is.
  await tab.press("⇧⌘y");
  await panel.waitFor();
  assert.deepEqual(await key.locator("option:disabled").allTextContents(), ["F7 (instead of Check Spelling)"]);
  await tab.press("Escape");
  await panel.waitFor({ state: "hidden" });

  await tab.press("⌥F7");
  await panel.waitFor();
  await becomes("the style with the key", () => key.inputValue(), String(0xe7));
  await tab.press("Escape");
  await panel.waitFor({ state: "hidden" });
  await tab.page.locator("#menus .menu > button", { hasText: "Custom" }).click();
  await tab.page.locator("#menus .open .items button", { hasText: "Header Style" }).click({ modifiers: ["Alt"] });
  await becomes("a style chosen with Option", () => panel.locator("input").first().inputValue(), "Header Style");
});

pageTest("a style's margins and tabs are in the ruler's unit, also with a reduced ruler", async (tab) => {
  const lengths = async () => (await definition(tab)).filter((line) => /marge|regel =|Tabs/.test(line));
  const panel = tab.page.locator("#styles");
  const shows = async (what, wanted) => {
    await tab.menu("Stijlen", "Nieuw…");
    await panel.waitFor();
    await becomes(what, lengths, wanted);
    await tab.press("Escape");
    await panel.waitFor({ state: "hidden" });
  };
  // The margins of a new document are at 70 and 71 points, the first tab at 113.
  await shows("centimetres", ["Linkermarge = 2,47 cm", "Eerste regel = 2,47 cm", "Rechtermarge = 2,5 cm", "Tabs = 3,99 cm Links"]);
  // 88, 89 and 141 points, with 90 for an inch.
  await tab.menu("Bestand", "Pagina-instelling…");
  await tab.field("Liniaal verkleinen").fill("80");
  await tab.answer("OK");
  await shows("the ruler's centimetres", ["Linkermarge = 2,48 cm", "Eerste regel = 2,48 cm", "Rechtermarge = 2,51 cm", "Tabs = 3,98 cm Links"]);
  await tab.menu("Bestand", "Voorkeuren voor WriteThen…");
  await tab.field("Liniaal in").selectOption({ label: "Inches" });
  await tab.answer("OK");
  await shows("its inches", ["Linkermarge = 0,98 inch", "Eerste regel = 0,98 inch", "Rechtermarge = 0,99 inch", "Tabs = 1,57 inch Links"]);
}, { locale: "nl-NL" });

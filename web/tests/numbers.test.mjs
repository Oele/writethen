// The fields for a number (page/numbers.js): what is typed in them means the same in every browser and language.

import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

const setup = (tab) => tab.page.evaluate(() => window.writethen.session.pageSetup());
/** Types in a field as a user does, over what is there. */
async function typeIn(field, text) {
  await field.click();
  await field.press("ControlOrMeta+a");
  await field.pressSequentially(text);
}
/** What the browser says of a field, "" when it is right. */
const refusal = (field) => field.evaluate((input) => input.validationMessage);

for (const [browser, speaks, locale, texts] of [
  ["an English browser", "en", "en-US", ["File", "Page Setup…", "Binding margin left", "Right, in.", "OK", "."]],
  ["a Dutch browser", "nl", "nl-NL", ["Bestand", "Pagina-instelling…", "Inbindmarge links", "Rechts, cm", "OK", ","]],
  ["a Dutch browser with WriteThen in English", "nl", "en-US", ["File", "Page Setup…", "Binding margin left", "Right, in.", "OK", "."]],
  ["an English browser with WriteThen in Dutch", "en", "nl-NL", ["Bestand", "Pagina-instelling…", "Inbindmarge links", "Rechts, cm", "OK", ","]],
]) {
  pageTest(`2,5 and 2.5 are two and a half in ${browser}`, async (tab) => {
    const [file, command, left, right, ok, sign] = texts;
    const unit = locale === "en-US" ? 72 : 72 / 2.54;
    await tab.menu(file, command);
    await typeIn(tab.field(left), "2,5");
    await typeIn(tab.field(right), "0.75");
    await tab.answer(ok);
    await becomes("the margins", async () => { const s = await setup(tab); return [s.bindingLeft, s.bindingRight]; },
      [Math.round(2.5 * unit), Math.round(0.75 * unit)]);
    // Shown as the page's language writes them, whatever the browser's is.
    await tab.menu(file, command);
    assert.deepEqual(await Promise.all([left, right].map((name) => tab.field(name).inputValue())), [`2${sign}5`, `0${sign}7${unit === 72 ? 5 : 4}`]);
  }, { speaks, locale });
}

pageTest("what is no number is refused, and stays as it was typed", async (tab) => {
  const before = await setup(tab);
  await tab.menu("File", "Page Setup…");
  const [left, columns] = [tab.field("Binding margin left"), tab.field("Number of columns")];
  for (const [field, text, says] of [
    [left, "1.234,5", "Type a number from 0 to 50."], [left, "two", "Type a number from 0 to 50."], [left, "", "Type a number from 0 to 50."],
    [left, "50,5", "Type a number from 0 to 50."], [columns, "2,5", "Type a whole number from 1 to 10."], [columns, "11", "Type a whole number from 1 to 10."],
  ]) {
    await typeIn(field, text);
    if (text === "") await field.press("Delete");
    await tab.answer("OK");
    assert.equal(await refusal(field), says, text);
    assert.equal(await field.inputValue(), text);
    assert.equal(await field.evaluate((input) => input === document.activeElement), true, `${text}: the field has the keyboard`);
    assert.equal(await tab.dialog.isVisible(), true, text);
    await field.fill("1");
    assert.equal(await refusal(field), "");
  }
  // Cancel leaves it whatever is in the fields.
  await columns.fill("many");
  await tab.answer("Cancel");
  assert.deepEqual(await setup(tab), before);
});

pageTest("a field that may be empty, and one that is refused in Dutch", async (tab) => {
  await tab.fill("Een\nTwee");
  await tab.menu("Opmaak", "Ruimte tussen alinea’s…");
  const [above, below] = await tab.dialog.getByRole("spinbutton").all();
  await above.fill("");
  await below.fill("veel");
  await tab.answer("OK");
  assert.equal(await refusal(above), "");
  assert.equal(await refusal(below), "Vul een getal in, van 0 tot en met 1584.");
  await typeIn(below, "6,5");
  await tab.answer("OK");
  await tab.menu("Opmaak", "Ruimte tussen alinea’s…");
  assert.deepEqual([await above.inputValue(), await below.inputValue()], ["0", "6,5"]);
}, { locale: "nl-NL" });

pageTest("the line spacing on the ruler", async (tab) => {
  await tab.type("Alpha");
  const field = tab.page.getByLabel("Line spacing in points");
  const spacing = async () => (await tab.ruler()).spacing;
  await typeIn(field, "20,5");
  await field.press("Enter");
  await becomes("with a comma", spacing, 20.5);
  // Return says what is wrong, and who goes elsewhere finds what holds.
  await typeIn(field, "2,0,5");
  await field.press("Enter");
  assert.equal(await refusal(field), "Type a number from 1 to 127.");
  assert.equal(await field.inputValue(), "2,0,5");
  const desk = await tab.page.locator("#desk").boundingBox();
  await tab.page.mouse.click(desk.x + 3, desk.y + 100);
  await becomes("as it was", () => field.inputValue(), "20.5");
  assert.equal(await spacing(), 20.5);
  await typeIn(field, "");
  await field.press("Delete");
  await tab.page.mouse.click(desk.x + 3, desk.y + 100);
  await becomes("nothing typed", () => field.inputValue(), "20.5");
  assert.equal(await tab.undoes(), "Undo Ruler Change");
  await tab.press("⌘z");
  await becomes("one step for Undo", spacing, 16);
});

pageTest("the arrow keys make a number one more or less", async (tab) => {
  await tab.menu("File", "Page Setup…");
  const [left, columns] = [tab.field("Binding margin left"), tab.field("Number of columns")];
  await typeIn(left, "0,25");
  await left.press("ArrowUp");
  assert.equal(await left.inputValue(), "1.25");
  await left.press("ArrowDown");
  await left.press("ArrowDown");
  assert.equal(await left.inputValue(), "0", "and not below the least");
  await columns.fill("9");
  for (let k = 0; k < 3; k++) await columns.press("ArrowUp");
  assert.equal(await columns.inputValue(), "10", "nor over the most");
  assert.deepEqual(await columns.evaluate((e) => [e.role, e.ariaValueNow, e.ariaValueMin, e.ariaValueMax]), ["spinbutton", "10", "1", "10"]);
  await columns.fill("many");
  await columns.press("ArrowUp");
  assert.equal(await columns.inputValue(), "many");
  await tab.answer("Cancel");
  // On the ruler at once.
  const field = tab.page.getByLabel("Line spacing in points");
  await field.focus();
  await field.press("ArrowUp");
  await becomes("a point more", async () => (await tab.ruler()).spacing, 17);
});

pageTest("the small arrows in a field, which Classic has not", async (tab) => {
  const at = async (field, up) => {
    const { x, y, width, height } = await field.boundingBox();
    return [x + width - 8, y + height * (up ? 0.3 : 0.7)];
  };
  const press = async (field, up) => tab.page.mouse.click(...await at(field, up));
  await tab.menu("File", "Page Setup…");
  const columns = tab.field("Number of columns");
  await press(columns, true);
  await press(columns, true);
  assert.equal(await columns.inputValue(), "3");
  await press(columns, false);
  assert.equal(await columns.inputValue(), "2");
  assert.equal(await columns.evaluate((input) => input === document.activeElement), true);
  // Held down they go on.
  await tab.page.mouse.move(...await at(columns, true));
  await tab.page.mouse.down();
  await becomes("held down", () => columns.inputValue(), "10");
  await tab.page.mouse.up();
  await tab.answer("Cancel");
  await tab.look("Classic");
  await tab.menu("File", "Page Setup…");
  await press(columns, true);
  assert.equal(await columns.inputValue(), "1");
});

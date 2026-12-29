import assert from "node:assert/strict";
import { SAVE, becomes, pageTest } from "./page.mjs";

const PEOPLE = "Name\tCity\tAge\nAnn\tParis\t30\nBob\tRome\t41\nCarla\tOslo\t52";
const error = (message) => `Merge error:  ${message}`;
const NO_DOCUMENT = "Document can’t be found, is the wrong type or is already being used in the merge.";
const NO_FIELD = "Unrecognized field name.  It may be misspelled.";

/** The dialog that asks for a document, answered with a text file. */
async function give(tab, name, content = PEOPLE) {
  await tab.choose("#dialog input[type=file]", name, content);
  await tab.answer("Open");
}
async function merge(tab, to) {
  await tab.menu("File", "Merge…");
  await tab.answer(to);
}
/** The letters take the letter's place, which is not saved. */
async function take(tab) {
  await tab.asked(SAVE("Untitled"));
  await tab.answer("Don’t Save");
}

pageTest("Merge Helper puts in the data document, fields and commands", async (tab) => {
  await tab.type("Dear ");
  await tab.press("⌘m");
  await tab.asked("Select the Data Document:");
  await give(tab, "people.txt");
  await tab.shows("«DATA people.txt»Dear ");
  const helper = tab.page.locator("#merge");
  const popUp = (label) => helper.getByLabel(label, { exact: true });
  await helper.waitFor();
  await becomes("the field names", () => popUp("Insert Fieldname").locator("option").allTextContents(), ["Insert Fieldname", "name", "city", "age"]);
  await tab.press("⌘ArrowRight");
  await popUp("Insert Fieldname").selectOption("name");
  await tab.type(", ");
  await popUp("Insert Command").selectOption("IF ELSE");
  await tab.shows("«DATA people.txt»Dear «name», «IF fieldname > value»text1«ELSE»text2«ENDIF»");
  await helper.locator(".close").click();
  assert.equal(await helper.isVisible(), false);
  // The letter names a document that is known now: it opens without a question.
  await tab.press("⌘m");
  await helper.waitFor();
  await helper.locator(".close").click();
  // WriteNow asks of the text file each time.
  await tab.look("Classic");
  await tab.press("⌘m");
  await tab.asked("Does the text file “people.txt” have line breaks inserted?");
  await tab.answer("No");
  await helper.waitFor();
});

pageTest("Merge… makes a letter for each record of the range", async (tab) => {
  await tab.fill("«DATA people.txt»Dear «Name» of «city»");
  await tab.menu("File", "Merge…");
  await tab.asked("Range of records to merge:");
  const [from] = await tab.dialog.getByRole("spinbutton").all();
  await from.fill("2");
  assert.equal(await tab.dialog.locator("input[type=radio]").nth(1).isChecked(), true, "typing chooses the range");
  await tab.answer("New Document");
  await tab.asked("Select the Data Document:");
  await give(tab, "people.txt");
  await take(tab);
  await tab.shows("Dear Bob of Rome\nDear Carla of Oslo");
  const { pages } = await tab.view();
  assert.equal(pages.length, 2);
  assert.equal(await tab.title(), "• Untitled – WriteThen");
  // Nobody has saved the letters.
  await tab.menu("File", "New");
  await tab.asked(SAVE("Untitled"));
  await tab.answer("Cancel");
});

pageTest("a question, an error, and Stop Merge", async (tab) => {
  await tab.fill("«DATA others»«ASK Word =?Which word»«Word» «Name» «Street»");
  await merge(tab, "New Document");
  await give(tab, "others");
  await tab.asked("Which word");
  const answer = tab.dialog.locator("input[type=text]");
  await answer.fill("Hi");
  await tab.answer("Continue");
  await tab.asked(error(NO_FIELD));
  await tab.answer("Continue");
  await tab.asked("Which word");
  assert.equal(await answer.inputValue(), "Hi", "the answer before");
  await tab.answer("Stop Merge");
  await take(tab);
  // Stopped at a question, it leaves an empty page instead of the letter (askstop).
  await tab.shows(`Hi Ann «Street *** ${error(NO_FIELD)} *** »\n`);
  assert.equal((await tab.view()).pages.length, 2);
});

pageTest("merging to the printer, and Cancel", async (tab) => {
  const letter = "«DATA people.txt»Hello «Name»";
  await tab.fill(letter);
  await tab.page.evaluate(() => (window.print = () => (window.printed = [...document.querySelectorAll("#print > svg")].map((page) => page.textContent))));
  await merge(tab, "Printer");
  await give(tab, "people.txt");
  await tab.page.waitForFunction(() => window.printed);
  assert.deepEqual(await tab.page.evaluate(() => window.printed), ["Hello Ann", "Hello Bob", "Hello Carla"]);
  await tab.shows(letter);
  await merge(tab, "Cancel");
  await tab.asked(null);
  await tab.shows(letter);
});

// As Excel saves a CSV file where numbers have a comma.
pageTest("a list with semicolons", async (tab) => {
  await tab.type("«DATA people.csv»Dear «Name» of «City», € «Amount»");
  await merge(tab, "New Document");
  await give(tab, "people.csv", "\ufeffName;City;Amount\r\nAnn;\"Rome; Italy\";12,50\r\nBob;Oslo;1.250,00\r\n");
  await take(tab);
  await tab.shows("Dear Ann of Rome; Italy, € 12,50\nDear Bob of Oslo, € 1.250,00");
});

for (const classic of [false, true]) {
  pageTest(`a header on the second page of each letter, in ${classic ? "Classic" : "Modern"}`, async (tab) => {
    await tab.type("«DATA people.txt»Dear «Name»");
    await tab.menu("Format", "Page Break");
    await tab.menu("Format", "Insert New Header");
    await tab.type("To «Name»");
    await tab.press("⌘d");
    await merge(tab, "New Document");
    await give(tab, "people.txt", "Name\nAnn\nBob");
    if (classic) {
      await tab.asked("Does the text file “people.txt” have line breaks inserted?");
      await tab.answer("No");
      await tab.asked("Save changes to the WriteNow document “Untitled” before closing?");
      await tab.answer("Don’t Save");
    } else await take(tab);
    await tab.shows("Dear Ann\n\nDear Bob\n");
    const pages = (await tab.told("print_json")).pages.map((page) => page.lines.flatMap((line) => line.pieces.map((piece) => piece.text)).join(""));
    // WriteNow's header goes on up to the next one.
    assert.deepEqual(pages, ["Dear Ann", "To Ann", classic ? "To AnnDear Bob" : "Dear Bob", "To Bob"]);
  }, { classic });
}

pageTest("no data document chosen", async (tab) => {
  await tab.fill("«DATA nothing»Hello");
  await merge(tab, "New Document");
  await tab.asked("Select the Data Document:");
  await tab.answer("Cancel");
  await tab.asked(error(NO_DOCUMENT));
  await tab.answer("Continue");
  await take(tab);
  await tab.shows(`«DATA nothing *** ${error(NO_DOCUMENT)} *** »Hello`);
});

import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

const setup = (tab) => tab.page.evaluate(() => window.writethen.session.pageSetup());
const page = (tab) => tab.menu("File", "Page Setup…");
const NARROWER = "The column width is narrower than it used to be.  You may want to reduce your left and right ruler margins.";

pageTest("Page Setup: paper, binding margins and heights", async (tab) => {
  await tab.type("Alpha");
  const before = await setup(tab);
  assert.deepEqual([before.paperWidth, before.paperHeight, before.wrap, before.alternate, before.fixedBands], [612, 792, 24, 0, 0]);
  await tab.press("⇧⌘u");
  assert.equal(await tab.field("Header, in.").isDisabled(), true, "the heights are off");
  await tab.field("Paper").selectOption({ label: "A4" });
  await tab.field("Binding margin left").fill("0.5");
  await tab.field("Alternate").check();
  await tab.field("Set Header/Footer Height").check();
  await tab.field("Header, in.").fill("1.5");
  await tab.field("Page wrap factor").fill("30");
  await tab.answer("OK");
  await tab.asked("Are you sure you want to change the page wrap factor?");
  await tab.answer("OK");
  await tab.asked(NARROWER);
  await tab.answer("OK");
  await becomes("the settings", () => setup(tab), {
    ...before, paperWidth: 595, paperHeight: 842, bindingLeft: 36, alternate: 1, fixedBands: 1, header: 108, wrap: 30,
  });
  // On the screen the page is narrower by the binding margins (spec/printing.md).
  await becomes("the page in the window", async () => (await tab.view()).pages[0].width, 595 - 36);
});

pageTest("Page Setup: Cancel, and a page wrap factor taken back", async (tab) => {
  const before = await setup(tab);
  await page(tab);
  await tab.field("Landscape").check();
  await tab.answer("Cancel");
  await tab.asked(null);
  await page(tab);
  await tab.field("Page wrap factor").fill("12");
  await tab.answer("OK");
  await tab.asked("Are you sure you want to change the page wrap factor?");
  await tab.answer("Cancel");
  await tab.asked(null);
  assert.deepEqual(await setup(tab), before);
});

pageTest("Preferences: straight quotation marks, and centimetres", async (tab) => {
  const straight = () => tab.page.locator("#dialog select").nth(0);
  const unit = () => tab.page.locator("#dialog select").nth(1);
  await tab.type('"a" ');
  await tab.menu("File", "WriteThen Preferences…");
  await straight().selectOption({ label: 'Straight: " "' });
  await unit().selectOption({ label: "Centimeters" });
  await tab.answer("OK");
  await becomes("ticks to a centimetre", async () => (await tab.ruler()).ticks, 5);
  await tab.type('"b"');
  await tab.shows('“a” "b"');
  // WriteNow's centimetre is a hair too long (D3).
  assert.equal((await tab.ruler()).number.toFixed(3), "28.367");
  await page(tab);
  assert.equal(await tab.field("Header, cm").inputValue(), "2.29");
  await tab.answer("Cancel");

  // The browser keeps them, for every document.
  await tab.reload();
  assert.equal((await tab.ruler()).ticks, 5);
  await tab.type('"c"');
  await tab.shows('"c"');
  await tab.menu("File", "WriteThen Preferences…");
  await straight().selectOption({ label: "Curly: “ ”" });
  await unit().selectOption({ label: "Inches" });
  await tab.answer("OK");
  await becomes("ticks to an inch", async () => (await tab.ruler()).ticks, 8);
});

pageTest("Ruler Reduction takes the rulers along", async (tab) => {
  const reduce = async (percent) => {
    await page(tab);
    await tab.field("Ruler reduction").fill(String(percent));
    await tab.answer("OK");
  };
  const margins = async () => {
    const { left, right } = await tab.ruler();
    return [left, right];
  };
  await tab.type("Alpha");
  await reduce(80);
  await becomes("at 80 %", margins, [90, 522]);
  await page(tab);
  assert.equal(await tab.field("Header, in.").inputValue(), "0.72", "lengths are in the longer inch");
  // WriteNow takes 25 to 400.
  await tab.field("Ruler reduction").fill("24");
  await tab.answer("OK");
  assert.equal(await tab.dialog.evaluate((box) => box.open), true, "24 is refused");
  await tab.press("Escape");
  await tab.asked(null);
  await reduce(70);
  await becomes("at 70 %", margins, [102, 510]);

  // A tab let go at 279 points lands at 276, the 43rd sixteenth of the longer inch (D3 ruler70).
  const well = await tab.page.locator("#ruler .well").first().boundingBox();
  const scale = await tab.page.locator("#ruler .scale").boundingBox();
  const zero = await tab.page.evaluate(() =>
    document.getElementById("space").getBoundingClientRect().left + window.writethen.session.json("format_json").ruler.origin);
  await tab.drag([well.x + 10, well.y + 10], [zero + 279, scale.y + 20]);
  await becomes("the tabs", async () => (await tab.ruler()).tabs.map((t) => t.at), [153, 204, 276, 612]);
});

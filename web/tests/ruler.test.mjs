import assert from "node:assert/strict";
import { becomes, pageTest } from "./page.mjs";

/** The middle of something on the ruler. */
async function middle(tab, what) {
  const box = await what.boundingBox();
  return [box.x + box.width / 2, box.y + box.height / 2];
}
const handle = (tab, title) => middle(tab, tab.page.locator("#ruler .handle").filter({ hasText: title }).first());
const by = ([x, y], across) => [x + across, y];

pageTest("the margins, a tab and the alignment", async (tab) => {
  await tab.type("Alpha");
  const start = await tab.ruler();
  assert.deepEqual([start.left, start.first, start.right, start.alignment], [72, 72, 540, 0]);
  assert.deepEqual(start.tabs, [{ at: 108, kind: 0 }, { at: 144, kind: 0 }, { at: 432, kind: 0 }]);

  const left = await handle(tab, "Left margin");
  await tab.drag(left, by(left, 36));
  // The first line goes along with the left margin (spec/ruler.md).
  await becomes("the left margin", async () => { const r = await tab.ruler(); return [r.left, r.first]; }, [108, 108]);
  const right = await handle(tab, "Right margin");
  await tab.drag(right, by(right, -72));
  await becomes("the right margin", async () => (await tab.ruler()).right, 468);
  await tab.page.getByTitle("Justify").click();
  await becomes("the alignment", async () => (await tab.ruler()).alignment, 1);
  // Let go at 340 points it lands on the nearest sixteenth of an inch.
  await tab.drag(await middle(tab, tab.page.locator("#ruler .well").nth(3)), by(right, -200));
  await becomes("the decimal tab", async () => (await tab.ruler()).tabs.find((t) => t.kind === 3), { at: 342, kind: 3 });

  const tabMarker = await handle(tab, "Decimal tab");
  await tab.drag(tabMarker, [tabMarker[0], tabMarker[1] + 200]);
  await becomes("a tab dragged off is gone", async () => (await tab.ruler()).tabs, start.tabs);
  await tab.press("⌘z");
  await becomes("Undo", async () => (await tab.ruler()).tabs.length, 4);
});

pageTest("the buttons for the line spacing", async (tab) => {
  const spacing = async () => (await tab.ruler()).spacing;
  const [less, more] = ["Less line spacing", "More line spacing"].map((title) => tab.page.getByTitle(title));
  await tab.type("first");
  await tab.press("Enter");
  await tab.type("second");
  assert.equal(await spacing(), 16);
  await more.click();
  await becomes("a point more", spacing, 17);
  // With Command every paragraph gets a point more than it has (spec/ruler.md, R3).
  await tab.press("⌘a");
  await more.click({ modifiers: ["ControlOrMeta"] });
  await becomes("the first one", spacing, 17);
  await tab.press("ArrowRight");
  await becomes("the second one", spacing, 18);
  // Held down it goes on, until it is let go; all of it is one step for Undo (R4).
  await less.hover();
  await tab.page.mouse.down();
  await becomes("held down", async () => (await spacing()) <= 14, true);
  await tab.page.mouse.up();
  const stopped = await spacing();
  await new Promise((resolve) => setTimeout(resolve, 600));
  assert.equal(await spacing(), stopped, "let go");
  await tab.press("⌘z");
  await becomes("Undo", spacing, 18);
});

pageTest("the field and the switch for the line spacing", async (tab) => {
  await tab.type("Alpha");
  const field = tab.page.getByTitle("Line spacing in points");
  await field.fill("30");
  await field.press("Enter");
  await tab.page.locator("#ruler select").selectOption({ label: "Fixed" });
  await becomes("fixed at 30", async () => { const r = await tab.ruler(); return [r.spacing, r.fixed]; }, [30, true]);
  // 127 points are the most (R4).
  await field.fill("500");
  await field.press("Enter");
  await becomes("the most", async () => (await tab.ruler()).spacing, 127);
});

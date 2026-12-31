// Count the sheets in Safari's system print preview against the pages of a synthetic document.
import assert from "node:assert/strict";
import { begin } from "./phone-hands.mjs";

const device = process.argv[2] ?? "iPad (A16)";
const { open, agree, fill, hide, there, menu, hands, touch, picture, pause, becomes, end, site } = await begin(device);
const visible = (label) => hands("find", { label }).then((items) => items.some(({ at }) => at[2] > 0 && at[3] > 0));

async function sheetCount() {
  const elements = await hands("find", { label: "Page 1 of", like: true });
  for (const { label } of elements) {
    const match = /\bPage 1 of (\d+)\b/i.exec(label);
    if (match) return Number(match[1]);
  }
  // Some layouts announce the complete range instead of labelling its first thumbnail.
  for (const { label } of await hands("find", { label: "Pages 1", like: true })) {
    const match = /^Pages 1\s*(?:[-–—]|to|through)\s*(\d+)$/i.exec(label.trim());
    if (match) return Number(match[1]);
  }
  return null;
}

async function choosePaper(name) {
  assert.ok(await touch("Paper Size"), "Print Options has a Paper Size control");
  await pause(900);
  assert.ok(await touch(name, { wait: 8 }), `the print panel offers ${name}`);
  await pause(1200);
  if (!(await visible("Orientation"))) {
    for (const label of ["Back", "Print Options", "Options", "Done"]) {
      if (await touch(label, { kind: "button", wait: 0 })) {
        await pause(800);
        if (await visible("Orientation")) break;
      }
    }
  }
  assert.ok(await visible("Orientation"), "back at print settings after choosing the paper");
}

async function compare(paper, width, height, orientation) {
  const size = orientation === "Landscape" ? [height, width] : [width, height];
  const layout = await there(([paperWidth, paperHeight]) => {
    const app = window.writethen;
    app.act((s) => s.setPageSetup({ ...s.pageSetup(), paperWidth, paperHeight }));
    const printed = app.session.json("print_json");
    return { size: printed.paper, pages: printed.pages.length };
  }, size);
  assert.deepEqual(layout.size, size, "the document's paper and orientation");
  assert.ok(layout.pages >= 2, "the document spans multiple pages");

  await menu("File", "Print…");
  await becomes("native print preview", async () => {
    if (await sheetCount()) return true;
    await touch("Allow", { kind: "button", wait: 0 });
    await pause(800);
    return false;
  }, true, 210_000);

  await choosePaper(paper);
  assert.ok(await touch(orientation, { kind: "button" }), `print panel offers ${orientation}`);
  await pause(4500);
  await becomes(`sheet count for ${paper} ${orientation}`, sheetCount, layout.pages, 30_000);
  await pause(1500);
  const observed = await sheetCount();
  picture(`${paper} ${orientation} ${observed} sheets`);
  assert.equal(observed, layout.pages, "sheet count after the print preview settled");
  console.log(`${paper} ${orientation}: ${layout.pages} document pages, ${observed} native sheets`);
}

async function nextDocument() {
  // A popover and a full-screen sheet can have different dismissal controls on an iPad.
  for (const label of ["Cancel", "Close", "Done"]) {
    if (await touch(label, { kind: "button", wait: 0 })) {
      await pause(900);
      if (!(await sheetCount()) && !(await visible("Paper Size"))) return;
    }
  }
  // Start a new Safari presentation if its popover provides no accessible dismissal button.
  await hands("end app");
  await open();
  await agree();
  await fill(100);
  await hide();
}

try {
  await open();
  await agree();
  await fill(100);
  await hide();
  const cases = [["US Letter", 612, 792], ["A4", 595, 842]];
  let first = true;
  for (const [name, width, height] of cases) {
    for (const orientation of ["Portrait", "Landscape"]) {
      if (!first) await nextDocument();
      first = false;
      await compare(name, width, height, orientation);
    }
  }
} catch (error) {
  picture("print verification failed");
  console.error((await hands("tree").catch(() => "")).split("\n").filter((line) =>
    /Print|Paper|Pages? [0-9]|Orientation|Close|Cancel|Portrait|Landscape|Letter|A4/.test(line)).slice(-90).join("\n"));
  throw error;
} finally {
  await end();
  await site.close();
}

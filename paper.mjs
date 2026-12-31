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

// Keep each tree with its screenshot: Safari can expose controls behind the popover.
async function record(name) {
  picture(name);
  const tree = await hands("tree");
  console.log(name, tree.split("\n").filter((line) =>
    /NavigationBar|Popover|Print|Paper|Pages? [0-9]|Orientation|Close|Cancel|Portrait|Landscape|Letter|A4/.test(line)
    && !/TabDocument|SearchFieldItemView/.test(line)).slice(-90).join("\n"));
  return tree;
}

async function choosePaper(name, tree, orientation) {
  // On the main print sheet Paper Size has a single current value. The paper list itself shows both names.
  const current = ["US Letter", "A4"].filter((p) => tree.split("\n").some((line) =>
    line.includes(`label: '${p}'`) || line.includes(`value: ${p}`) || line.includes(`Paper Size, ${p}`)));
  if (current.length === 1 && current[0] === name) return;
  assert.ok(await touch("Paper Size"), "Print Options has a Paper Size control");
  await pause(900);
  assert.ok(await touch(name, { wait: 8 }), `the print panel offers ${name}`);
  await pause(1500);
  tree = await record(`selected ${name} for ${orientation}`);
  if (await visible(orientation)) return;

  // If the size list is a separate navigation screen, only press its own back button.
  const lines = tree.split("\n");
  const bar = lines.findIndex((line) => /NavigationBar,.*(?:identifier|label): 'Paper Size'/.test(line));
  assert.ok(bar >= 0, "could not identify the paper list's own navigation bar");
  const indent = (line) => line.length - line.trimStart().length;
  const children = [];
  for (let i = bar + 1; i < lines.length && indent(lines[i]) > indent(lines[bar]); i++) children.push(lines[i]);
  const back = children.find((line) => /Button,/.test(line) && /back|print options|options/i.test(line));
  const rect = back?.match(/\{\{([\d.\-]+), ([\d.\-]+)\}, \{([\d.]+), ([\d.]+)\}\}/);
  assert.ok(rect, "could not identify a back button within Paper Size");
  const [x, y, w, h] = rect.slice(1).map(Number);
  await hands("tap", { x: x + w / 2, y: y + h / 2 });
  await pause(900);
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

  const initial = await sheetCount();
  const tree = await record(`initial ${paper} ${orientation} ${initial} sheets`);
  console.log(`Before changing native settings: ${layout.pages} document pages, ${initial} native sheets`);
  await choosePaper(paper, tree, orientation);
  assert.ok(await touch(orientation, { kind: "button" }), `print panel offers ${orientation}`);
  await pause(4500);
  await becomes(`sheet count for ${paper} ${orientation}`, sheetCount, layout.pages, 30_000);
  await pause(1500);
  const observed = await sheetCount();
  picture(`${paper} ${orientation} ${observed} sheets`);
  assert.equal(observed, layout.pages, "sheet count after the print preview settled");
  console.log(`${paper} ${orientation}: ${layout.pages} document pages, ${observed} native sheets`);
}

const failures = [];
try {
  const cases = [["US Letter", 612, 792], ["A4", 595, 842]];
  let first = true;
  for (const [name, width, height] of cases) {
    for (const orientation of ["Portrait", "Landscape"]) {
      try {
        // Fresh Safari presentation for every case, even after an inaccessible print control.
        if (!first) await hands("end app");
        first = false;
        await open();
        await agree();
        await fill(100);
        await hide();
        await compare(name, width, height, orientation);
      } catch (error) {
        failures.push(`${name} ${orientation}: ${error.message}`);
        console.error(failures.at(-1));
        await record(`failed ${name} ${orientation}`).catch(() => {});
      }
    }
  }
  assert.equal(failures.length, 0, failures.join("\n"));
} finally {
  await end();
  await site.close();
}

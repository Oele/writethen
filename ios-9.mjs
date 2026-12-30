// Paper on iOS: which part of a sheet a page may print on, and how wide one of WriteThen's pages can be there without an empty
// sheet after it. `count` only counts, for a page of before; `mended` takes the page as it is, on each paper. Look at the pictures too: a page that is cut has the right count.
import { begin } from "./phone-hands.mjs";

const [device = "iPhone 17", what = "all"] = process.argv.slice(2);
const { there, hands, picture, step, menu, fill, open, finish, pause, agree, touch, hide } = await begin(device, {});
const sheets = async () => (await hands("find", { label: "Pages 1", like: true })).concat(await hands("find", { label: "Page 1 of", like: true })).map((e) => e.label);
const style = (text) => there((text) => { document.getElementById("way")?.remove(); document.head.append(Object.assign(document.createElement("style"), { id: "way", textContent: text })); }, text);
const turn = async (way) => { await touch(way, { kind: "button" }); await pause(4500); };
const again = async () => { await turn("Landscape"); await turn("Portrait"); return sheets(); };
const back = async () => { await hands("tap", { x: 38, y: 100 }); await pause(2500); };
const paper = async (name) => { const at = await touch("Paper Size"); await pause(1500); const said = await touch(name); await pause(1500); if (!(await hands("find", { label: "Orientation" })).length) await back(); await pause(2500); return [!!at, !!said]; };
/** Page Setup without fingers. */
const setUp = async (name, across) => {
  await there(() => [...document.querySelectorAll("#menus .items button")].find((b) => b.textContent.startsWith("Page Setup")).click());
  await pause(900);
  const said = await there((name, across) => {
    const [select, box] = [document.querySelector("#dialog select"), document.querySelector("#dialog input[type=checkbox]")];
    select.selectedIndex = [...select.options].findIndex((o) => o.textContent === name);
    select.dispatchEvent(new Event("change", { bubbles: true }));
    if (box.checked !== across) box.click();
    document.querySelector("#dialog .buttons .default").click();
    return [select.options[select.selectedIndex]?.textContent, box.checked];
  }, name, across);
  await pause(900);
  return [said, await there(() => window.writethen.session.json("print_json").paper)];
};
const print = async () => {
  await agree();
  await menu("File", "Print…");
  const start = Date.now();
  // From the second time on Safari asks whether the page may.
  while (!(await sheets()).length && Date.now() - start < 200_000) { await touch("Allow", { kind: "button", wait: 0 }); await pause(500); }
  await pause(3000);
  return [Date.now() - start, await sheets()];
};

await step("the page", open);
await fill(100);
await hide();
await step("Print, three pages", async () => { const said = await print(); picture("sheet"); return said; });
await step("and turned and back", again);
if (what === "all") {
  await step("the part of the paper that is for the page", async () => {
    await style("@media print { #print > :not(style) { width: 100% !important; height: 6000px !important; background: red } }");
    await turn("Landscape"); picture("Letter landscape");
    await turn("Portrait"); picture("Letter portrait");
    const said = await paper("A4"); picture("A4 portrait");
    await turn("Landscape"); picture("A4 landscape");
    await turn("Portrait");
    return [said, await paper("US Letter")];
  });
  for (const wide of [100, 97, 96, 95, 94, 93, 92, 90]) await step(`Letter on Letter, ${wide} % wide`, async () => {
    await style(`@media print { #print > :not(style) { width: ${wide}% !important; height: auto !important; outline: 1px solid red } }`);
    const said = await again();
    picture(`Letter ${wide}`);
    return said;
  });
  await step("the sheet is shut", back);
  await step("an A4 document", async () => { await style(""); return [await setUp("A4", false), await print(), await paper("A4"), await sheets()]; });
  for (const wide of [100, 98, 97, 96, 95, 94, 92]) await step(`A4 on A4, ${wide} % wide`, async () => {
    await style(`@media print { #print > :not(style) { width: ${wide}% !important; height: auto !important; outline: 1px solid red } }`);
    const said = await again();
    picture(`A4 ${wide}`);
    return said;
  });
  await step("the sheet is shut again", back);
  await step("a document that is wider than it is high", async () => { await style(""); return [await setUp("US Letter", true), await print()]; });
  for (const wide of [100, 92, 88, 85, 82, 78]) await step(`across, ${wide} % wide`, async () => {
    await style(`@media print { #print > :not(style) { width: ${wide}% !important; height: auto !important; outline: 1px solid red } }`);
    await turn("Portrait"); const upright = await sheets();
    await turn("Landscape"); picture(`across ${wide}`);
    return { upright, across: await sheets() };
  });
}
if (what === "mended") {
  await step("the sheet is shut", back);
  for (const [name, across] of [["A4", false], ["US Letter", true], ["A4", true]]) {
    await step(`${name}${across ? ", across" : ""}`, async () => {
      const said = [await setUp(name, across), await print()];
      const chosen = await paper(name);
      await turn(across ? "Landscape" : "Portrait");
      picture(`${name} ${across ? "across" : "upright"}`);
      const pages = await there(() => window.writethen.session.json("print_json").pages.length);
      return { said, chosen, pages, sheets: await sheets() };
    });
    await step("shut", back);
  }
}
await finish();

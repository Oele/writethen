// Run beside the public Safari simulator tools with a built WriteThen in web/.
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { begin } from "./phone-hands.mjs";

const device = process.argv[2];
assert.ok(/^i(?:Phone|Pad)/.test(device), "pass an installed iPhone or iPad simulator name");
const run = randomUUID().slice(0, 8);
const ui = await begin(device);
const { there, hands, becomes, pause } = ui;

// Use the native element's position. Safari and Files can both expose a Search control.
async function hit(node) {
  const [x, y, w, h] = node.at;
  assert.ok(w > 0 && h > 0);
  await hands("tap", { x: x + w / 2, y: y + h / 2 });
}
const visible = (e) => e.at[2] > 0 && e.at[3] > 0;
async function element(label, options = {}) {
  return (await hands("find", { label, ...options })).find(visible);
}
async function waitFor(get, timeout = 12000) {
  const until = Date.now() + timeout;
  do {
    const value = await get();
    if (value) return value;
    await pause(350);
  } while (Date.now() < until);
  return null;
}
async function blank() {
  await ui.menu("File", "New");
  if (await there(() => document.getElementById("dialog").open))
    await ui.press("#dialog button", "Don’t Save");
  await becomes("new empty document", ui.text, "");
}
async function save(file) {
  await there((body) => writethen.act((s) => s.say("type", body.replaceAll("\n", "\r"))), file.body);
  await becomes("text to save", ui.text, file.body);
  await ui.menu("File", "Save As…");
  await there((type, stem) => {
    const dialog = document.querySelector("#dialog[open]");
    const choice = [...dialog.querySelectorAll("label")].find((label) => label.textContent.trim().split(" (")[0] === type);
    choice.querySelector("input").click();
    const name = dialog.querySelector("input:not([type=radio])");
    name.value = stem;
    name.dispatchEvent(new Event("input", { bubbles: true }));
  }, file.type, file.stem);
  await ui.press("#dialog button", "Save");
  const download = await waitFor(() => element("Download", { kind: "button" }));
  assert.ok(download, "native Safari download confirmation");
  await hit(download);
  await pause(1000);
  console.log("download accepted", file.name);
}

async function pick(file) {
  // A fresh document and the change event together distinguish the opened file from the old text.
  await there(() => {
    window.chosenName = null;
    document.getElementById("file").addEventListener("change", (e) => {
      window.chosenName = e.target.files.item(0)?.name;
    }, { once: true });
  });
  await ui.menu("File", "Open…");
  // Compact layouts can offer a source menu before the system file picker.
  const source = await waitFor(async () => await element("Choose File") || await element("Choose Files"), 2500);
  if (source) await hit(source);
  const local = /iPad/.test(device) ? "On My iPad" : "On My iPhone";
  const picker = () => waitFor(async () => await element(local) || await element("Recents") || await element("Browse"), 22000);
  assert.ok(await picker(), "Files picker did not become visible");
  const tile = async () => {
    const found = await hands("find", { label: file.stem, like: true });
    const acceptable = [file.stem, file.name];
    return found.filter(visible).find((row) =>
      acceptable.includes(row.label.split(",")[0].trim()) || acceptable.includes(row.id));
  };
  let target = await tile();
  if (!target) {
    // Recents can start empty. Browse to the device or its cloud drive, then its actual Downloads folder.
    const browse = await element("Browse", { kind: "button" });
    if (browse) { await hit(browse); await pause(500); }
    for (const where of [local, "iCloud Drive"]) {
      let place = await element(where);
      if (!place) {
        const back = await element("Browse", { kind: "button" }) || await element("Back", { kind: "button" });
        if (back) { await hit(back); place = await waitFor(() => element(where), 2500); }
      }
      if (!place) continue;
      await hit(place);
      const folder = await waitFor(async () =>
        (await hands("find", { label: "Downloads" })).filter(visible)
          .find((e) => e.id !== "DownloadsButton" && !/toolbar/i.test(e.id)), 3500);
      if (folder) { await hit(folder); target = await waitFor(tile, 4500); }
      if (target) break;
    }
  }
  if (!target) {
    // Only the native Files search field inside the open picker can receive the unique filename.
    const searches = await hands("find", { label: "Search" });
    const field = searches.filter(visible).find((e) => e.label === "Search" && !/URLBar|Address/i.test(e.id));
    assert.ok(field, "no search for documents in the native picker");
    await hit(field);
    await hands("type", { text: file.stem + "\n" });
    target = await waitFor(tile, 14000);
  }
  assert.ok(target, "Files did not list " + file.name);
  await hit(target);
  await pause(1000);
  const confirm = await element("Open", { kind: "button" });
  if (confirm) await hit(confirm);
  await becomes("selected file", () => there(() => window.chosenName), file.name, 25000);
  await becomes("reopened text", ui.text, file.body);
  console.log("opened and checked", file.name);
}

try {
  await ui.open();
  const formats = [["WriteThen", "wn"], ["Word", "docx"], ["RTF", "rtf"]];
  const files = formats.map(([type, ext]) => {
    const stem = `Roundtrip-${ext}-${run}`;
    return { type, stem, name: stem + "." + ext, body: `Example for ${type}\nCafé ${run}` };
  });
  for (const file of files) { await blank(); await save(file); }
  for (const file of files) { await blank(); await pick(file); }
  const pos = await ui.word("Example");
  assert.ok(pos, "word visible in reopened document");
  await ui.tap(...pos);
  const marker = `sample${run}`;
  await hands("type", { text: marker });
  const expected = await becomes("a new edit actually entered", ui.text, (s) => s.toLowerCase().includes(marker));
  const previous = await there(() => window.me);
  await pause(5000);
  await hands("home");
  await pause(1000);
  await hands("end app");
  await hands("open");
  await ui.ready();
  await becomes("newly loaded page with recovery prompt", () => there(() =>
    window.me !== undefined && /brought back/i.test(document.querySelector("#dialog[open]")?.textContent ?? "") ? window.me : null
  ), (id) => id !== null && id !== previous, 30000);
  assert.equal(await ui.text(), expected);
  console.log("recovered newly typed text", device);
} catch (error) {
  ui.picture("file verification failed");
  console.error(error);
  try {
    const tree = await hands("tree");
    console.error(tree.split("\n").filter((line) => /Downloads|Browse|Search|Recents|Save|Open|Choose File|Roundtrip|Location/.test(line)).slice(-65).join("\n"));
  } catch { /* The simulator may already be closed. */ }
  process.exitCode = 1;
} finally {
  try { await ui.end(); } finally { await ui.site.close(); }
}

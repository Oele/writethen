// Run beside the public Safari simulator tools with a built WriteThen in web/.
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, join, relative } from "node:path";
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
  const offered = (await hands("tree")).split("\n").filter((line) => line.includes(file.stem)).map((line) => line.trim());
  console.log("native download name", file.name, offered);
  await hit(download);
  await pause(1000);
  console.log("download accepted", file.name);
}

// On the disposable runner, look only for this run's unique names within its simulator's data.
// A download confirmation alone does not say where Safari put the bytes.
function inventory(files) {
  const root = join(homedir(), "Library/Developer/CoreSimulator/Devices", ui.udid, "data");
  const scan = spawnSync("/usr/bin/find", [root, "-iname", "*" + run + "*", "-type", "f", "-print0"],
    { encoding: "utf8", timeout: 90000 });
  if (scan.status !== 0) console.log("download inventory was incomplete", scan.error?.message ?? scan.status);
  const matches = (scan.stdout ?? "").split("\0").filter(Boolean);
  for (const file of files) {
    const named = matches.filter((path) => basename(path) === file.name);
    for (const path of named) {
      const bytes = readFileSync(path);
      console.log("download bytes", relative(root, path), bytes.length, bytes.subarray(0, 8).toString("hex"));
      const magic = file.ext === "wn" ? "WriteNow" : file.ext === "docx" ? "PK" : "{\\rtf";
      assert.ok(bytes.subarray(0, magic.length).toString("ascii") === magic, "download signature of " + file.name);
    }
    const destination = named.find((path) => basename(dirname(path)) === "Downloads") ?? named[0];
    if (destination) {
      file.cloud = /Mobile Documents|com~apple~CloudDocs/.test(destination);
      const parts = relative(root, dirname(destination)).split("/");
      const anchor = Math.max(parts.lastIndexOf("File Provider Storage"), parts.lastIndexOf("com~apple~CloudDocs"));
      if (anchor !== -1) file.folders = parts.slice(anchor + 1);
      else if (parts.includes("Downloads")) file.folders = parts.slice(parts.lastIndexOf("Downloads"));
    } else {
      console.log("download name not found on disk", file.name,
        matches.filter((path) => basename(path).includes(file.stem)).map((path) => relative(root, path)));
    }
  }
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
  // XCTest's search field can echo the text that was just typed. Only a file tile (or
  // its caption), outside all text fields, may carry the synthetic filename here.
  const tile = async () => {
    const tree = (await hands("tree")).split("\n");
    const ancestors = [];
    for (const line of tree) {
      const row = /^(\s*)(\w+),.*?\{\{([\d.-]+), ([\d.-]+)\}, \{([\d.-]+), ([\d.-]+)\}\}/.exec(line);
      if (!row) continue;
      while (ancestors.length && ancestors.at(-1).depth >= row[1].length) ancestors.pop();
      const forbidden = ancestors.at(-1)?.forbidden || /^(SearchField|TextField|WebView|Keyboard)$/.test(row[2]);
      ancestors.push({depth: row[1].length, forbidden});
      if (forbidden || !/^(Cell|Icon|Button|StaticText)$/.test(row[2])) continue;
      const label = /label: '([^']*)'/.exec(line)?.[1]?.split(",")[0].trim();
      const id = /identifier: '([^']*)'/.exec(line)?.[1];
      if ([file.stem, file.name].some((wanted) => wanted === label || wanted === id)) {
        const node = { at: row.slice(3).map(Number) };
        if (visible(node)) return node;
      }
    }
  };
  const names = [local, "iCloud Drive"];
  if (file.cloud) names.reverse();
  async function reportPicker(label) {
    const tree = (await hands("tree")).split("\n");
    console.log("Files", label, tree.filter((line) =>
      /DOC\.sidebar|NavigationBar|SearchField|Selected|Downloads|Roundtrip|Probe(wn|rtf|docx)|No Results|No Items/.test(line)
    ).slice(-45).join("\n"));
  }
  async function search(scope) {
    const line = (await hands("tree")).split("\n").find((l) => /^\s*SearchField,/.test(l) && l.includes("label: 'Search'"));
    if (!line) return;
    if (!line.includes("value: " + file.stem.slice(0, 11))) {
      const bounds = /\{\{([\d.-]+), ([\d.-]+)\}, \{([\d.-]+), ([\d.-]+)\}\}/.exec(line);
      if (!bounds) return;
      await hit({ at: bounds.slice(1).map(Number) });
      await hands("type", { text: file.stem + "\n" });
    }
    // Search initially selects Recents even after the user entered a location. Select the location explicitly.
    for (const name of [scope, "Downloads", ...names].filter(Boolean)) {
      const location = await element(name, { kind: "button" });
      if (location && location.id !== "DownloadsButton") {
        await hit(location);
        console.log("search scope", name);
        break;
      }
    }
    return waitFor(tile, 16000);
  }
  let target = await tile();
  for (const where of names) {
    if (target) break;
    let place = await element(where);
    for (const name of ["Browse", "Back", "Browse"]) {
      if (place) break;
      const back = await element(name, { kind: "button" });
      if (back) { await hit(back); place = await waitFor(() => element(where), 3500); }
    }
    if (!place) continue;
    await hit(place);
    const folders = (where === names[0] && file.folders) || ["Downloads"];
    let scope = where;
    for (const name of folders) {
      const row = await waitFor(async () =>
        (await hands("find", { label: name })).filter(visible)
          .find((e) => e.id !== "DownloadsButton" && !/toolbar/i.test(e.id)), 3500);
      if (!row) break;
      await hit(row);
      scope = name;
    }
    await reportPicker(where + "/" + folders.join("/"));
    target = await waitFor(tile, 5000) || await search(scope);
    if (!target) await reportPicker("after searching " + where);
  }
  if (!target) {
    // Recents can be the only collection visible until Search exposes the other scopes.
    target = await search(names[0]);
    if (!target) await reportPicker("final scoped search");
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

async function recovery() {
  await blank();
  await there(() => writethen.act((s) => s.say("type", "Example recovery document")));
  const pos = await ui.word("Example");
  assert.ok(pos, "word visible in recovery fixture");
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
  await ui.agree();
}

async function diagnostics(label, error) {
  console.error(label, error);
  ui.picture(label + " failed");
  try {
    const tree = await hands("tree");
    console.error(tree.split("\n").filter((line) => /Downloads|Browse|Search|Recents|Save|Open|Choose File|Probe(wn|rtf|docx)|Location/.test(line)).slice(-65).join("\n"));
  } catch { /* The simulator may already be closed. */ }
}

const failed = [];
let needsReset = false;
async function attempt(label, body) {
  try {
    if (needsReset) {
      await hands("end app");
      const address = new URL(ui.site.address);
      address.searchParams.set("probe", randomUUID());
      await ui.open(address.href);
      await becomes("fresh test page", () => there(() => location.search), address.search);
      await ui.agree();
      needsReset = false;
    }
    await body();
    console.log("PASS", label);
  } catch (error) {
    failed.push(label);
    needsReset = true;
    await diagnostics(label, error);
  }
}

try {
  await ui.open();
  const formats = [["WriteThen", "wn"], ["Word", "docx"], ["RTF", "rtf"]];
  const files = formats.map(([type, ext]) => {
    const stem = `Probe${ext}${run}`;
    return { type, ext, stem, name: stem + "." + ext, body: `Example for ${type}\nCafé ${run}` };
  });
  for (const file of files) await attempt("save " + file.ext, async () => { await blank(); await save(file); });
  await attempt("download inventory", () => inventory(files));
  await attempt("recovery", recovery);
  for (const file of files) await attempt("open " + file.ext, async () => { await blank(); await pick(file); });
  assert.equal(failed.length, 0, "Failed checks: " + failed.join(", "));
} catch (error) {
  console.error(error);
  process.exitCode = 1;
} finally {
  try { await ui.end(); } finally { await ui.site.close(); }
}

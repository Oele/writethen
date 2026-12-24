// File ▸ Merge… and Merge Helper (spec/merge.md): a letter and a data document make one document with
// a letter for each record.

import { alertBox, askDialog, chooseDialog, focusTextAgain, mergeDialog } from "./dialogs.js";
import { host } from "./host.js";

const COMMANDS = [
  ["IF", "«IF fieldname > value»text«ENDIF»"],
  ["IF ELSE", "«IF fieldname > value»text1«ELSE»text2«ENDIF»"],
  ["SET", "«SET fieldname =?»"],
  ["ASK", "«ASK fieldname =?message»"],
  ["INCLUDE", "«INCLUDE ?»"],
  ["OMIT", "«OMIT»"],
  ["NEXT", "«NEXT»"],
  ["DATA…"],
  ["«", "«"],
  ["»", "»"],
];
const element = (tag, props = {}, ...children) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...children);
  return e;
};

/** Fills the Merge Helper's panel. `session` gives the letter, `act` changes it; `read` makes a
    chosen file a document to merge ({bytes} or {text, breaks}), or null if it is none. Returns the two
    commands and `ready`, for when another document takes the letter's place. */
export function buildMerging(panel, { Session, session, act, read, focusText }) {
  // The files chosen on this page, by the names letters have for them: a page cannot look for a
  // file itself. The program round it can, beside the letter.
  const files = new Map();
  let names = null; // the chosen data document's field names

  /** The document a letter calls `name`; null if none is chosen. */
  async function documentFor(name, data) {
    // A file that was changed since cannot be read again: it is asked for once more.
    const there = (await host?.find(name)) ?? files.get(name);
    const known = there && (await read(there).catch(() => null));
    if (known) return known;
    const heading = data ? "Select the Data Document:" : "Select the document to include:";
    const file = await chooseDialog(heading, `The letter calls it “${name}”.`);
    if (file) files.set(name, file);
    return file && read(file);
  }

  /** Runs a merge as far as it goes: the letters' session, and whether it was stopped. */
  async function run(merge) {
    for (;;) {
      const step = merge.step();
      let stop = false;
      if (step.kind === "document") merge.provide(await documentFor(step.name, step.data));
      else if (step.kind === "problem") stop = (await alertBox(step.message, ["Continue", "Stop Merge"])) !== "Continue";
      else if (step.kind === "ask") {
        const answer = await askDialog(step.message, step.before);
        stop = answer === null;
        if (!stop) merge.answer(answer);
      }
      if (stop || step.kind === "done") return { merged: merge.finish(), stopped: stop };
    }
  }

  /** Merge…; `use` shows the letters as the document, `print` prints them. */
  async function merge(use, print) {
    const chosen = await mergeDialog();
    if (!chosen) return;
    const started = session().merge(chosen.from, chosen.to);
    if (!started) return focusText();
    const { merged, stopped } = await run(started);
    if (!chosen.printer) return use(merged);
    if (!stopped) await print(merged);
    merged.close();
    focusTextAgain();
  }

  /** Asks for the data document and puts the command that names it at the letter's start. */
  async function chooseData() {
    const file = await chooseDialog("Select the Data Document:");
    const found = file && (await read(file));
    if (!found) return act((s) => s.call("insert_data_command", 0));
    names = Session.fieldNames(found);
    files.set(file.name, file);
    act((s) => s.say("insert_data_command", file.name));
    fill();
  }

  const popUp = (label) => element("select", { ariaLabel: label });
  const [commands, fields] = [popUp("Insert Command"), popUp("Insert Fieldname")];
  const items = (select, list) => {
    const title = element("option", { textContent: select.ariaLabel, hidden: true });
    select.replaceChildren(title, ...list.map((textContent) => element("option", { textContent })));
    select.disabled = !list.length;
  };
  const fill = () => items(fields, names ?? []);
  const insert = (text) => act((s) => s.say("insert_merge_text", text));
  commands.onchange = () => {
    const [, text] = COMMANDS[commands.selectedIndex - 1];
    commands.selectedIndex = 0;
    if (text) insert(text);
    else chooseData();
  };
  fields.onchange = () => {
    const name = fields.value;
    fields.selectedIndex = 0;
    insert(`«${name}»`);
  };
  const hide = () => {
    panel.hidden = true;
    focusText();
  };
  panel.replaceChildren(element("form", {},
    element("div", { className: "buttons" }, commands, fields),
    element("button", { type: "button", className: "close", textContent: "×", ariaLabel: "Close", onclick: hide })));
  items(commands, COMMANDS.map(([label]) => label));

  /** Merge Helper: asks for the data document first, unless the letter names one that was chosen. */
  async function helper() {
    const name = session().text("data_command");
    const file = (name && (await host?.find(name))) || files.get(name);
    const known = file && (await read(file).catch(() => null));
    if (known) names = Session.fieldNames(known);
    else if (!names) await chooseData();
    fill();
    panel.hidden = false;
    focusText();
  }
  const ready = () => {
    panel.hidden = true;
    names = null;
  };
  return { merge, helper, ready };
}

// The guide's pictures, of WriteThen's own page with texts made for them, and its table of keys.
// pictures.sh runs this; the tools are those of the page's tests.

import { readFile, writeFile } from "node:fs/promises";
import { becomes, pageTest } from "../../web/tests/page.mjs";
import { asMac, asProgram, keysTable, pageMenus } from "../../web/tests/menus.mjs";

const here = (name) => new URL(name, import.meta.url);
const wanted = (process.env.WRITETHEN_PICTURES ?? "").split(" ").filter(Boolean);
const chosen = (name) => !wanted.length || wanted.includes(name);

/** A picture `NAME.png`: `body` gets the page as it should be, and says which part of the window to take. */
function picture(name, { folder = "pictures", ...size }, body) {
  pageTest(name, async (tab) => {
    await scroll(tab, 85); // The text begins near the top in such a low window.
    const clip = await body(tab);
    // The insertion point blinks: it shows in every picture, or in none.
    await tab.page.evaluate(() => document.fonts.ready);
    const whole = { x: 0, y: 0, ...tab.page.viewportSize() };
    await tab.page.screenshot({ path: here(`${folder}/${name}.png`).pathname, clip: { ...whole, ...clip }, caret: "initial" });
  }, { width: 672, height: 520, scale: 2, ...size, skip: !chosen(name) });
}

const ADDRESS = "Rosa Alder\n12 Mill Lane\nLeeds";
const LETTER = `${ADDRESS}\n\n3 March 2027\n\nDear Tom,\n\nThank you for the seeds. The beans are up already, and the first of them have reached the kitchen window. The poppies take their time, as you said they would.\n\nCome and see them in June. There will be strawberries, and the train still stops at the bridge if you ask the driver.`;

/** Selects paragraphs by their numbers, in the core: `act` runs what the menus run. */
const select = (tab, from, to, change) => tab.page.evaluate(async ([from, to]) => {
  const { act } = window.writethen;
  act((s) => {
    s.say("key", "alt+a");
    s.say("key", "Left");
    for (let n = 0; n < from; n++) s.say("key", "Down");
    for (let n = from; n < to; n++) s.say("key", "shift+Down");
    s.say("key", "alt+shift+Right");
  });
}, [from, to]).then(() => change?.());
const call = (tab, name, ...args) => tab.page.evaluate(([name, args]) => window.writethen.act((s) => s.call(name, ...args)), [name, args]);
const font = (tab, name) => tab.page.evaluate((name) => window.writethen.act((s) => s.say("font", name)), name);
const press = (tab, ...keys) => tab.page.evaluate((keys) => window.writethen.act((s) => keys.forEach((k) => s.say("key", k))), keys);
const scroll = (tab, top) => tab.scrollTo(top);
/** Where something is, with some room round it. */
async function round(tab, selector, room = 0) {
  const boxes = await tab.page.locator(selector).evaluateAll((all) => all.map((e) => e.getBoundingClientRect().toJSON()));
  const [left, top] = [Math.min(...boxes.map((b) => b.left)), Math.min(...boxes.map((b) => b.top))];
  const [right, bottom] = [Math.max(...boxes.map((b) => b.right)), Math.max(...boxes.map((b) => b.bottom))];
  return { x: left - room, y: top - room, width: right - left + 2 * room, height: bottom - top + 2 * room };
}

async function letter(tab) {
  await font(tab, "New York");
  await tab.fill(LETTER);
  await select(tab, 0, 0);
  await call(tab, "size", 18);
  await call(tab, "style", 1);
  await select(tab, 0, 2);
  await press(tab, "alt+shift+c");
}

picture("window", { height: 470 }, async (tab) => {
  await letter(tab);
  await press(tab, "alt+a", "Right", "Home");
});

picture("letter", { height: 300 }, async (tab) => {
  await letter(tab);
  await select(tab, 0, 2);
  await scroll(tab, 0);
});

const look = (tab, name) => tab.page.evaluate((classic) => {
  document.querySelector("#pop-ups .menu:last-child > button").click();
  [...document.querySelectorAll("#pop-ups .open .items button")][classic ? 1 : 0].click();
}, name === "Classic");

picture("classic", { height: 470 }, async (tab) => {
  await letter(tab);
  await press(tab, "alt+a", "Right");
  await look(tab, "Classic");
  await scroll(tab, 0);
  await tab.page.mouse.move(400, 300);
});

// For the page itself (web/page/looks.js), which shows them at half their size.
for (const name of ["Modern", "Classic"]) {
  picture(`look-${name.toLowerCase()}`, { height: 504, scale: 1, folder: "../../web/page" }, async (tab) => {
    await letter(tab);
    await look(tab, name);
    await select(tab, 0, 2);
    await scroll(tab, 0);
    await tab.page.mouse.move(400, 300);
  });
}

picture("invisibles", { height: 300 }, async (tab) => {
  await tab.fill("Seeds for Tom\nBeans\tforty\nPoppies\ta handful, not more");
  await tab.menu("View", "Show Invisibles");
  await scroll(tab, 0);
  return { x: 56, y: 165, width: 560, height: 90 };
});

picture("styles-of-letters", { height: 420 }, async (tab) => {
  const looks = [[1, "Bold"], [2, "Italic"], [4, "Outline"], [5, "Shadow"], [6, "Condense"], [7, "Extend"], [8, "Strike Thru"], [19 + 1, "Single"],
    [19 + 2, "Double"], [19 + 3, "Thick"], [19 + 6, "Dashed"], [19 + 7, "Dotted"]];
  await font(tab, "New York");
  await call(tab, "size", 18);
  for (const [k, [item, name]] of looks.entries()) {
    await call(tab, "style", item);
    await tab.fill(name);
    await call(tab, "style", item);
    if (k % 4 < 3) await tab.fill("   ");
    else await press(tab, "Return");
  }
  await tab.fill("H");
  await call(tab, "size", 12);
  await call(tab, "style", 10);
  await tab.fill("2");
  await call(tab, "style", 11);
  await call(tab, "size", 18);
  await tab.fill("O, 5");
  await call(tab, "size", 12);
  await call(tab, "style", 9);
  await tab.fill("th");
  await call(tab, "style", 11);
  await call(tab, "size", 18);
  await tab.fill(" of May");
  await scroll(tab, 0);
  await tab.page.mouse.move(5, 5);
  return { x: 72, y: 170, width: 560, height: 120 };
});

picture("ruler", { height: 300 }, async (tab) => {
  await tab.fill("Alpha");
  await press(tab, "alt+shift+j");
  return { height: 100 };
});

picture("tabs", { height: 420 }, async (tab) => {
  const { page } = tab;
  await font(tab, "New York");
  await tab.fill("Bean soup");
  // Without the tabs of a new document, and with a decimal one.
  const middle = async (what) => { const b = await what.boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2]; };
  for (let n = 0; n < 3; n++) {
    const at = await middle(page.locator("#ruler .handle").filter({ hasText: "Left tab" }).first());
    await tab.drag(at, [at[0], at[1] + 150]);
  }
  const from = await middle(page.locator("#ruler .well").nth(3));
  await tab.drag(from, [30 + 432, from[1] + 38]);
  await tab.page.mouse.move(5, 300);
  await page.locator("#keys").focus();
  const priced = async (price) => {
    await page.keyboard.down("Tab");
    await page.waitForTimeout(250);
    await page.keyboard.type(".");
    await page.keyboard.up("Tab");
    await tab.type(price);
  };
  await press(tab, "alt+Right");
  await priced("4.50");
  for (const [dish, price] of [["Leek pie with cheese", "11.25"], ["Pears in red wine", "6.80"]]) {
    await tab.press("Enter");
    await tab.type(dish);
    await priced(price);
  }
  await scroll(tab, 0);
  return { y: 34, height: 220 };
});

const REPORT = "The garden in March\nThe first week was wet, and nobody went out but to look at the snails. After that the sun came, and with it the neighbours.";

picture("style", { height: 520 }, async (tab) => {
  await tab.fill(REPORT);
  await select(tab, 0, 0);
  await font(tab, "Helvetica");
  await call(tab, "size", 18);
  await call(tab, "style", 1);
  await call(tab, "paragraph_style", 0);
  await tab.page.locator("#styles").waitFor();
  await tab.page.locator("#styles input").first().fill("Heading");
  return round(tab, "#styles", 1);
});

picture("table", { height: 460 }, async (tab) => {
  await tab.menu("Format", "Insert Table…");
  await tab.dialog.locator("[aria-label='Format 2'], [title='Format 2']").first().click();
  await tab.field("Columns").fill("4");
  await tab.field("Rows").fill("4");
  await tab.answer("OK");
  const cells = ["Bed", "Seeds", "Sown", "Up", "By the wall", "Beans", "2 March", "11 March", "Middle", "Leeks", "9 March", "", "Near the path", "Poppies", "9 March", ""];
  for (const [n, cell] of cells.entries()) {
    if (n) await tab.press("Tab");
    if (cell) await tab.type(cell);
  }
  await tab.press("ArrowUp", "ArrowUp");
  await scroll(tab, 0);
  return { y: 34, height: 420 };
});

picture("header", { height: 420 }, async (tab) => {
  await tab.fill(REPORT);
  await press(tab, "alt+a", "Left");
  await press(tab, "alt+shift+h");
  await press(tab, "alt+a");
  await tab.fill("The Allotment News");
  await call(tab, "style", 0);
  await tab.type(" \u2013 page ");
  await tab.menu("Format", "Insert Page #");
  return { x: 20, y: 99, width: 632, height: 60 };
});

picture("note", { height: 420 }, async (tab) => {
  await tab.fill(`${"\n".repeat(32)}In the second week it rained again, and the lettuce went. There were eleven holes in the last leaf. I have counted them.\n\nSnails do not like to cross copper.`);
  await press(tab, "alt+shift+n");
  await tab.fill("Nor do they like coffee, but that is dear.");
  await press(tab, "alt+d");
  await tab.fill(" We put a ring of it round the new plants, and slept well.");
  await scroll(tab, 1000);
  const [{ y, height }] = (await tab.view()).pages;
  await scroll(tab, y + height - 300);
  return { x: 20, y: 99, width: 632, height: 290 };
});

picture("picture", { height: 420 }, async (tab) => {
  await tab.fill("The boat, before we painted it.");
  await tab.press("Enter");
  const drawn = await tab.page.evaluate(() => {
    const canvas = Object.assign(document.createElement("canvas"), { width: 300, height: 170 });
    const c = canvas.getContext("2d");
    c.scale(0.5, 0.5);
    const shape = (colour, ...points) => {
      c.fillStyle = colour;
      c.beginPath();
      points.forEach(([x, y]) => c.lineTo(x, y));
      c.fill();
    };
    c.fillStyle = "#cfe6f5";
    c.fillRect(0, 0, 600, 340);
    c.fillStyle = "#f6d365";
    c.beginPath();
    c.arc(500, 70, 34, 0, 7);
    c.fill();
    shape("#8a5a33", [150, 230], [450, 230], [400, 290], [200, 290]);
    c.fillStyle = "#5b3b20";
    c.fillRect(292, 50, 9, 182);
    shape("#fff", [306, 60], [306, 215], [430, 215]);
    shape("#e4574c", [287, 80], [287, 215], [190, 215]);
    c.fillStyle = "#3f7fae";
    c.fillRect(0, 280, 600, 60);
    return canvas.toDataURL("image/png").split(",")[1];
  });
  await tab.choose("#insert-file", "boat.png", Buffer.from(drawn, "base64"));
  await becomes("the picture", async () => (await tab.view()).lines.some((l) => l.pieces.some((p) => p.graphic)), true);
  await scroll(tab, 0);
  const place = async () => {
    const line = (await tab.view()).lines.find((l) => l.pieces.some((p) => p.graphic));
    const box = await tab.page.locator("#view").boundingBox();
    const piece = line.pieces.find((p) => p.graphic);
    return [box.x + piece.x, box.y + line.top];
  };
  const [x, y] = await place();
  await tab.page.mouse.dblclick(x + 60, y + 60);
  await tab.page.mouse.move(5, 5);
  return { x: 56, y: 165, width: 560, height: 230 };
});

picture("page-setup", { height: 640 }, async (tab) => {
  await tab.menu("File", "Page Setup…");
  await tab.dialog.waitFor();
  return round(tab, "#dialog", 0);
});

picture("preferences", { height: 640 }, async (tab) => {
  await tab.menu("File", "WriteThen Preferences…");
  await tab.dialog.waitFor();
  return round(tab, "#dialog", 0);
});

picture("find", { height: 420 }, async (tab) => {
  await tab.fill(REPORT);
  await press(tab, "alt+a", "Left");
  await tab.menu("Edit", "Find/Replace…");
  const { page } = tab;
  await page.getByLabel("Find text", { exact: false }).first().fill("snails");
  await page.getByLabel("Replace with", { exact: false }).first().fill("slugs");
  await page.locator("#find button").filter({ hasText: /^Find$/ }).click();
  await scroll(tab, 60);
});

picture("spelling", { height: 420 }, async (tab) => {
  await tab.fill(REPORT.replace("snails", "snials"));
  await press(tab, "alt+a", "Left");
  await tab.menu("Edit", "Check Spelling…");
  const { page } = tab;
  await page.locator("#spelling button").filter({ hasText: /^Check$/ }).click();
  await scroll(tab, 60);
});

picture("merge", { height: 420 }, async (tab) => {
  await tab.fill("Dear ");
  await tab.menu("File", "Merge Helper");
  await tab.choose("#dialog input[type=file]", "people.txt", "Name\tCity\tAmount\nRosa Alder\tLeeds\t40\nTom Birch\tYork\t25");
  await tab.answer("Open");
  await tab.answer("No");
  const { page } = tab;
  await page.locator("#merge").waitFor();
  await press(tab, "alt+Right");
  const field = (name) => page.locator("#merge").getByLabel("Insert Fieldname", { exact: true }).selectOption(name);
  await field("name");
  await tab.fill(",\n\nThank you for your gift of £");
  await field("amount");
  await tab.fill(". The new bridge over the pond is almost paid for. We hope to see you there, if ");
  await field("city");
  await tab.fill(" is not too far.");
  await scroll(tab, 60);
});

picture("preview", { width: 672, height: 420 }, async (tab) => {
  const words = "The beans came up in the second week, and the leeks a little later. Nobody had counted on the snails. ";
  for (let page = 1; page <= 6; page++) {
    if (page > 1) await press(tab, "alt+shift+b");
    await font(tab, "Times");
    await call(tab, "size", 24);
    await tab.fill(`Chapter ${page}`);
    await call(tab, "size", 12);
    await tab.fill(`\n\n${`${words.repeat(5)}\n\n`.repeat([5, 7, 4, 6, 2, 5][page - 1])}`);
  }
  await press(tab, "alt+a", "Left");
  await tab.menu("File", "Print Preview");
  await tab.page.locator('.panel button[title^="Many"]').click();
  await tab.page.mouse.move(5, 5);
});

pageTest("the table of keys", async (tab) => {
  await asMac(tab);
  await asProgram(tab);
  const table = keysTable(await pageMenus(tab));
  const page = await readFile(here("keys.html"), "utf8");
  await writeFile(here("keys.html"), page.replace(/(<!-- keys.*-->\n)[^]*(<!-- end of keys -->)/, (_, start, end) => `${start}${table}\n${end}`));
}, { skip: !chosen("keys") });

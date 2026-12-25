// The guide's pictures, of WriteThen's own page with texts made for them, and its table of keys. A picture is made in
// each language that has a page with it. pictures.sh runs this; the tools are those of the page's tests.

import { readdirSync, readFileSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import { becomes, pageTest } from "../../web/tests/page.mjs";
import { asMac, keysTable } from "../../web/tests/menus.mjs";

const here = (name) => new URL(name, import.meta.url);
const wanted = (process.env.WRITETHEN_PICTURES ?? "").split(" ").filter(Boolean);
/** By its name in all languages, by `nl/NAME` in one, or by `nl/` with all of that. */
const chosen = (folder, name) => !wanted.length || [name, folder + name, folder].some((one) => wanted.includes(one));

/** What is written in the pictures, by language. */
const TEXTS = {
  en: {
    folder: "",
    locale: "en-US",
    letter: "Rosa Alder\n12 Mill Lane\nLeeds\n\n3 March 2027\n\nDear Tom,\n\nThank you for the seeds. The beans are up already, and the first of them have reached the kitchen window. The poppies take their time, as you said they would.\n\nCome and see them in June. There will be strawberries, and the train still stops at the bridge if you ask the driver.",
    seeds: "Seeds for Tom\nBeans\tforty\nPoppies\ta handful, not more",
    lowAndHigh: ["H", "2", "O, 5", "th", " of May"],
    dishes: [["Bean soup", "4.50"], ["Leek pie with cheese", "11.25"], ["Pears in red wine", "6.80"]],
    report: "The garden in March\nThe first week was wet, and nobody went out but to look at the snails. After that the sun came, and with it the neighbours.",
    snails: { right: "snails", other: "slugs", wrong: "snials" },
    heading: "Heading",
    cells: ["Bed", "Seeds", "Sown", "Up", "By the wall", "Beans", "2 March", "11 March", "Middle", "Leeks", "9 March", "", "Near the path", "Poppies", "9 March", ""],
    paper: ["The Allotment News", " \u2013 page "],
    noted: "In the second week it rained again, and the lettuce went. There were eleven holes in the last leaf. I have counted them.\n\nSnails do not like to cross copper.",
    note: "Nor do they like coffee, but that is dear.",
    afterNote: " We put a ring of it round the new plants, and slept well.",
    boat: "The boat, before we painted it.",
    list: "people.txt",
    people: "Name\tCity\tAmount\nRosa Alder\tLeeds\t40\nTom Birch\tYork\t25",
    // Every second one is a field.
    merged: ["Dear ", "name", ",\n\nThank you for your gift of £", "amount", ". The new bridge over the pond is almost paid for. We hope to see you there, if ", "city", " is not too far."],
    chapter: "Chapter",
    chapters: "The beans came up in the second week, and the leeks a little later. Nobody had counted on the snails. ",
  },
  nl: {
    folder: "nl/",
    locale: "nl-NL",
    letter: "Roos Elsman\nMolenpad 12\nBerkendam\n\n3 maart 2027\n\nBeste Tom,\n\nDank je wel voor de zaden. De bonen zijn al op, en de eerste komen tot aan het keukenraam. De klaprozen nemen de tijd, zoals je al zei.\n\nKom in juni eens kijken. Dan zijn er aardbeien, en de trein stopt nog steeds bij de brug als je het de machinist vraagt.",
    seeds: "Zaden voor Tom\nPrei\tveertig\nKlaprozen\teen handje, niet meer",
    lowAndHigh: ["H", "2", "O, 35 m", "2", " tuin"],
    dishes: [["Bonensoep", "4,50"], ["Preitaart met kaas", "11,25"], ["Peren in rode wijn", "6,80"]],
    report: "De tuin in maart\nDe eerste week was nat, en niemand kwam buiten, behalve om naar de slakken te kijken. Daarna kwam de zon, en met de zon de buren.",
    snails: { right: "slakken", other: "naaktslakken", wrong: "slkaken" },
    heading: "Kop",
    cells: ["Plaats", "Zaad", "Gezaaid", "Opgekomen", "Bij de muur", "Bonen", "2 maart", "11 maart", "Midden", "Prei", "9 maart", "", "Langs het pad", "Klaprozen", "9 maart", ""],
    paper: ["Nieuws van de volkstuin", " \u2013 pagina "],
    noted: "In de tweede week regende het weer, en weg was de sla. In het laatste blad zaten elf gaten. Ik heb ze geteld.\n\nSlakken kruipen niet graag over koper.",
    note: "Van koffie houden ze ook niet, maar die is duur.",
    afterNote: " We legden er een ring van om de nieuwe planten, en sliepen goed.",
    boat: "De boot, voordat we hem schilderden.",
    list: "adressen.txt",
    people: "Naam\tPlaats\tBedrag\nRoos Elsman\tBerkendam\t40\nTom Lindeman\tOoststede\t25",
    merged: ["Beste ", "naam", ",\n\nDank je wel voor je gift van € ", "bedrag", ". De nieuwe brug over de vijver is bijna betaald. We hopen je daar te zien, als ", "plaats", " niet te ver weg is."],
    chapter: "Hoofdstuk",
    chapters: "De bonen kwamen op in de tweede week, en de prei wat later. Niemand had op de slakken gerekend. ",
  },
};

/** The names of the pictures that a language's pages show. */
const shown = ({ folder }) => readdirSync(here(`./${folder}`)).filter((name) => name.endsWith(".html"))
  .flatMap((name) => [...readFileSync(here(folder + name), "utf8").matchAll(/pictures\/([^"]+)\.png/g)].map(([, picture]) => picture));

/** How wide a picture is on its page, and how wide a window has to be for the menus to stand in one row. */
const [WIDTH, WIDE] = [672, 800];

/** Pictures `NAME.png`: `body` gets the page as it should be with what is written there, and says which part of the
    window to take. One with `menus` shows them, and in another language the window is wider for that and all in it a
    little smaller. A Mac has other names for some menus there, so its application has such pictures of its own, which
    mac/build.sh puts in the place of these. One for a `folder` of its own is there in every language, as `NAME-nl.png`
    in another. */
function picture(name, { folder, menus = false, ...size }, body) {
  for (const [code, texts] of Object.entries(TEXTS).filter(([, texts]) => folder || shown(texts).includes(name))) {
    const [own, onMac] = folder ? [`${folder}/${name}${code === "en" ? "" : `-${code}`}`, `../../mac/looks/${name}-${code}`]
      : [`${texts.folder}pictures/${name}`, `../../mac/guide/${texts.folder}pictures/${name}`];
    for (const path of menus && code !== "en" ? [own, onMac] : [own]) {
      pageTest(path, async (tab) => {
        if (path === onMac) await asMac(tab);
        await scroll(tab, 85); // The text begins near the top in such a low window.
        const clip = await body(tab, texts);
        // The insertion point blinks: it shows in every picture, or in none.
        await tab.page.evaluate(() => document.fonts.ready);
        const whole = { x: 0, y: 0, ...tab.page.viewportSize() };
        await tab.page.screenshot({ path: new URL(`${path}.png`, import.meta.url).pathname, clip: { ...whole, ...clip }, caret: "initial" });
      }, {
        height: 520, ...(menus && code !== "en" ? { width: WIDE, scale: (2 * WIDTH) / WIDE } : { width: WIDTH, scale: 2 }),
        ...size, locale: texts.locale, speaks: code === "en" ? null : code, skip: !chosen(texts.folder, name),
      });
    }
  }
}

/** One of WriteThen's own texts as this page has it. */
const said = (tab, text) => tab.page.evaluate((text) => window.writethen.session.constructor.said(text, "") ?? text, text);
const menu = async (tab, ...names) => tab.menu(...await Promise.all(names.map((name) => said(tab, name))));
const button = async (tab, panel, name) => {
  const label = await said(tab, name);
  await tab.page.locator(`${panel} button`).filter({ hasText: new RegExp(`^${label}$`) }).click();
};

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
/** A part of the window that lies `y` below the menus, which may take two rows. */
const below = async (tab, { y, ...part }) => ({ ...part, y: y + (await tab.page.locator("#ruler").boundingBox()).y });
/** Where something is, with some room round it, and nothing of what is behind its edge. */
async function round(tab, selector, room = 0) {
  const boxes = await tab.page.locator(selector).evaluateAll((all) => all.map((e) => e.getBoundingClientRect().toJSON()));
  const [left, top] = [Math.min(...boxes.map((b) => b.left)), Math.min(...boxes.map((b) => b.top))];
  const [right, bottom] = [Math.max(...boxes.map((b) => b.right)), Math.max(...boxes.map((b) => b.bottom))];
  // In halves of a pixel, as the pictures are twice as large.
  const y = Math.ceil((top - room) * 2) / 2;
  return { x: left - room, y, width: right - left + 2 * room, height: Math.floor((bottom + room) * 2) / 2 - y };
}

async function letter(tab, texts) {
  await font(tab, "New York");
  await tab.fill(texts.letter);
  await select(tab, 0, 0);
  await call(tab, "size", 18);
  await call(tab, "style", 1);
  await select(tab, 0, 2);
  await press(tab, "alt+shift+c");
}

picture("window", { menus: true, height: 470 }, async (tab, texts) => {
  await letter(tab, texts);
  await press(tab, "alt+a", "Right", "Home");
});

picture("letter", { menus: true, height: 300 }, async (tab, texts) => {
  await letter(tab, texts);
  await select(tab, 0, 2);
  await scroll(tab, 0);
});

const look = (tab, name) => tab.page.evaluate((classic) => {
  document.querySelector("#pop-ups .menu:last-child > button").click();
  [...document.querySelectorAll("#pop-ups .open .items button")][classic ? 1 : 0].click();
}, name === "Classic");

picture("classic", { menus: true, height: 470 }, async (tab, texts) => {
  await letter(tab, texts);
  await press(tab, "alt+a", "Right");
  await look(tab, "Classic");
  await scroll(tab, 0);
  await tab.page.mouse.move(400, 300);
});

// For the page itself (web/page/looks.js), which shows them at half their size. Not made smaller, as the dots of
// Classic would be a blur and the letter would not be as large in both: in Dutch the menus take two rows.
for (const name of ["Modern", "Classic"]) {
  picture(`look-${name.toLowerCase()}`, { menus: true, width: WIDTH, height: 504, scale: 1, folder: "../../web/page" }, async (tab, texts) => {
    await letter(tab, texts);
    await look(tab, name);
    await select(tab, 0, 2);
    await scroll(tab, 0);
    await tab.page.mouse.move(400, 300);
  });
}

picture("invisibles", { height: 300 }, async (tab, texts) => {
  await tab.fill(texts.seeds);
  await menu(tab, "View", "Show Invisibles");
  await scroll(tab, 0);
  return below(tab, { x: 56, y: 139, width: 560, height: 90 });
});

picture("styles-of-letters", { height: 420 }, async (tab, texts) => {
  const looks = [[1, "Bold"], [2, "Italic"], [4, "Outline"], [5, "Shadow"], [6, "Condense"], [7, "Extend"], [8, "Strike Thru"], [19 + 1, "Single"],
    [19 + 2, "Double"], [19 + 3, "Thick"], [19 + 6, "Dashed"], [19 + 7, "Dotted"]];
  await font(tab, "New York");
  await call(tab, "size", 18);
  for (const [k, [item, name]] of looks.entries()) {
    await call(tab, "style", item);
    await tab.fill(await said(tab, name));
    await call(tab, "style", item);
    if (k % 4 < 3) await tab.fill("   ");
    else await press(tab, "Return");
  }
  const [low, two, high, raised, last] = texts.lowAndHigh;
  await tab.fill(low);
  await call(tab, "size", 12);
  await call(tab, "style", 10);
  await tab.fill(two);
  await call(tab, "style", 11);
  await call(tab, "size", 18);
  await tab.fill(high);
  await call(tab, "size", 12);
  await call(tab, "style", 9);
  await tab.fill(raised);
  await call(tab, "style", 11);
  await call(tab, "size", 18);
  await tab.fill(last);
  await scroll(tab, 0);
  await tab.page.mouse.move(5, 5);
  return below(tab, { x: 60, y: 144, width: 560, height: 120 });
});

picture("ruler", { menus: true, height: 300 }, async (tab) => {
  await tab.fill("Alpha");
  await press(tab, "alt+shift+j");
  return { height: 108 };
});

picture("tabs", { menus: true, height: 420 }, async (tab, texts) => {
  const { page } = tab;
  await font(tab, "New York");
  const [[first, itsPrice], ...others] = texts.dishes;
  await tab.fill(first);
  // Without the tabs of a new document, and with one for the prices.
  const middle = async (what) => { const b = await what.boundingBox(); return [b.x + b.width / 2, b.y + b.height / 2]; };
  const left = await said(tab, "Left tab");
  for (let n = 0; n < 3; n++) {
    const at = await middle(page.locator("#ruler .handle").filter({ hasText: left }).locator("rect").first());
    await tab.drag(at, [at[0], at[1] + 150]);
  }
  const from = await middle(page.locator("#ruler .well").nth(3));
  await tab.drag(from, [(page.viewportSize().width - 612) / 2 + 432, from[1] + 38]);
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
  await priced(itsPrice);
  for (const [dish, price] of others) {
    await tab.press("Enter");
    await tab.type(dish);
    await priced(price);
  }
  await scroll(tab, 0);
  return { y: 34, height: 228 };
});

picture("style", { height: 520 }, async (tab, texts) => {
  await tab.fill(texts.report);
  await select(tab, 0, 0);
  await font(tab, "Helvetica");
  await call(tab, "size", 18);
  await call(tab, "style", 1);
  await call(tab, "paragraph_style", 0);
  await tab.page.locator("#styles").waitFor();
  await tab.page.locator("#styles input").first().fill(texts.heading);
  return round(tab, "#styles", 1);
});

picture("table", { menus: true, height: 460 }, async (tab, texts) => {
  await menu(tab, "Format", "Insert Table…");
  const second = await said(tab, "Format 2");
  await tab.dialog.locator(`[aria-label='${second}'], [title='${second}']`).first().click();
  for (const name of ["Columns", "Rows"]) await tab.field(await said(tab, name)).fill("4");
  await tab.answer("OK");
  for (const [n, cell] of texts.cells.entries()) {
    if (n) await tab.press("Tab");
    if (cell) await tab.type(cell);
  }
  await tab.press("ArrowUp", "ArrowUp");
  await scroll(tab, 0);
  return { y: 34, height: 428 };
});

picture("header", { height: 420 }, async (tab, texts) => {
  await tab.fill(texts.report);
  await press(tab, "alt+a", "Left");
  await press(tab, "alt+shift+h");
  await press(tab, "alt+a");
  const [title, page] = texts.paper;
  await tab.fill(title);
  await call(tab, "style", 0);
  await tab.type(page);
  await menu(tab, "Format", "Insert Page #");
  return below(tab, { x: 13, y: 74, width: 632, height: 95 });
});

picture("note", { height: 440 }, async (tab, texts) => {
  await tab.fill(`${"\n".repeat(32)}${texts.noted}`);
  await press(tab, "alt+shift+n");
  await tab.fill(texts.note);
  await press(tab, "alt+d");
  await tab.fill(texts.afterNote);
  await scroll(tab, 1000);
  const [{ y, height }] = (await tab.view()).pages;
  await scroll(tab, y + height - 300);
  return below(tab, { x: 20, y: 73, width: 632, height: 290 });
});

picture("picture", { height: 460 }, async (tab, texts) => {
  await tab.fill(texts.boat);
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
  return below(tab, { x: 56, y: 139, width: 560, height: 230 });
});

picture("page-setup", { height: 640 }, async (tab) => {
  await menu(tab, "File", "Page Setup…");
  await tab.dialog.waitFor();
  return round(tab, "#dialog", 0);
});

picture("preferences", { height: 640 }, async (tab) => {
  await menu(tab, "File", "WriteThen Preferences…");
  await tab.dialog.waitFor();
  return round(tab, "#dialog", 0);
});

picture("find", { menus: true, height: 420 }, async (tab, texts) => {
  await tab.fill(texts.report);
  await press(tab, "alt+a", "Left");
  await menu(tab, "Edit", "Find/Replace…");
  const { right, other } = texts.snails;
  for (const [label, text] of [["Find text", right], ["Replace with", other]]) {
    await tab.page.getByLabel(await said(tab, label), { exact: false }).first().fill(text);
  }
  await button(tab, "#find", "Find");
  await scroll(tab, 60);
});

picture("spelling", { menus: true, height: 420 }, async (tab, texts) => {
  const { report, snails } = texts;
  await tab.fill(report.replace(snails.right, snails.wrong));
  await press(tab, "alt+a", "Left");
  await menu(tab, "Edit", "Check Spelling…");
  await tab.page.locator("#spelling .guesses button").first().waitFor();
  await scroll(tab, 60);
});

picture("merge", { menus: true, height: 420 }, async (tab, texts) => {
  const [first, ...others] = texts.merged;
  await tab.fill(first);
  await menu(tab, "File", "Merge Helper");
  await tab.choose("#dialog input[type=file]", texts.list, texts.people);
  await tab.answer(await said(tab, "Open"));
  await tab.page.locator("#merge").waitFor();
  await press(tab, "alt+Right");
  const names = tab.page.locator("#merge").getByLabel(await said(tab, "Insert Fieldname"), { exact: true });
  for (const [n, text] of others.entries()) await (n % 2 ? tab.fill(text) : names.selectOption(text));
  await scroll(tab, 60);
});

picture("preview", { height: 420 }, async (tab, texts) => {
  for (let page = 1; page <= 6; page++) {
    if (page > 1) await press(tab, "alt+shift+b");
    await font(tab, "Times");
    await call(tab, "size", 24);
    await tab.fill(`${texts.chapter} ${page}`);
    await call(tab, "size", 12);
    await tab.fill(`\n\n${`${texts.chapters.repeat(5)}\n\n`.repeat([5, 7, 4, 6, 2, 5][page - 1])}`);
  }
  await press(tab, "alt+a", "Left");
  await menu(tab, "File", "Print Preview");
  await tab.page.locator(`.panel button[title="${await said(tab, "Many Pages")}"]`).click();
  await tab.page.mouse.move(5, 5);
});

for (const [language, { folder }] of Object.entries(TEXTS)) {
  pageTest(`the table of keys, ${language}`, async (tab) => {
    const table = await keysTable(tab, language);
    const file = here(`${folder}keys.html`);
    const page = await readFile(file, "utf8");
    await writeFile(file, page.replace(/(<!-- keys.*-->\n)[^]*(<!-- end of keys -->)/, (_, start, end) => `${start}${table}\n${end}`));
  }, { skip: !chosen(folder, "keys") });
}

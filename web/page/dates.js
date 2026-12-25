// The forms of a date in a letter, for Insert Date/Time… in Modern (docs/deviations.md).

import { keep, kept } from "./host.js";
import { region } from "./region.js";
import { locale } from "./words.js";

const KEPT = "writethen.date-form";

/** Tells the core what time it is, for its markers. The time that it was told. */
export function setClock(session) {
  const now = new Date();
  session.call("set_clock", now.getFullYear(), now.getMonth() + 1, now.getDate(), now.getHours(), now.getMinutes());
  return now;
}

/** For Intl: the language that WriteThen speaks as it is written here, for `words`, and one for a date in `numbers`. As
    many read English who live elsewhere, that is then the region's own: 24-12-2026 in the Netherlands. */
function locales() {
  const here = region();
  const words = new Intl.Locale(locale(), { region: here || "150" });
  return { words, numbers: here && words.language === "en" ? new Intl.Locale(`und-${here}`).maximize() : words };
}

/** The forms as text and those of a marker, each with its name and what it makes of now. The one that was `chosen` last
    is the first of its kind. */
export function dateForms(session) {
  const now = setClock(session);
  const { words, numbers } = locales();
  const form = (locale, options) => new Intl.DateTimeFormat(locale, options).format(now);
  const forms = [
    { name: "long", text: form(words, { dateStyle: "long" }) },
    { name: "weekday", text: form(words, { dateStyle: "full" }) },
    { name: "numbers", text: form(numbers, { day: "numeric", month: "numeric", year: "numeric" }) },
    { name: "time", text: form(words, { timeStyle: "short" }) },
  ];
  // What a marker shows, in the one form that WriteNow has for it.
  const markers = [["marker-date", 0], ["marker-time", 1]].map(([name, time]) => ({ name, text: session.text("date_text", time) }));
  // An older WriteThen may have kept one that is not here.
  const last = [...forms, ...markers].find(({ name }) => name === kept(KEPT)) ?? forms[0];
  last.chosen = true;
  return [forms, markers].map((group) => [...group.filter((form) => form === last), ...group.filter((form) => form !== last)]);
}

/** Puts one of them in the text, and keeps which it was. */
export function insertDate(session, { name, text }) {
  if (name.startsWith("marker")) {
    session.call("insert", 4);
    for (const action of [name === "marker-date" ? 1 : 2, 4, 5]) session.call("date_time", action);
  } else session.say("insert_dated", text);
  keep(KEPT, name);
}


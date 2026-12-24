// MacWrite documents made here (spec/macwrite.md).

const words = (...numbers) => Buffer.from(numbers.flatMap((n) => [n >> 8 & 255, n & 255]));

/** Its margins, in eightieths of an inch from an inch from the paper's edge. */
export const ruler = (left = 10, right = 480) => [0, words(left, right, 0, 0, left, ...Array(12).fill(0))];

/** Runs of a text, a size, a style (1 bold, 2 italic) and a font (3 Geneva, 20 Times). */
export function text(...runs) {
  const letters = Buffer.from(runs.map((run) => run[0]).join(""), "latin1");
  let at = 0;
  const formats = runs.map(([s, size = 12, style = 0, font = 3]) => {
    at += s.length;
    return words(at - s.length, size << 8 | style, font);
  });
  return [16, Buffer.concat([words(letters.length), letters, Buffer.alloc(letters.length % 2), words(6 * runs.length), ...formats])];
}

/** A document with this main text and header, and the page number's icon so far across the header. */
export function macwrite(main, header = [ruler(), text([""])], icon = null) {
  const footer = [ruler(), text([""])];
  const parts = [Buffer.concat([
    words(6, main.length, header.length, footer.length, 0, 255, 0xff00, 0, 1), Buffer.alloc(22),
    words(3, 0, 72, 80, 0, 0, 752, 640, -36, -20, 756, 660), Buffer.alloc(96 + 3 * 46),
  ])];
  let length = parts[0].length;
  const add = (part) => {
    parts.push(part);
    length += part.length;
    return length - part.length;
  };
  for (const [at, paragraphs] of [[160, footer], [206, header], [252, main]]) {
    const entries = paragraphs.map(([height, body], k) => words(height, 16 * k, 0, 0, 0, add(body), body.length, 0));
    parts[0].set(words(0, add(Buffer.concat(entries))), at + 12);
    parts[0].set(words(at === 206 && icon !== null ? 0 : -14, icon ?? 0, -14, 0, -14, 0), at + 24);
    parts[0][at + 41] = 255;
  }
  return Buffer.concat(parts);
}

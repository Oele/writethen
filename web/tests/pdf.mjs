// What is in a PDF file that Chromium has made.

import { inflateSync } from "node:zlib";

/** Where a PDF of one page puts texts, in points from the upper left corner of the paper, and how large its letters are. */
export function texts(pdf) {
  const [, , , height] = /\/MediaBox\s*\[([^\]]*)\]/.exec(pdf.toString("latin1"))[1].trim().split(/\s+/).map(Number);
  const found = [];
  for (let from = 0; (from = pdf.indexOf("stream\n", from)) >= 0; from = pdf.indexOf("endstream", from) + 9) {
    let content = pdf.subarray(from + 7, pdf.indexOf("endstream", from));
    try { content = inflateSync(content); } catch { continue; }
    if (!content.includes(" Tf")) continue;
    const times = ([a, b, c, d, e, f], [A, B, C, D, E, F]) =>
      [a * A + b * C, a * B + b * D, c * A + d * C, c * B + d * D, e * A + f * C + E, e * B + f * D + F];
    let [matrix, size, numbers] = [[1, 0, 0, 1, 0, 0], 0, []];
    const kept = [];
    for (const word of content.toString("latin1").split(/\s+/)) {
      if (!Number.isNaN(+word)) { numbers.push(+word); continue; }
      if (word === "q") kept.push(matrix);
      if (word === "Q") matrix = kept.pop();
      if (word === "cm") matrix = times(numbers, matrix);
      if (word === "Tf") size = numbers.at(-1);
      if (word === "Tm") {
        const [across, , , , x, y] = times(numbers, matrix);
        found.push({ x, y: height - y, size: size * across });
      }
      numbers = [];
    }
  }
  return found;
}

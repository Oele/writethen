// WriteThen Preferences… ▸ Look & Feel: Modern, or Classic, in the manner of Mac programs of around
// 1990. The page's part is in classic.css, under the attribute data-appearance of the root, which
// first.js sets before anything is painted. What the canvases ask is here. A document's page is
// the same in both, but for what is selected.

const MODERN = {
  selection: "#b3d0f7", pictures: "rgb(120 170 240 / 45%)", marker: "#2456a6",
  bar: "#dcdcd7", ink: "#1c1c1a", font: "12px system-ui, sans-serif", margin: 20,
};
/** The selection is inverted, and a line runs round the paper, which begins at the window's top. */
const CLASSIC = { margin: 0, edge: "#000", marker: "#000", bar: "#fff", ink: "#000", font: '16px "WriteThen Classic", sans-serif' };
const root = document.documentElement;

export const look = () => (root.dataset.appearance === "classic" ? CLASSIC : MODERN);

export function showAppearance(classic) {
  if (classic) root.dataset.appearance = "classic";
  else delete root.dataset.appearance;
}

/** A dot of Classic's patterns is a whole number of the screen's dots, however far the page is zoomed. */
function fitDots() {
  const ratio = window.devicePixelRatio || 1;
  root.style.setProperty("--dot", `${Math.max(1, Math.round(ratio)) / ratio}px`);
  matchMedia(`(resolution: ${ratio}dppx)`).addEventListener("change", fitDots, { once: true });
}
fitDots();

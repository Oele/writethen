// Edit ▸ Show Clipboard (spec/dialogs.md): a small window with what was copied last.

import { drawView, pagesShown, viewSize } from "./draw.js";

/** `read` gives what Paste would put in, as a session of its own, or null; it gets what `refresh`
    was told is there, if anything. */
export function buildClipboard(panel, read, focusText) {
  panel.innerHTML = `<h2>Clipboard</h2><button class="close" title="Close">×</button>
    <div class="clip" tabindex="0"><div><canvas role="img"></canvas></div></div>`;
  const [scroller, space, canvas] = [".clip", ".clip > div", "canvas"].map((s) => panel.querySelector(s));
  let clip = null;
  let view = null;
  let shown; // the pages that `view` has the lines of

  /** Asks the clip for what the panel shows of it. */
  const look = () => {
    clip.call("set_window_height", scroller.clientHeight);
    clip.call("set_scroll", scroller.scrollTop);
    view = clip.json("view_json");
    shown = pagesShown(view, scroller.scrollTop, scroller.clientHeight);
  };
  const draw = () => {
    canvas.hidden = !view;
    if (view && pagesShown(view, scroller.scrollTop, scroller.clientHeight) !== shown) look();
    if (view) drawView(canvas, view, { top: scroller.scrollTop, width: space.clientWidth, height: scroller.clientHeight }, false, (id) => clip.picture(id));
  };
  async function refresh(known) {
    if (panel.hidden) return;
    const next = await read(known);
    clip?.close();
    clip = next;
    view = null;
    scroller.scrollTo(0, 0);
    if (clip) look();
    canvas.ariaLabel = clip ? clip.json("reading_json").text : "";
    const { width, height, band } = view ? viewSize(view) : { width: 1, height: 1, band: 0 };
    space.style.width = `${width}px`;
    space.style.height = `${height + band}px`;
    // The margins are less interesting than the text.
    const left = Math.min(...(view?.lines ?? []).flatMap((l) => l.pieces.slice(0, 1).map((p) => p.x)));
    scroller.scrollTo(Math.max(Number.isFinite(left) ? left - 14 : 0, 0), Math.max((view?.lines[0]?.top ?? 0) - 4, 0));
    draw();
  }
  function toggle() {
    panel.hidden = !panel.hidden;
    if (panel.hidden) focusText();
    return refresh();
  }
  scroller.addEventListener("scroll", draw);
  new ResizeObserver(draw).observe(scroller);
  panel.querySelector(".close").addEventListener("click", toggle);
  panel.addEventListener("keydown", (e) => e.key === "Escape" && toggle());
  return { toggle, refresh, get view() { return view; } };
}

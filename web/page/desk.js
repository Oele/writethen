// Where the pages lie on the desk and how large they show: in Modern with grey above the first and below the last
// (appearance.js), and as large as View ▸ Zoom says. The core knows nothing of that. It counts in points from the
// top of the first page, and its window is lower than the desk by the grey, so that what it keeps in the window
// shows, also while the grey does. So lines, pages and paper are the same at every zoom.

import { look } from "./appearance.js";
import { pagesShown, viewSize } from "./draw.js";
import { keep, kept } from "./host.js";

const KEPT = "writethen.zoom";
/** In the menu, in hundredths; and how far a hand gets with the wheel, and Fit Width in a narrow window. */
export const ZOOMS = [50, 75, 100, 125, 150, 200, 300, 400];
const [LEAST, FIT_LEAST, MOST] = [50, 25, 400];
const within = (n, least, most) => Math.min(Math.max(n, least), most);
/** How far down its first page WriteNow's window opens at most, just above the text (spec/screen.md). */
const OPENS = 85;

/** `desk` scrolls, `space` in it is as large as all there is, `session` gives the session. */
export function buildDesk(desk, space, session) {
  let margin = 0;
  let view;
  let has; // the pages that `view` has the lines of
  let scrolled = 0; // how far the core knows the window to be scrolled
  let zoom = 1;
  let chosen = 100; // or "fit", as it is kept
  try { chosen = known(JSON.parse(kept(KEPT))) ?? chosen; } catch { /* as large as on paper */ }
  let isOpening = true; // until the document has been shown from the top of its page, or was scrolled away from there

  const height = () => desk.clientHeight / zoom;
  const windowIs = (height) => session().call("set_window_height", Math.max(height, 0));
  const reached = () => pagesShown(view, scrolled, height());
  /** Where the desk is scrolled to when the core's window is at `y`. */
  const down = (y) => (y ? y * zoom + margin : 0);

  /** What the core shows from where it is scrolled, as far down as the desk may show. */
  function read() {
    windowIs(height());
    view = session().json("view_json");
    windowIs(height() - margin / zoom);
    scrolled = view.scroll;
    has = reached();
    return view;
  }
  /** Tells the core where the desk is. That the browser puts it on whole pixels is no news. */
  function tell() {
    if (Math.abs(desk.scrollTop - down(scrolled)) < 1) return;
    scrolled = Math.max((desk.scrollTop - margin) / zoom, 0);
    session().call("set_scroll", scrolled);
  }
  /** The view after the desk was scrolled. */
  function scroll() {
    tell();
    return reached() === has ? view : read();
  }
  /** Makes the room for the pages, and says whether they lie otherwise than before. */
  function lay() {
    const before = [margin, zoom];
    margin = look().margin;
    const { width, height, band } = viewSize(view);
    desk.classList.toggle("fit", chosen === "fit");
    if (chosen === "fit") {
      // Grey beside the page as above it, but on a small screen, where the page needs the room.
      const beside = Math.min(margin, desk.clientWidth / 40);
      zoom = within((desk.clientWidth - 2 * beside) / width, FIT_LEAST / 100, MOST / 100);
    } else zoom = chosen / 100;
    space.style.width = `${Math.round(width * zoom)}px`;
    space.style.height = `${Math.round(margin + height * zoom + (margin || band * zoom))}px`;
    // Classic's window is as wide as the paper, but has room for the ruler above a small one, and does not follow
    // a page that follows it.
    document.documentElement.style.setProperty("--paper", `${Math.round(width * (chosen === "fit" ? 1 : Math.max(zoom, 1)))}px`);
    return margin !== before[0] || zoom !== before[1];
  }
  /** In Modern a document that opens at the start of its first page shows that from its top, with the grey, unless
      the insertion point would be out of the window then. */
  function showTop() {
    if (scrolled > OPENS) isOpening = false;
    if (!isOpening || !margin) return;
    const at = view.caret ?? view.highlight.at(-1);
    const end = at ? at.y + at.height : 0;
    if (end > height() - margin / zoom && end <= scrolled + height()) return;
    isOpening = false;
    if (!scrolled) return;
    session().call("set_scroll", 0);
    read();
  }
  const fromScreen = (x, y) => {
    const { left, top } = space.getBoundingClientRect();
    return [(x - left) / zoom, (y - top - margin) / zoom];
  };
  const toScreen = (x, y) => {
    const { left, top } = space.getBoundingClientRect();
    return [left + x * zoom, top + margin + y * zoom];
  };
  return {
    /** Where in the view the desk's upper edge is, above the first page while the grey there shows. */
    get top() { return (desk.scrollTop - margin) / zoom; },
    set top(y) { desk.scrollTop = y * zoom + margin; },
    /** What of the view the desk shows, for `drawView`: at most as wide as that, or a large page would be too much
        for a telephone's canvas. */
    get shown() {
      const width = Math.min(space.clientWidth, desk.clientWidth);
      const left = Math.min(Math.max(desk.scrollLeft, 0), space.clientWidth - width);
      return { left: left / zoom, top: this.top, width, height: desk.clientHeight, zoom };
    },
    /** Where in the view the grey above begins. */
    get start() { return -margin / zoom; },
    get zoom() { return zoom; },
    /** What was chosen: hundredths, or "fit" for as wide as the window. */
    get chosen() { return chosen; },
    /** Shows the pages so large from now on, with the view's place `at` where `x`, `y` is on the screen. */
    zoomTo(next, x, y, at = fromScreen(x, y)) {
      chosen = next === "fit" ? next : within(next, LEAST, MOST);
      lay();
      const [across, along] = toScreen(...at);
      desk.scrollBy(across - x, along - y);
      tell();
      return read();
    },
    keepZoom: () => keep(KEPT, JSON.stringify(chosen)),
    scroll,
    /** The view after something was done: the desk goes where the core has scrolled to. */
    show() {
      const before = scrolled;
      read();
      const moved = lay();
      if (moved) read();
      showTop();
      if (!moved && scrolled === before) return view;
      const to = down(scrolled);
      desk.scrollTop = to;
      // The core's end is further, by as much as is between two pages.
      return desk.scrollTop < to - 1 ? scroll() : view;
    },
    /** Another document has come: from its start, unless the core says otherwise. */
    reset() {
      desk.scrollTop = scrolled = 0;
      isOpening = true;
      windowIs(height() - margin / zoom);
    },
    /** A place on the screen as one in the view, and the other way round. */
    fromScreen,
    toScreen,
  };
}

/** What was kept, if it is one that there is. */
const known = (zoom) => (zoom === "fit" || (Number.isInteger(zoom) && zoom >= LEAST && zoom <= MOST) ? zoom : null);

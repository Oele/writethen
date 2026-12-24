// Where the pages lie on the desk: in Modern with grey above the first and below the last (appearance.js). The
// core knows nothing of that. It counts from the top of the first page, and its window is lower than the desk
// by the grey, so that what it keeps in the window shows, also while the grey does.

import { look } from "./appearance.js";
import { pagesShown, viewSize } from "./draw.js";

/** `desk` scrolls, `space` in it is as large as all there is, `session` gives the session. */
export function buildDesk(desk, space, session) {
  let margin = 0;
  let view;
  let has; // the pages that `view` has the lines of
  let scrolled = 0; // how far the core knows the window to be scrolled
  const windowIs = (height) => session().call("set_window_height", Math.max(height, 0));
  const reached = () => pagesShown(view, scrolled, desk.clientHeight);

  /** What the core shows from where it is scrolled, as far down as the desk may show. */
  function read() {
    windowIs(desk.clientHeight);
    view = session().json("view_json");
    windowIs(desk.clientHeight - margin);
    scrolled = view.scroll;
    has = reached();
    return view;
  }
  /** The view after the desk was scrolled. */
  function scroll() {
    const now = Math.max(desk.scrollTop - margin, 0);
    if (now !== scrolled) session().call("set_scroll", (scrolled = now));
    return reached() === has ? view : read();
  }
  return {
    /** Where in the view the desk's upper edge is, above the first page while the grey there shows. */
    get top() { return desk.scrollTop - margin; },
    set top(y) { desk.scrollTop = y + margin; },
    scroll,
    /** The view after something was done: the desk goes where the core has scrolled to. */
    show() {
      const [before, grey] = [scrolled, margin];
      margin = look().margin;
      read();
      const { width, height, band } = viewSize(view);
      space.style.width = `${width}px`;
      document.documentElement.style.setProperty("--paper", space.style.width);
      space.style.height = `${margin + height + (margin || band)}px`;
      if (scrolled === before && margin === grey) return view;
      const to = scrolled && scrolled + margin;
      desk.scrollTop = to;
      // The core's end is further, by as much as is between two pages.
      return desk.scrollTop < to - 1 ? scroll() : view;
    },
    /** Another document has come: from its start, unless the core says otherwise. */
    reset() {
      desk.scrollTop = scrolled = 0;
      windowIs(desk.clientHeight - margin);
    },
    /** A place on the screen as one in the view, and the other way round. */
    fromScreen(x, y) {
      const { left, top } = space.getBoundingClientRect();
      return [x - left, y - top - margin];
    },
    toScreen(x, y) {
      const { left, top } = space.getBoundingClientRect();
      return [left + x, top + margin + y];
    },
  };
}

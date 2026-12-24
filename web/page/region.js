// Where the computer is: a new document's paper and the ruler's unit go by it (core/src/region.rs).

import { host } from "./host.js";

/** The region's two letters, or "" where nobody can tell. A program knows what the system was set to. A browser only
    has its language, and in one that was never set that is the United States' English the world over: it counts where
    the clock is not somewhere else. */
export function region() {
  if (host) return host.region();
  const { region } = new Intl.Locale(navigator.language).maximize();
  const elsewhere = /^(Africa|Antarctica|Arctic|Asia(?!\/Manila)|Atlantic|Australia|Europe|Indian)\//;
  return region === "US" && elsewhere.test(Intl.DateTimeFormat().resolvedOptions().timeZone) ? "" : region ?? "";
}

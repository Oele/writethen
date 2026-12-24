// Before the first paint: whether there is a program round the page (host.js), and the Classic
// appearance, if that was chosen (appearance.js, preferences.js), with its window where that was (window.js).
if (globalThis.writethenHost) document.documentElement.dataset.host = "";
try {
  const kept = globalThis.writethenHost?.kept ?? localStorage;
  const root = document.documentElement;
  if (JSON.parse(kept["writethen.preferences"]).classic) root.dataset.appearance = "classic";
  const { largest, ...place } = JSON.parse(kept["writethen.window"]);
  for (const name in place) root.style.setProperty(`--window-${name}`, `${place[name]}px`);
  if (largest) root.dataset.largest = "";
} catch { /* Modern, or a window that nobody has moved */ }

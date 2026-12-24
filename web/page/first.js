// Before the first paint: whether there is a program round the page (host.js), and the Classic
// appearance, if that was chosen (appearance.js, preferences.js).
if (globalThis.writethenHost) document.documentElement.dataset.host = "";
try {
  const kept = globalThis.writethenHost?.kept ?? localStorage;
  if (JSON.parse(kept["writethen.preferences"]).classic) document.documentElement.dataset.appearance = "classic";
} catch { /* Modern */ }

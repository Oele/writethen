// Shows keys and commands as the reader's computer has them. The pages have them as on a Mac.
if (!/Mac|iPhone|iPad/.test(navigator.platform)) {
  const HELD = { "⌘": "Ctrl+", "⌥": "Alt+", "⇧": "Shift+" };
  const NAMES = { "⌫": "Backspace", "⌦": "Delete", Return: "Enter" };
  for (const key of document.querySelectorAll("kbd")) {
    const text = key.textContent;
    const held = Object.keys(HELD).filter((sign) => text.includes(sign));
    const last = text.replace(/[⌘⌥⇧]/g, "");
    const signs = held.map((sign) => HELD[sign]).join("");
    key.textContent = key.className === "help" ? "F1" : last ? signs + (NAMES[last] ?? last) : signs.slice(0, -1);
  }
  for (const cell of document.querySelectorAll("[data-elsewhere]")) cell.textContent = cell.dataset.elsewhere;
  for (const part of document.querySelectorAll(".mac, .elsewhere")) part.hidden = !part.hidden;
}

// A window of WriteThen's own has no menu and no buttons round it. These keys do what they do elsewhere.
if (window.writethenHost) {
  const tell = (ask) => fetch(`/host/${encodeURIComponent(JSON.stringify({ ask }))}`, { method: "POST" });
  // What a document's page asks first: the program knows by it that this one has come up too.
  tell("opened");
  addEventListener("keydown", (e) => {
    if (e.altKey && e.key === "ArrowLeft") history.back();
    const ask = e.key === "Escape" ? "close" : e.ctrlKey && { w: "close", q: "quit" }[e.key.toLowerCase()];
    if (!ask) return;
    e.preventDefault();
    tell(ask);
  });
}

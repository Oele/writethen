// Keeps WriteThen working without a network, and up to date with one: each file comes from the
// network if that has it, and else as it came the last time.

const KEPT = "writethen";

self.addEventListener("install", (event) => event.waitUntil(keepAll().then(() => self.skipWaiting())));
self.addEventListener("activate", (event) => event.waitUntil(self.clients.claim()));
self.addEventListener("fetch", (event) => {
  const { method, url } = event.request;
  if (method === "GET" && url.startsWith(self.registration.scope)) event.respondWith(answer(event));
});

/** Every file of the page, also those it has not asked for yet: files.json is written by build.sh. */
async function keepAll() {
  const cache = await caches.open(KEPT);
  const files = await (await fetch("files.json", { cache: "no-cache" })).json();
  await cache.addAll(["./", ...files].map((file) => new Request(file, { cache: "no-cache" })));
}

async function answer(event) {
  const { request } = event;
  // Where the browser can keep nothing, as on a full disk, there is still the network.
  const cache = await caches.open(KEPT).catch(() => null);
  // A folder's address, such as guide/, is that of its index.html.
  const file = request.url.replace(/\/(?=($|[?#]))/, "/index.html");
  const kept = async () => (await cache?.match(request, { ignoreSearch: true })) ?? cache?.match(file, { ignoreSearch: true });
  try {
    // Asks the server whether its own copy is still good, so that no old file meets a new one.
    const fresh = await fetch(request, { cache: "no-cache" });
    // One that is in trouble answers too, with a page that says so.
    if (!fresh.ok) return (await kept()) ?? fresh;
    if (cache) event.waitUntil(cache.put(request, fresh.clone()));
    return fresh;
  } catch {
    return (await kept()) ?? Response.error();
  }
}

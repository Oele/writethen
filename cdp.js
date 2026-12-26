// cdp.js JS…: says what each gives in the first page of the program.
(async () => { const list = await (await fetch('http://127.0.0.1:9222/json')).json(); const pages = list.filter(p => p.type === 'page'); const want = process.env.PAGE; const page = (want && pages.find(p => p.title.includes(want))) || pages[0];
  console.log(pages.map(p => p.title).join(' | ')); const ws = new WebSocket(page.webSocketDebuggerUrl); await new Promise(r => ws.onopen = r); let n = 0;
  const ask = (method, params) => new Promise(r => { const id = ++n; const h = (e) => { const d = JSON.parse(e.data); if (d.id === id) { ws.removeEventListener('message', h); r(d.result ?? d); } }; ws.addEventListener('message', h); ws.send(JSON.stringify({ id, method, params })); });
  for (const js of process.argv.slice(2)) { const r = await ask('Runtime.evaluate', { expression: js, awaitPromise: true, returnByValue: true }); console.log(JSON.stringify(r.result?.value ?? r)); }
  ws.close(); })();

// Steps that go on whatever happens in one of them, with what the page heard meanwhile.
export function stepper({ there, state, picture }) {
  let wrong = 0;
  const step = async (name, body) => {
    const start = Date.now();
    await there(() => heard.splice(0)).catch(() => {});
    let said;
    try {
      said = await body();
      console.log(`== ${name}${said === undefined ? "" : `: ${typeof said === "string" ? said : JSON.stringify(said)}`} (${Date.now() - start} ms)`);
    } catch (error) {
      wrong++;
      console.log(`WRONG ${name}: ${error.message.slice(0, 1500)}`);
    }
    picture?.(name);
    try { console.log(`   ${JSON.stringify(await there(state))}`); } catch (error) { console.log(`   ${error.message}`); }
    try { console.log(`   heard ${(await there(() => heard.splice(0).slice(-70).map((h) => h.join(" ")))).join(" | ")}`); } catch { /* it said so */ }
  };
  return { step, ended: () => console.log(`${wrong} steps did not come to their end`) };
}

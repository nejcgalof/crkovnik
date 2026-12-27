// Pripravi igralca, ki je bil včeraj v skupini z zmagovalko, in izpiše njegovo
// kodo za obnovitev. Strežnik mora teči s TEST_CLOCK=1.
const base = "http://localhost:8787/v1";
const yesterday = new Date(Date.now() - 86400000).toLocaleDateString("sv-SE", { timeZone: "Europe/Ljubljana" });
async function call(method, path, body, token) {
  const r = await fetch(base + path, {
    method,
    headers: {
      "content-type": "application/json",
      "x-test-now": `${yesterday}T11:00:00Z`,
      ...(token && { authorization: `Bearer ${token}` }),
    },
    body: body && JSON.stringify(body),
  });
  if (!r.ok) throw new Error(`${method} ${path}: ${r.status} ${await r.text()}`);
  return r.json();
}
const ana = await call("POST", "/players", { nickname: "Ana" });
const me = await call("POST", "/players", { nickname: "Preizkus" });
const group = await call("POST", "/groups", { name: "Druzba" }, ana.token);
await call("POST", "/groups/join", { invite_code: group.invite_code }, me.token);
await call("GET", "/today", undefined, ana.token);
const { execFileSync } = await import("node:child_process");
const rows = JSON.parse(
  execFileSync("npx", ["wrangler", "d1", "execute", "crkovnik", "--local", "--json", "--command",
    `SELECT word FROM daily_words WHERE date = '${yesterday}'`], { encoding: "utf8" }),
);
const word = rows[0].results[0].word;
await call("POST", "/today/guesses", { date: yesterday, word }, ana.token);
console.log(me.recovery_code);

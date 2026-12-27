// Pripravi igralca, ki je bil včeraj v skupini z zmagovalko in je danes že
// odigral, ter izpiše njegovo
// kodo za obnovitev. Strežnik mora teči s TEST_CLOCK=1.
const base = "http://localhost:8787/v1";
const date = (daysAgo) =>
  new Date(Date.now() - daysAgo * 86400000).toLocaleDateString("sv-SE", { timeZone: "Europe/Ljubljana" });
const yesterday = date(1);
async function call(method, path, body, token, at = yesterday) {
  const r = await fetch(base + path, {
    method,
    headers: {
      "content-type": "application/json",
      "x-test-now": `${at}T11:00:00Z`,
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
const { execFileSync } = await import("node:child_process");
async function solve(player, day) {
  await call("GET", "/today", undefined, player.token, day);
  const rows = JSON.parse(
    execFileSync("npx", ["wrangler", "d1", "execute", "crkovnik", "--local", "--json", "--command",
      `SELECT word FROM daily_words WHERE date = '${day}'`], { encoding: "utf8" }),
  );
  const { word } = rows[0].results[0];
  await call("POST", "/today/guesses", { date: day, word }, player.token, day);
}
await solve(ana, yesterday);
await solve(me, date(0)); // da je v aplikaciji na voljo deljenje rezultata
console.log(me.recovery_code);

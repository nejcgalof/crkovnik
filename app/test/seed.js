// Pripravi igralca, ki je bil včeraj v skupini z zmagovalko in je danes že
// odigral, čaka pa ga vabilo v drugo skupino. Izpiše kodo tretje
// skupine za povezavo, žeton zmagovalke in njeno četrto skupino za vabilo med
// preizkusom ter vzdevek igralca, ki ima geslo »geslo-123«. Vzdevki so enolični, zato ponovni
// poskus poda pripono. Strežnik mora teči s TEST_CLOCK=1.
const suffix = process.argv[2] ?? "";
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
  return r.status === 204 ? null : r.json();
}
// Ključ gesla »geslo-123«; isti par preverja crates/ui/src/password.rs.
const password = {
  salt: "00112233445566778899aabbccddeeff",
  key: "4e8d25aea63f1eb87656510c595b6d9a1b6def466e36c0caf215c11ec8803ec0",
};
const register = (nickname) => call("POST", "/players", { nickname: nickname + suffix, password });
const ana = await register("Ana");
const me = await register("Preizkus");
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
const [waiting, linked, later] = await Promise.all(
  ["Sodelavci", "Plezalci", "Kolesarji"].map((name) => call("POST", "/groups", { name }, ana.token)),
);
await call("POST", `/groups/${waiting.id}/invites`, { nickname: me.player.nickname }, ana.token);
console.log(linked.invite_code, ana.token, later.id, me.player.nickname);

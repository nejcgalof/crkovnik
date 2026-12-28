// Preizkus celotnega strežnika: pravi Workers runtime in prava baza D1, oba
// lokalno. Teden igramo s premaknjeno uro (glava x-test-now).
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { after, before, test } from "node:test";

const PORT = 8799;
const BASE = `http://127.0.0.1:${PORT}`;
const root = join(import.meta.dirname, "..");
const wrangler = join(root, "node_modules/wrangler/bin/wrangler.js");
const state = mkdtempSync(join(tmpdir(), "crkovnik-"));
const env = { ...process.env, CI: "1", WRANGLER_SEND_METRICS: "false" };
let server;
let log = "";

before(async () => {
  const persist = ["--persist-to", state];
  execFileSync(
    process.execPath,
    [wrangler, "d1", "migrations", "apply", "crkovnik", "--local", ...persist],
    { cwd: root, env },
  );
  server = spawn(
    process.execPath,
    [wrangler, "dev", "--port", PORT, "--var", "TEST_CLOCK:1", "--test-scheduled", ...persist],
    { cwd: root, env, detached: true },
  );
  for (const stream of [server.stdout, server.stderr]) stream.on("data", (d) => (log += d));
  for (let i = 0; i < 600; i++) {
    if (await fetch(`${BASE}/v1/health`).then((r) => r.ok, () => false)) return;
    if (server.exitCode !== null) break;
    await new Promise((r) => setTimeout(r, 500));
  }
  throw new Error(`strežnik se ni zagnal:\n${log}`);
});

after(() => {
  if (server?.exitCode === null) process.kill(-server.pid);
  rmSync(state, { recursive: true, force: true });
});

const noon = (date) => `${date}T11:00:00Z`;

async function call(method, path, { as, at, body } = {}) {
  const response = await fetch(BASE + path, {
    method,
    headers: {
      ...(body && { "content-type": "application/json" }),
      ...(as && { authorization: `Bearer ${as.token}` }),
      ...(at && { "x-test-now": at.includes("T") ? at : noon(at) }),
    },
    body: body && JSON.stringify(body),
  });
  const text = await response.text();
  return { status: response.status, body: text ? JSON.parse(text) : null };
}

async function ok(...args) {
  const r = await call(...args);
  assert.ok(r.status < 300, `${args[0]} ${args[1]}: ${r.status} ${JSON.stringify(r.body)}\n${log}`);
  return r.body;
}

async function fails(status, code, ...args) {
  const r = await call(...args);
  assert.deepEqual([r.status, r.body.code], [status, code], JSON.stringify(r.body));
  assert.ok(r.body.message.length > 5);
}

/** Telefon pošlje sol in ključ; za strežnik je vseeno, kako sta nastala. */
const secret = (digit) => ({ salt: digit.repeat(32), key: digit.repeat(64) });

const register = async (nickname, password = secret("a")) => {
  const c = await ok("POST", "/v1/players", { body: { nickname, password } });
  return { ...c.player, token: c.token };
};

/** Rešitev prebere neposredno iz lokalne baze; prek API-ja je ni mogoče dobiti. */
function answerOn(date) {
  const dir = join(state, "v3/d1/miniflare-D1DatabaseObject");
  for (const file of readdirSync(dir).filter((f) => f.endsWith(".sqlite"))) {
    const db = new DatabaseSync(join(dir, file), { readOnly: true });
    try {
      return db.prepare("SELECT word FROM daily_words WHERE date = ?").get(date).word;
    } catch {
      // Baza z metapodatki nima te tabele.
    } finally {
      db.close();
    }
  }
  throw new Error(`ni besede za ${date}`);
}

const words = (length) =>
  readFileSync(join(root, `data/resitve-${length}.txt`), "utf8").trim().split("\n");

/** Odigra dan; `attempts` = 7 pomeni, da igralec besede ne ugane. */
async function play(as, date, attempts) {
  const { length } = await ok("GET", "/v1/today", { as, at: date });
  const answer = answerOn(date);
  const misses = words(length).filter((w) => w !== answer).slice(0, Math.min(attempts - 1, 6));
  let game;
  for (const word of attempts <= 6 ? [...misses, answer] : misses) {
    game = await ok("POST", "/v1/today/guesses", { as, at: date, body: { date, word } });
  }
  return game;
}

test("prijava, preimenovanje, geslo in izbris računa", async () => {
  await fails(422, "invalid_name", "POST", "/v1/players", {
    body: { nickname: " a ", password: secret("a") },
  });
  for (const password of [{ salt: "", key: "" }, { salt: "z".repeat(32), key: "z".repeat(64) }]) {
    await fails(422, "invalid_password", "POST", "/v1/players", {
      body: { nickname: "Brez gesla", password },
    });
  }
  await fails(401, "unauthorized", "GET", "/v1/me");
  await fails(401, "unauthorized", "GET", "/v1/me", { as: { token: "neveljaven" } });

  const p = await register("  Žiga   Č ");
  assert.equal(p.nickname, "Žiga Č");
  await ok("PATCH", "/v1/me", { as: p, body: { nickname: "Špela" } });
  assert.equal((await ok("GET", "/v1/me", { as: p })).nickname, "Špela");

  // Prijava na novem telefonu odjavi starega.
  const login = (digit, nickname = "spela") =>
    ["POST", "/v1/login", { body: { nickname, key: secret(digit).key } }];
  await fails(422, "unknown_player", "POST", "/v1/login/salt", { body: { nickname: "Nikogaršnji" } });
  const { salt } = await ok("POST", "/v1/login/salt", { body: { nickname: "ŠPELA" } });
  assert.equal(salt, secret("a").salt);
  await fails(422, "wrong_password", ...login("b"));
  await ok("GET", "/v1/me", { as: p });
  const phone = await ok(...login("a"));
  assert.equal(phone.player.id, p.id);
  await fails(401, "unauthorized", "GET", "/v1/me", { as: p });

  await ok("PUT", "/v1/me/password", { as: phone, body: secret("c") });
  await ok("GET", "/v1/me", { as: phone });
  await fails(422, "wrong_password", ...login("a"));
  const changed = await ok(...login("c"));

  await ok("DELETE", "/v1/me", { as: changed });
  await fails(401, "unauthorized", "GET", "/v1/me", { as: changed });
});

test("po petih napačnih geslih se prijava ustavi", async () => {
  const p = await register("Tarča");
  const login = (digit) => call("POST", "/v1/login", {
    body: { nickname: "Tarča", key: secret(digit).key },
  });
  // Uspešna prijava štetje začne znova.
  for (let i = 0; i < 4; i++) assert.equal((await login("b")).status, 422);
  const phone = (await login("a")).body;
  assert.equal(phone.player.id, p.id);

  // Tudi hkratni poskusi ne smejo prek omejitve.
  const replies = await Promise.all(Array.from({ length: 12 }, () => login("b")));
  assert.equal(replies.filter((r) => r.status === 422).length, 5);
  assert.equal(replies.filter((r) => r.status === 429).length, 7);
  assert.equal((await login("a")).body.code, "too_many_attempts");
  // Prijavljenega telefona to ne moti; novo geslo zaporo odpravi.
  await ok("PUT", "/v1/me/password", { as: phone, body: secret("c") });
  assert.equal((await login("c")).status, 200);
});

test("aplikacija sme klicati vse metode", async () => {
  const r = await fetch(`${BASE}/v1/me/password`, {
    method: "OPTIONS",
    headers: { origin: "http://tauri.localhost", "access-control-request-method": "PUT" },
  });
  assert.match(r.headers.get("access-control-allow-methods"), /PUT/);
});

test("vsi dobijo isto besedo, napačni vnosi ne porabijo poskusa", async () => {
  const date = "2026-11-02"; // ponedeljek, 5 črk
  const [a, b] = [await register("Andreja"), await register("Borut")];
  const start = await ok("GET", "/v1/today", { as: a, at: date });
  assert.deepEqual(start, {
    date, length: 5, max_attempts: 6, status: "waiting", guesses: [], points: null, answer: null,
  });
  const answer = answerOn(date);
  const [miss] = words(5).filter((w) => w !== answer);

  const guess = (word, extra = {}) =>
    ["POST", "/v1/today/guesses", { as: a, at: date, body: { date, word, ...extra } }];
  await fails(422, "invalid_word", ...guess("taxi5"));
  await fails(422, "wrong_length", ...guess("zvezda"));
  await fails(422, "unknown_word", ...guess("žžžžž"));
  await fails(409, "day_changed", ...guess(miss, { date: "2026-11-01" }));

  const first = await ok(...guess(miss.toUpperCase()));
  assert.equal(first.status, "playing");
  assert.equal(first.answer, null);
  assert.equal(first.guesses.length, 1);
  await fails(422, "already_guessed", ...guess(miss));

  const done = await ok(...guess(answer));
  assert.equal(done.status, "solved");
  assert.equal(done.points, 5);
  assert.equal(done.answer, answer);
  assert.deepEqual(done.guesses[1].marks, Array(5).fill("correct"));
  await fails(409, "already_finished", ...guess(miss));
  assert.deepEqual(await ok("GET", "/v1/today", { as: a, at: date }), done);

  assert.equal((await play(b, date, 1)).points, 6);
  const c = await play(await register("Ciril"), date, 7);
  assert.deepEqual([c.status, c.points, c.answer], ["failed", 0, answer]);
});

test("statistika sešteje igre in niz", async () => {
  const p = await register("Statistik");
  const stats = (at) => ok("GET", "/v1/me/stats", { as: p, at });
  const empty = { played: 0, solved: 0, streak: 0, best_streak: 0, by_attempt: [0, 0, 0, 0, 0, 0] };
  assert.deepEqual(await stats("2026-10-05"), empty);
  await play(p, "2026-10-05", 3);
  await play(p, "2026-10-06", 1);
  await play(p, "2026-10-07", 7);
  await play(p, "2026-10-08", 3);
  const expected = { played: 4, solved: 3, streak: 1, best_streak: 2, by_attempt: [1, 0, 2, 0, 0, 0] };
  assert.deepEqual(await stats("2026-10-09"), expected);
  assert.deepEqual(await stats("2026-10-10"), { ...expected, streak: 0 });
});

test("nov dan se začne ob slovenski polnoči", async () => {
  const p = await register("Polona");
  const before = await ok("GET", "/v1/today", { as: p, at: "2026-11-07T22:59:00Z" });
  const after = await ok("GET", "/v1/today", { as: p, at: "2026-11-07T23:01:00Z" });
  assert.deepEqual([before.date, before.length], ["2026-11-07", 6]);
  assert.deepEqual([after.date, after.length], ["2026-11-08", 7]);
});

test("sočasna poskusa ne pokvarita igre", async () => {
  const date = "2026-11-03";
  const p = await register("Hitri");
  await ok("GET", "/v1/today", { as: p, at: date });
  const answer = answerOn(date);
  const misses = words(6).filter((w) => w !== answer).slice(0, 4);
  const replies = await Promise.all(
    misses.map((word) =>
      call("POST", "/v1/today/guesses", { as: p, at: date, body: { date, word } })),
  );
  assert.ok(replies.every((r) => r.status === 200 || r.body.code === "guess_in_progress"));
  const game = await ok("GET", "/v1/today", { as: p, at: date });
  assert.equal(game.guesses.length, replies.filter((r) => r.status === 200).length);
});

test("skupina: dnevni in tedenski zmagovalci", async () => {
  const [ana, bor, cene] = [await register("Ana"), await register("Bor"), await register("Cene")];
  const outsider = await register("Tujec");
  const monday = "2026-11-09";
  const tuesday = "2026-11-10";
  const sunday = "2026-11-15";

  const group = await ok("POST", "/v1/groups", { as: ana, at: monday, body: { name: "Druščina" } });
  assert.match(group.invite_code, /^[A-Z2-9]{6}$/);
  const join = { body: { invite_code: group.invite_code.toLowerCase() } };
  assert.equal((await ok("POST", "/v1/groups/join", { as: bor, at: monday, ...join })).members, 2);
  assert.equal((await ok("POST", "/v1/groups/join", { as: bor, at: tuesday, ...join })).members, 2);
  await fails(422, "wrong_invite", "POST", "/v1/groups/join", {
    as: outsider, body: { invite_code: "ZZZZZZ" },
  });
  await fails(404, "not_found", "GET", `/v1/groups/${group.id}/days/${monday}`, {
    as: outsider, at: monday,
  });

  const day = (date, at, as = ana) => ok("GET", `/v1/groups/${group.id}/days/${date}`, { as, at });
  const week = (date, at) => ok("GET", `/v1/groups/${group.id}/weeks/${date}`, { as: ana, at });
  const names = (players) => players.map((p) => p.nickname);

  // Ponedeljek: Ana in Bor izenačena s 4 točkami. Cene igra, a še ni v skupini.
  await play(ana, monday, 3);
  await play(cene, monday, 1);
  let d = await day(monday, monday);
  assert.equal(d.is_final, false);
  assert.deepEqual(d.winners, []);
  assert.deepEqual(d.entries.map((e) => [e.player.nickname, e.status, e.rank]), [
    ["Ana", "solved", 1], ["Bor", "waiting", null],
  ]);
  assert.equal((await day(monday, monday, bor)).answer, null, "Bor še ne sme videti rešitve");
  await play(bor, monday, 3);
  d = await day(monday, tuesday);
  assert.equal(d.is_final, true);
  assert.deepEqual(names(d.winners), ["Ana", "Bor"]);
  assert.deepEqual(d.entries.map((e) => e.rank), [1, 1]);
  await fails(422, "future_date", "GET", `/v1/groups/${group.id}/days/${sunday}`, {
    as: ana, at: tuesday,
  });

  // Torek: pridruži se Cene, ponedeljkove točke mu ne štejejo.
  await ok("POST", "/v1/groups/join", { as: cene, at: tuesday, ...join });
  await play(ana, tuesday, 7);
  await play(bor, tuesday, 5);
  await play(cene, tuesday, 2);
  let w = await week(tuesday, tuesday);
  assert.deepEqual([w.week_start, w.is_final, w.winners.length], [monday, false, 0]);
  assert.deepEqual(w.entries.map((e) => [e.player.nickname, e.points, e.rank]), [
    ["Bor", 6, 1], ["Cene", 5, 2], ["Ana", 4, 3],
  ]);
  assert.deepEqual(w.entries[2].days, [4, 0, null, null, null, null, null]);

  // Nedelja odloči: Cene 5 + 1 = 6, enako kot Bor. V ponedeljek je teden znan.
  await play(cene, sunday, 6);
  const next = "2026-11-16";
  w = await week(sunday, next);
  assert.equal(w.is_final, true);
  assert.deepEqual(names(w.winners), ["Bor", "Cene"]);
  w = await week(next, next);
  assert.deepEqual(
    Object.fromEntries(w.entries.map((e) => [e.player.nickname, e.weeks_won])),
    { Ana: 0, Bor: 1, Cene: 1 },
    "večkraten ogled ne sme podvojiti zmage",
  );
  // Dan, ko ni igral nihče, nima zmagovalca.
  assert.deepEqual((await day("2026-11-11", next)).winners, []);

  // Jutranje obvestilo: ob ponedeljkih tudi teden, sicer samo dan.
  const announced = (as, at) => ok("GET", "/v1/winners", { as, at });
  assert.deepEqual(await announced(ana, next), {
    date: sunday,
    title: "Znani so zmagovalci",
    lines: ["Bor in Cene osvojita teden (6 točk)", "Cene osvoji dan (1 točka)"],
  });
  assert.deepEqual((await announced(ana, "2026-11-17")).lines, []);
  assert.deepEqual((await announced(outsider, next)).lines, []);

  await ok("DELETE", `/v1/groups/${group.id}/membership`, { as: cene });
  assert.deepEqual(await ok("GET", "/v1/groups", { as: cene }), []);
  assert.equal((await ok("GET", "/v1/groups", { as: ana }))[0].members, 2);
});

test("poteze in odzivi so skriti, dokler igralec ne konča", async () => {
  const [eva, fran, gal] = [await register("Eva"), await register("Fran"), await register("Gal")];
  const outsider = await register("Radovednež");
  const monday = "2026-10-05";
  const tuesday = "2026-10-06";
  const group = await ok("POST", "/v1/groups", { as: eva, at: monday, body: { name: "Poteze" } });
  const join = { body: { invite_code: group.invite_code } };
  await ok("POST", "/v1/groups/join", { as: fran, at: monday, ...join });
  await ok("POST", "/v1/groups/join", { as: gal, at: tuesday, ...join });

  const path = (whose, date = monday) => `/v1/groups/${group.id}/days/${date}/players/${whose.id}`;
  const moves = (as, whose, at = monday) => ["GET", path(whose), { as, at }];
  const react = (as, whose, kind, at = monday) =>
    ["PUT", `${path(whose)}/reaction`, { as, at, body: { kind } }];
  const entry = async (as, whose, at = monday) =>
    (await ok("GET", `/v1/groups/${group.id}/days/${monday}`, { as, at }))
      .entries.find((e) => e.player.id === whose.id);

  await play(eva, monday, 3);
  await fails(409, "still_hidden", ...moves(fran, eva));
  await fails(409, "still_hidden", ...react(fran, eva, "wow"));
  await fails(404, "not_found", ...moves(outsider, eva));
  await fails(409, "still_playing", ...moves(eva, fran));

  // Fran začne, a ne konča: Eva njegovih poskusov še ne vidi, on njenih tudi ne.
  const wrong = words(5).filter((w) => w !== answerOn(monday)).at(-1);
  await ok("POST", "/v1/today/guesses", { as: fran, at: monday, body: { date: monday, word: wrong } });
  await fails(409, "still_playing", ...moves(eva, fran));
  await fails(409, "still_hidden", ...moves(fran, eva));
  await ok("POST", "/v1/today/guesses", {
    as: fran, at: monday, body: { date: monday, word: answerOn(monday) },
  });

  const seen = await ok(...moves(fran, eva));
  assert.equal(seen.length, 3);
  assert.equal(seen[2].word, answerOn(monday));
  assert.ok(seen[2].marks.every((m) => m === "correct"));

  await ok(...react(fran, eva, "wow"));
  await ok(...react(fran, eva, "bravo"));
  const { id, nickname } = fran;
  assert.deepEqual((await entry(eva, eva)).reactions, [{ player: { id, nickname }, kind: "bravo" }]);
  await ok(...react(fran, eva, null));
  assert.deepEqual((await entry(eva, eva)).reactions, []);
  await fails(422, "own_result", ...react(eva, eva, "bravo"));
  const unknown = await fetch(`${BASE}${path(eva)}/reaction`, {
    method: "PUT",
    headers: { "content-type": "application/json", authorization: `Bearer ${fran.token}` },
    body: JSON.stringify({ kind: "drugo" }),
  });
  assert.equal(unknown.status, 422);

  // Naslednji dan sme včerajšnje poteze videti vsak član, tudi nov.
  assert.equal((await ok(...moves(gal, eva, tuesday))).length, 3);
  // Gal v ponedeljek še ni bil v skupini.
  await fails(404, "not_found", ...moves(eva, gal, tuesday));
  await ok(...react(gal, eva, "funny", tuesday));
  await play(gal, tuesday, 2);
  assert.equal((await entry(gal, eva, tuesday)).reactions.length, 1);
});

test("odzivi ostanejo skriti tudi na lestvici", async () => {
  const [ela, filip, greta] = [
    await register("Ela"), await register("Filip"), await register("Greta"),
  ];
  const date = "2026-10-12";
  const group = await ok("POST", "/v1/groups", { as: ela, at: date, body: { name: "Skrito" } });
  for (const as of [filip, greta]) {
    await ok("POST", "/v1/groups/join", { as, at: date, body: { invite_code: group.invite_code } });
  }
  await play(ela, date, 4);
  await play(filip, date, 4);
  const day = `/v1/groups/${group.id}/days/${date}`;
  await ok("PUT", `${day}/players/${ela.id}/reaction`, { as: filip, at: date, body: { kind: "wow" } });
  const reactions = async (as) =>
    (await ok("GET", day, { as, at: date })).entries.flatMap((e) => e.reactions).length;
  assert.equal(await reactions(ela), 1);
  assert.equal(await reactions(greta), 0);
});

test("zgodovina skupine: zmage, nizi, rekordni teden in meseci", async () => {
  const [hana, igor] = [await register("Hana"), await register("Igor")];
  const start = "2026-08-27"; // četrtek
  const group = await ok("POST", "/v1/groups", { as: hana, at: start, body: { name: "Zgodovina" } });
  const join = { body: { invite_code: group.invite_code } };
  await ok("POST", "/v1/groups/join", { as: igor, at: start, ...join });
  const history = (at) => ok("GET", `/v1/groups/${group.id}/history`, { as: hana, at });

  const empty = await history(start);
  assert.deepEqual([empty.best_week, empty.months], [null, []]);
  assert.deepEqual(empty.members.map((m) => m.best_streak), [0, 0]);

  // Avgust: Hana 6 + 6 točk, Igor 5. Niz se nadaljuje v september.
  await play(hana, "2026-08-30", 1);
  await play(igor, "2026-08-30", 2);
  await play(hana, "2026-08-31", 1);
  const during = await history("2026-08-31");
  assert.deepEqual(during.months.map((m) => [m.month, m.is_final, m.points, m.players[0].nickname]), [
    ["2026-08-01", false, 12, "Hana"],
  ]);
  // September: Igor 6 + 6, Hana 6 in neuganjena beseda, ki prekine niz.
  await play(hana, "2026-09-01", 1);
  await play(igor, "2026-09-01", 1);
  await play(hana, "2026-09-02", 7);
  // Avgust se zapiše ob prvem ogledu v septembru, sicer pa ponoči.
  assert.equal((await history("2026-09-02")).months[1].is_final, true);
  await play(igor, "2026-09-03", 1);

  const h = await history("2026-10-01");
  assert.deepEqual(
    h.months.map((m) => [m.month, m.is_final, m.points, m.players.map((p) => p.nickname)]),
    [["2026-09-01", true, 12, ["Igor"]], ["2026-08-01", true, 12, ["Hana"]]],
  );
  // V tednu od 31. 8. imata oba 12 točk, zato si rekord delita.
  assert.deepEqual(
    [h.best_week.week_start, h.best_week.points, h.best_week.players.map((p) => p.nickname)],
    ["2026-08-31", 12, ["Hana", "Igor"]],
  );
  assert.deepEqual(
    h.members.map((m) => [m.player.nickname, m.months_won, m.best_streak]),
    [["Hana", 1, 3], ["Igor", 1, 1]],
  );
  assert.deepEqual((await history("2026-10-01")).members, h.members, "ogled ne podvoji zmag");
});

test("vzdevek ima lahko samo en igralec", async () => {
  const zan = await register("Žan Č");
  for (const nickname of ["Žan Č", "zan c", " ŽAN  č "]) {
    await fails(409, "name_taken", "POST", "/v1/players", { body: { nickname, password: secret("a") } });
  }
  await fails(422, "invalid_name", "POST", "/v1/players", { body: { nickname: "Žan🙂", password: secret("a") } });
  const other = await register("Žan 2");
  await fails(409, "name_taken", "PATCH", "/v1/me", { as: other, body: { nickname: "Zan C" } });
  // Lastnik sme spremeniti zapis svojega vzdevka, sproščeno ime pa dobi drug.
  await ok("PATCH", "/v1/me", { as: zan, body: { nickname: "ZAN Č" } });
  await ok("PATCH", "/v1/me", { as: zan, body: { nickname: "Žanko" } });
  await ok("PATCH", "/v1/me", { as: other, body: { nickname: "Žan Č" } });
  assert.deepEqual(await ok("GET", "/v1/inbox", { as: zan }), { invites: [] });
});

test("vabilo po vzdevku: pošlji, zavrni, sprejmi", async () => {
  const [host, guest, outsider] = [
    await register("Gostitelj"), await register("Gost Š"), await register("Neznanec"),
  ];
  const group = await ok("POST", "/v1/groups", { as: host, body: { name: "Vabljeni" } });
  const invite = (as, nickname) => ["POST", `/v1/groups/${group.id}/invites`, { as, body: { nickname } }];
  const inbox = () => ok("GET", "/v1/inbox", { as: guest });
  const waiting = { group_id: group.id, group_name: "Vabljeni", invited_by: "Gostitelj" };

  await fails(404, "not_found", ...invite(outsider, "Gost Š"));
  await fails(422, "unknown_player", ...invite(host, "Nihče"));
  await fails(409, "already_member", ...invite(host, "gostitelj"));
  await fails(422, "invite_gone", "POST", `/v1/invites/${group.id}/accept`, { as: outsider });

  await ok(...invite(host, "gost s"));
  await ok(...invite(host, "Gost Š"));
  assert.deepEqual((await inbox()).invites, [waiting], "ponovljeno vabilo se ne podvoji");
  await ok("DELETE", `/v1/invites/${group.id}`, { as: guest });
  assert.deepEqual((await inbox()).invites, []);

  await ok(...invite(host, "Gost Š"));
  assert.equal((await ok("POST", `/v1/invites/${group.id}/accept`, { as: guest })).members, 2);
  assert.deepEqual((await inbox()).invites, []);
  await fails(409, "already_member", ...invite(host, "Gost Š"));

  // Kdor se po vabilu pridruži s kodo, vabila nima več.
  await ok(...invite(guest, "Neznanec"));
  await ok("POST", "/v1/groups/join", { as: outsider, body: { invite_code: group.invite_code } });
  assert.deepEqual((await ok("GET", "/v1/inbox", { as: outsider })).invites, []);
});

test("povezava v vabilu", async () => {
  const [host, guest] = [await register("Povezovalec"), await register("Klikač")];
  const group = await ok("POST", "/v1/groups", { as: host, body: { name: "Povezani" } });
  const preview = (as) => ok("GET", `/v1/invite-codes/${group.invite_code.toLowerCase()}`, { as });
  assert.deepEqual(await preview(guest), { name: "Povezani", members: 1, joined: false });
  assert.equal((await preview(host)).joined, true);
  await fails(422, "wrong_invite", "GET", "/v1/invite-codes/ZZZZZZ", { as: guest });

  const landing = await fetch(`${BASE}/s/${group.invite_code}`, { redirect: "manual" });
  assert.equal(landing.headers.get("location"), `/?skupina=${group.invite_code}`);
  const links = await fetch(`${BASE}/.well-known/assetlinks.json`);
  assert.match(links.headers.get("content-type"), /application\/json/);
  assert.equal((await links.json())[0].target.package_name, "si.nejcgalof.crkovnik");
});

test("stran za prenos", async () => {
  const page = await fetch(`${BASE}/`);
  assert.equal(page.status, 200);
  assert.match(await page.text(), /Prenesi/);
  // Aplikacija bere te datoteke z drugega izvora.
  const headers = readFileSync(join(root, "public/_headers"), "utf8");
  for (const file of ["/latest.json", "/CHANGELOG.md"]) assert.ok(headers.includes(file));
});

test("nočno opravilo se izvede", async () => {
  const r = await fetch(`${BASE}/__scheduled?cron=5+23+*+*+*`);
  assert.equal(r.status, 200);
  assert.doesNotMatch(log, /ni uspela|napaka strežnika/);
});

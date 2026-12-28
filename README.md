# Črkovnik

Slovenska dnevna besedna igra za skupine prijateljev. Vsi isti dan ugibajo isto
besedo, točke pa se seštevajo v tedensko lestvico.

[Prenos za Android](https://crkovnik.crkovnik.workers.dev) ·
[Izdaje](https://github.com/nejcgalof/crkovnik/releases) ·
[Kaj je novega](CHANGELOG.md)

## Pravila

- Vsak dan ena beseda, 6 poskusov. Dan se zamenja ob polnoči po slovenskem času.
- Dolžina besede od ponedeljka do nedelje: **5, 6, 5, 6, 5, 6, 7** črk.
- Točke: 6 za rešitev v prvem poskusu, nato točka manj za vsak poskus. Nerešeno ali
  neodigrano prinese 0.
- Teden traja od ponedeljka do nedelje. Izenačeni si dnevno ali tedensko zmago delijo.
- Rezultati štejejo za skupino od dneva pridružitve.
- Rešitev je vedno samostalnik v osnovni obliki, ugibati pa je mogoče z vsemi besedami in
  oblikami iz slovarja. Beseda, ki je ni v njem, ne porabi poskusa.

## Zgradba

| Mapa | Vsebina |
|---|---|
| `crates/core` | pravila igre in sporočila API; ne pozna strežnika ne zaslona |
| `crates/server` | strežnik (Axum) za Cloudflare Workers z bazo D1 |
| `crates/server/data` | slovar; viri in licence so v tamkajšnjem `README.md` |
| `crates/ui` | zasloni (Leptos) |
| `app` | ovoj Tauri 2 za Android; `app/android` dopolni ustvarjeni projekt |
| `tools/slovar` | skripta, ki zgradi slovar |

Besedo dneva izžreba strežnik ob prvem zahtevku v dnevu in jo shrani v bazo. V kodi
ni seznama po dnevih, zato je ne pozna niti tisti, ki vidi repozitorij.

## Razvoj

Potrebuješ Rust (najmanj 1.91), Node 22 in enkratno pripravo:

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked worker-build@0.10.0 trunk@0.22.3
cd crates/server && npm install
```

| Opravilo | Ukaz |
|---|---|
| testi pravil in slovarja | `cargo test --workspace` |
| strežnik lokalno (`http://localhost:8787`) | `npm run dev` v `crates/server` |
| zasloni v brskalniku (`http://localhost:1420`), ob zagnanem strežniku | `trunk serve` v `crates/ui` |
| preizkus celotnega strežnika | `npm test` v `crates/server` |

Za lokalni razvoj račun pri Cloudflaru ni potreben.

## Izdaja

Potisk na `main` po uspešnih testih objavi strežnik in
[stran za prenos](https://crkovnik.crkovnik.workers.dev) (`ci.yml`). Na strani je vedno
samo zadnja izdana verzija. Novo izdaš tako:

1. Povišaj `version` v `Cargo.toml` in `app/Cargo.toml`.
2. Na vrh `CHANGELOG.md` dodaj razdelek z isto številko. Zapiske berejo igralci: aplikacija jih
   pokaže po posodobitvi.
3. Potisni na `main`. Nameščene aplikacije ponudijo posodobitev, ko jih igralec odpre.

Pred objavo v trgovini je treba preverjanje novih verzij (`crates/ui/src/update.rs`)
izklopiti, ker aplikacije iz trgovine posodablja samo trgovina.

| Skrivnost na GitHubu | Namen |
|---|---|
| `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID` | objava strežnika |
| `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD` | podpis APK-ja |

Naslov strežnika za aplikacijo je v `ci.yml`. Novo verzijo pred objavo preveri še
emulator (`emulator.yml`): namesti aplikacijo, jo preklika in počaka na obvestilo. Ob
objavi nastane tudi [izdaja na GitHubu](https://github.com/nejcgalof/crkovnik/releases) z
zapiski iz `CHANGELOG.md` in APK-jem.

## Obvestila

Brez storitev za potisna sporočila. Opomnik telefon razporedi sam. Po zmagovalce gre
na strežnik ob prvem urnem preverjanju po polnoči (WorkManager) in jih pokaže ob 8.00; če
prej ni povezave, takoj ko jo dobi. Zamujeno nadoknadi tudi ob odprtju aplikacije,
posodobitvi in zagonu telefona. Android sme oboje zamakniti, navadno za nekaj minut, največ za kako uro. Na iOS nočni prevzem ni zanesljiv.
Nova vabila preveri približno enkrat na uro in ob vsakem odprtju aplikacije.

## Vabila

Vzdevek je enoličen ne glede na velike črke in strešice (`crates/core/src/name.rs`).
Povezavo `/s/{koda}` odpre aplikacija, če Android potrdi `/.well-known/assetlinks.json`;
v njem je odtis ključa, s katerim je podpisan APK. Brez aplikacije se odpre stran za prenos.

## Račun

Igralec ima vzdevek in geslo. Geslo zgosti že telefon (Argon2id, `crates/ui/src/password.rs`),
ker brezplačni strežnik za to nima dovolj procesorskega časa; strežnik hrani samo SHA-256
dobljenega ključa. Po petih napačnih poskusih se prijava ustavi za 15 minut. Kdor geslo
pozabi, a je še prijavljen, ga zamenja v nastavitvah; druge poti nazaj v račun ni.

## API

Vse poti razen prijave potrebujejo glavo `Authorization: Bearer <žeton>`. Oblike
sporočil so v `crates/core/src/api.rs`. Napaka ima vedno obliko
`{"code": "...", "message": "besedilo za igralca"}`.

| Pot | Namen |
|---|---|
| `POST /v1/players` | nov igralec z geslom; vrne žeton |
| `POST /v1/login/salt`, `POST /v1/login` | prijava na novem telefonu; starega odjavi |
| `PUT /v1/me/password` | novo geslo |
| `GET`, `PATCH`, `DELETE /v1/me` | igralec, novo ime, izbris računa |
| `GET /v1/me/stats` | statistika igralca |
| `GET /v1/today` | današnja igra |
| `POST /v1/today/guesses` | poskus |
| `GET`, `POST /v1/groups` | moje skupine, nova skupina |
| `POST /v1/groups/join` | pridružitev s kodo |
| `DELETE /v1/groups/{id}/membership` | izstop |
| `POST /v1/groups/{id}/invites` | vabilo igralcu po vzdevku |
| `GET /v1/inbox` | prejeta vabila |
| `POST /v1/invites/{skupina}/accept`, `DELETE /v1/invites/{skupina}` | sprejem, zavrnitev |
| `GET /v1/invite-codes/{koda}` | ime skupine iz povezave |
| `GET /v1/groups/{id}/days/{datum}` | dnevni rezultat in zmagovalec |
| `GET /v1/groups/{id}/days/{datum}/players/{igralec}` | poteze igralca, ko je dan za oba končan |
| `PUT /v1/groups/{id}/days/{datum}/players/{igralec}/reaction` | odziv na rezultat ali njegov preklic |
| `GET /v1/groups/{id}/history` | zmage, nizi, najboljši teden in zmagovalci mesecev |
| `GET /v1/winners` | besedilo jutranjega obvestila |
| `GET /v1/groups/{id}/weeks/{datum}` | tedenska lestvica, zmagovalec in število osvojenih tednov |

## Avtor

Nejc Galof

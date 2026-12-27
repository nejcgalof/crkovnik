# Črkovnik

Slovenska dnevna besedna igra za skupine prijateljev. Vsi isti dan ugibajo isto
besedo, točke pa se seštevajo v tedensko lestvico.

## Pravila

- Vsak dan ena beseda, 6 poskusov. Dan se zamenja ob polnoči po slovenskem času.
- Dolžina besede od ponedeljka do nedelje: **5, 6, 5, 6, 5, 6, 7** črk.
- Točke: 6 za rešitev v prvem poskusu, nato točka manj za vsak poskus. Nerešeno ali
  neodigrano prinese 0.
- Teden traja od ponedeljka do nedelje. Izenačeni si dnevno ali tedensko zmago delijo.
- Rezultati štejejo za skupino od dneva pridružitve.
- Beseda, ki je ni v slovarju, ne porabi poskusa.

## Zgradba

| Mapa | Vsebina |
|---|---|
| `crates/core` | pravila igre in sporočila API; ne pozna strežnika ne zaslona |
| `crates/server` | strežnik (Axum) za Cloudflare Workers z bazo D1 |
| `crates/server/data` | slovar; viri in licence so v tamkajšnjem `README.md` |
| `crates/ui` | zasloni (Leptos) |
| `app` | ovoj Tauri 2 za Android; `app/android` se prekopira čez ustvarjeni projekt |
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

Potisk na `main` po uspešnih testih objavi strežnik (`ci.yml`) in zgradi APK
(`apk.yml`), ki je med artefakti zagona. Pred novo verzijo povišaj `version` v
`Cargo.toml` in `app/Cargo.toml` ter dodaj razdelek v `CHANGELOG.md`.

| Skrivnost na GitHubu | Namen |
|---|---|
| `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID` | objava strežnika |
| `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD` | podpis APK-ja |

Naslov strežnika za aplikacijo je v `apk.yml`. Potisk na vejo `preizkus` aplikacijo
namesti v emulator in jo preklika (`emulator.yml`).

## API

Vse poti razen prijave potrebujejo glavo `Authorization: Bearer <žeton>`. Oblike
sporočil so v `crates/core/src/api.rs`. Napaka ima vedno obliko
`{"code": "...", "message": "besedilo za igralca"}`.

| Pot | Namen |
|---|---|
| `POST /v1/players` | nov igralec; vrne žeton in kodo za obnovitev |
| `POST /v1/players/recover` | prenos računa na nov telefon |
| `GET`, `PATCH`, `DELETE /v1/me` | igralec, novo ime, izbris računa |
| `GET /v1/today` | današnja igra |
| `POST /v1/today/guesses` | poskus |
| `GET`, `POST /v1/groups` | moje skupine, nova skupina |
| `POST /v1/groups/join` | pridružitev s kodo |
| `DELETE /v1/groups/{id}/membership` | izstop |
| `GET /v1/groups/{id}/days/{datum}` | dnevni rezultat in zmagovalec |
| `GET /v1/groups/{id}/weeks/{datum}` | tedenska lestvica, zmagovalec in število osvojenih tednov |

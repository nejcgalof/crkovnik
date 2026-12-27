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
| `tools/slovar` | skripta, ki zgradi slovar |

Mobilna aplikacija (Tauri 2 in Leptos) pride v naslednjem koraku.

Besedo dneva izžreba strežnik ob prvem zahtevku v dnevu in jo shrani v bazo. V kodi
ni seznama po dnevih, zato je ne pozna niti tisti, ki vidi repozitorij.

## Razvoj

Potrebuješ Rust (najmanj 1.91), Node 22 in enkratno pripravo:

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked worker-build@0.10.0
cd crates/server && npm install
```

| Opravilo | Ukaz |
|---|---|
| testi pravil in slovarja | `cargo test --workspace` |
| strežnik lokalno (`http://localhost:8787`) | `npm run dev` v `crates/server` |
| preizkus celotnega strežnika | `npm test` v `crates/server` |

Za lokalni razvoj račun pri Cloudflaru ni potreben.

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

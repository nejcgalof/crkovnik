# Črkovnik

Glej `README.md` za pravila igre, zgradbo in ukaze.

- Vse, kar vidi igralec, in dokumentacija je v slovenščini; imena v kodi so angleška.
- Stroški morajo ostati 0 EUR, storitve pa brez plačilne kartice (Cloudflare Workers
  Free: 10 ms procesorskega časa in 50 poizvedb na zahtevek).
- Pravila sodijo v `crates/core`, ki ne sme biti odvisen od strežnika ali zaslona.
- Igra je napisana od začetka: ne prevzemaj kode ali podatkov iz `zigcccc/petka-app`.
- Rešitev dneva ne sme priti do aplikacije pred koncem igre.
- Ključev in gesel ni v repozitoriju; sodijo v GitHub Secrets.
- Ob dilemi glede obnašanja igre vprašaj lastnika.
- Pred potiskom: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace` in `npm test` v `crates/server`.
- Spremembe, ki jih igralec opazi, zapiši v `CHANGELOG.md`.

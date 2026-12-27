# Slovar

- `dovoljene-N.txt`: besede dolžine N, ki jih igralec sme ugibati, tudi sklonjene.
- `resitve-N.txt`: vrstice `beseda: razlaga`, med katerimi strežnik izžreba besedo dneva.

Razlago popraviš neposredno v `resitve-N.txt`. Neprimerno rešitev tam izbriši in jo
dodaj v `tools/slovar/izloceno.txt`. Da ima vsaka rešitev razlago in je med dovoljenimi,
preveri `build.rs`.

Razlage je za igro na novo napisal Claude in niso prepisane iz nobenega slovarja. Za
uradni pomen aplikacija odpre portal [Fran](https://fran.si).

## Viri in licence

| Vir | Uporaba | Licenca |
|---|---|---|
| Slovenski slovar za Hunspell (Amebis, T. Erjavec, A. Košir, P. Peterlin, R. Ludvik), npm `dictionary-sl` | besedne oblike | GNU LGPL / GPL |
| Slovenski tezaver iz LibreOffice, paket Debian `mythes-sl` | izbor osnovnih oblik | gl. datoteko `copyright` v paketu |
| `simplemma` | izbor osnovnih oblik | MIT |
| `wordfreq` (R. Speer) | izbor po pogostosti | koda Apache 2.0, podatki CC BY-SA 4.0 |

Seznama besed sta izpeljana iz slovarja Hunspell, zato zanju velja njegova licenca. Pred
objavo v trgovini je treba licence še enkrat preveriti in vire navesti v aplikaciji.

## Ponovna gradnja

```sh
pip install simplemma==2.0.0 wordfreq
npm pack dictionary-sl            # razpakiraj; mapa z index.aff in index.dic
apt-get download mythes-sl        # razpakiraj; datoteka th_sl_SI_v2.dat
python3 tools/slovar/zgradi.py MAPA_HUNSPELL th_sl_SI_v2.dat crates/server/data
```

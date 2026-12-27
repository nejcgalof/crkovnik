#!/usr/bin/env python3
"""Zgradi seznama besed za strežnik.

  dovoljene-N.txt  vse oblike, ki jih igralec sme ugibati
  resitve-N.txt    pogoste osnovne oblike, iz katerih strežnik žreba besedo dneva

Uporaba: zgradi.py HUNSPELL_MAPA TEZAVER.dat IZHODNA_MAPA
Viri in licence: crates/server/data/README.md
"""
import pathlib
import sys

import simplemma
from wordfreq import zipf_frequency

from razsiri import razsiri

ABECEDA = "abcčdefghijklmnoprsštuvzž"
DOLZINE = (5, 6, 7)
MIN_POGOSTOST = 3.1  # Zipf: 3 = enkrat na milijon besed
VSEBINSKE = {"(sam.)", "(prid.)", "(gl.)"}


def tezaver(pot):
    vrste, geslo = {}, None
    for v in open(pot, encoding="iso8859-2").read().split("\n")[1:]:
        if v.startswith("("):
            vrste.setdefault(geslo, set()).add(v.split("|")[0])
        elif "|" in v:
            geslo = v.split("|")[0]
    return vrste


def osnovna(b, vrste):
    if b in vrste:
        return bool(vrste[b] & VSEBINSKE)
    return simplemma.is_known(b, lang="sl") and simplemma.lemmatize(b, lang="sl") == b


def main(hunspell, tez, izhod):
    hunspell, izhod = pathlib.Path(hunspell), pathlib.Path(izhod)
    crke = set(ABECEDA)
    red = {c: i for i, c in enumerate(ABECEDA)}
    kljuc = lambda b: [red[c] for c in b]
    izloceno = set()
    for v in open(pathlib.Path(__file__).with_name("izloceno.txt"), encoding="utf8"):
        if not v.startswith("#"):
            izloceno.update(v.split())
    vrste = tezaver(tez)
    oblike = {b for b in razsiri(hunspell / "index.aff", hunspell / "index.dic") if set(b) <= crke}
    for n in DOLZINE:
        dovoljene = sorted((b for b in oblike if len(b) == n), key=kljuc)
        resitve = [
            b for b in dovoljene
            if b not in izloceno and zipf_frequency(b, "sl") >= MIN_POGOSTOST and osnovna(b, vrste)
        ]
        (izhod / f"dovoljene-{n}.txt").write_text("\n".join(dovoljene) + "\n", encoding="utf8")
        (izhod / f"resitve-{n}.txt").write_text("\n".join(resitve) + "\n", encoding="utf8")
        print(f"{n} črk: {len(dovoljene)} dovoljenih, {len(resitve)} rešitev")


if __name__ == "__main__":
    main(*sys.argv[1:])

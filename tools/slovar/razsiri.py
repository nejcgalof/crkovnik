"""Razširitev Hunspell slovarja (.aff + .dic) v vse besedne oblike."""
import re


def _pravila(aff):
    pravila, vrstice = {}, open(aff, encoding="utf8").read().split("\n")
    i = 0
    while i < len(vrstice):
        g = vrstice[i].split()
        if len(g) >= 4 and g[0] in ("PFX", "SFX") and g[2] in "YN" and g[3].isdigit():
            vrsta, znak, krizno, n = g[0], g[1], g[2] == "Y", int(g[3])
            seznam = []
            for v in vrstice[i + 1 : i + 1 + n]:
                p = v.split()
                odstrani = "" if p[2] == "0" else p[2]
                dodaj = p[3].split("/")[0]
                dodaj = "" if dodaj == "0" else dodaj
                pogoj = p[4] if len(p) > 4 else "."
                rx = re.compile(pogoj + "$" if vrsta == "SFX" else "^" + pogoj)
                seznam.append((odstrani, dodaj, rx))
            pravila[znak] = (vrsta, krizno, seznam)
            i += n
        i += 1
    return pravila


def razsiri(aff, dic):
    pravila = _pravila(aff)
    oblike = set()
    for vrstica in open(dic, encoding="utf8").read().split("\n")[1:]:
        beseda, _, znaki = vrstica.strip().partition("/")
        if not beseda:
            continue
        znaki = znaki.split()[0] if znaki else ""
        oblike.add(beseda)
        koncnice = [(beseda, True)]
        for z in znaki:
            if z in pravila and pravila[z][0] == "SFX":
                _, krizno, seznam = pravila[z]
                for odstrani, dodaj, rx in seznam:
                    if beseda.endswith(odstrani) and rx.search(beseda):
                        koncnice.append((beseda[: len(beseda) - len(odstrani)] + dodaj, krizno))
        oblike.update(b for b, _ in koncnice)
        for z in znaki:
            if z in pravila and pravila[z][0] == "PFX":
                _, krizno, seznam = pravila[z]
                for odstrani, dodaj, rx in seznam:
                    for b, k in koncnice:
                        if (b == beseda or (krizno and k)) and b.startswith(odstrani) and rx.search(b):
                            oblike.add(dodaj + b[len(odstrani) :])
    return oblike

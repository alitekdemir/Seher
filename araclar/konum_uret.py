#!/usr/bin/env python3
"""veri/konumlar.json içindeki koordinatları DİB'in yayımladığı vakitlerden yeniden üretir.

DİB ilçe koordinatlarını yayımlamıyor. Bu betik, her ilçenin iki yıllık vakit tablosuna en iyi
uyan enlem ve boylamı bulur; böylece Seher'in hesabı DİB ile aynı dakikayı verir.
Yalnız DİB bir ilçenin vakitlerini değiştirdiğinde çalıştırmak gerekir.

    git clone --depth 1 https://github.com/codexpertbuild/namazvakti-data
    pip install numpy
    python araclar/konum_uret.py namazvakti-data
"""
import json
import pathlib
import sys

import numpy as np

DOSYA = pathlib.Path(__file__).resolve().parent.parent / "veri" / "konumlar.json"
VAKIT = ("imsak", "gunes", "ogle", "ikindi", "aksam", "yatsi")
TEMKIN = np.array([0, -7, 5, 4, 7, 0])  # src/vakit.rs ile aynı olmalı


def gunes(jd):
    """src/vakit.rs içindeki `gunes` ile aynı: deklinasyon (radyan), zaman denklemi (saat)."""
    s, c = (lambda d: np.sin(np.radians(d))), (lambda d: np.cos(np.radians(d)))
    t = (jd - 2451545) / 36525
    l0 = (280.46646 + 36000.76983 * t + 0.0003032 * t * t) % 360
    m = 357.52911 + 35999.05029 * t - 0.0001537 * t * t
    boylam = (l0 + (1.914602 - 0.004817 * t) * s(m) + (0.019993 - 0.000101 * t) * s(2 * m)
              + 0.000289 * s(3 * m) - 0.00569 - 0.00478 * s(125.04 - 1934.136 * t))
    eps = 23.439291 - 0.0130042 * t + 0.00256 * c(125.04 - 1934.136 * t)
    ra = np.degrees(np.arctan2(c(eps) * s(boylam), c(boylam)))
    return np.arcsin(s(eps) * s(boylam)), ((l0 - 0.0057183 - ra + 180) % 360 - 180) / 15


def tablo(yol):
    gunler = json.loads(yol.read_text(encoding="utf-8"))["times"]
    jd = np.array([np.datetime64(g["date"], "D").astype(int) for g in gunler]) + 2440587.5
    dk = np.array([[int(g[v][:2]) * 60 + int(g[v][3:]) for v in VAKIT] for g in gunler])
    dk[:, 5] += np.where(dk[:, 5] < 600, 1440, 0)  # gece yarısını geçen yatsı
    return (*gunes(jd), dk)


def tutan(t, enlem, boylam):
    """Dakikası dakikasına aynı çıkan vakit sayısı."""
    dek, denklem, dk = t
    f = np.radians(enlem)

    def aci(sin_h):
        x = (sin_h - np.sin(f) * np.sin(dek)) / (np.cos(f) * np.cos(dek))
        return np.degrees(np.arccos(np.clip(x, -1, 1))) / 15

    a = 1 / (1 + np.tan(np.abs(f - dek)))
    n = 15 - denklem - boylam / 15
    s18, s08, s17 = np.sin(np.radians([-18, -0.833, -17]))
    v = np.stack([n - aci(s18), n - aci(s08), n, n + aci(a / np.sqrt(1 + a * a)), n + aci(s08), n + aci(s17)], 1)
    return int((np.floor(v * 60 + 0.5) + TEMKIN == dk).sum())


def bul(t, enlem, boylam):
    en_iyi = tutan(t, enlem, boylam)
    for adim in (0.2, 0.1, 0.05, 0.02, 0.01, 0.005, 0.002):
        ilerledi = True
        while ilerledi:
            ilerledi = False
            e, b = enlem, boylam
            for i in (-1, 0, 1):
                for j in (-1, 0, 1):
                    k = tutan(t, e + i * adim, b + j * adim)
                    if k > en_iyi:
                        en_iyi, enlem, boylam, ilerledi = k, e + i * adim, b + j * adim, True
    return round(enlem, 4), round(boylam, 4)


def yaz(veri):
    """İlçe başına bir satır: GitHub'da değişiklikler okunabilsin."""
    j = lambda x: json.dumps(x, ensure_ascii=False)
    iller = ",\n".join(
        f'    {{"plaka": {j(il["plaka"])}, "ad": {j(il["ad"])}, "ilceler": [\n'
        + ",\n".join("      " + j(i) for i in il["ilceler"]) + "\n    ]}"
        for il in veri["iller"])
    ust = "".join(f"  {j(k)}: {j(v)},\n" for k, v in veri.items() if k != "iller")
    DOSYA.write_text(f'{{\n{ust}  "iller": [\n{iller}\n  ]\n}}\n', encoding="utf-8", newline="\n")


def main(kaynak):
    veri = json.loads(DOSYA.read_text(encoding="utf-8"))
    bulunan, tam, toplam = {}, 0, 0
    for il in veri["iller"]:
        for i in il["ilceler"]:
            if i["id"] not in bulunan:
                t = tablo(kaynak / "vakitler" / f'{i["id"]}.json')
                bulunan[i["id"]] = bul(t, i["enlem"], i["boylam"])
                k, n = tutan(t, *bulunan[i["id"]]), t[2].size
                tam, toplam = tam + k, toplam + n
                if k / n < 0.98:
                    print(f'DİKKAT {il["ad"]} / {i["ad"]}: vakitlerin yalnız %{100 * k / n:.1f} kadarı aynı')
            i["enlem"], i["boylam"] = bulunan[i["id"]]
    yaz(veri)
    print(f"{len(bulunan)} DİB kaydı, {toplam} vakit, dakikası dakikasına aynı: %{100 * tam / toplam:.2f}")


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]))

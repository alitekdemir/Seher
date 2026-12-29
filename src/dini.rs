//! Hicrî tarih ve dini günler.
//!
//! `veri/dini_gunler.json` DİB'in ilan ettiği hicrî ay başlarını tutar (2022-2035). Kandiller ve
//! bayramlar bunlardan hesaplanır. Ay başları ise hesaplanmaz: hilalin görülme ölçütü (güneşten 8°,
//! ufuktan 5°) DİB listesindeki 174 ayın 157'sini verir; kalanında bayram bir gün kayardı.

use crate::vakit;
use std::collections::HashMap;
use std::sync::OnceLock;
use tinyjson::JsonValue;

pub const AYLAR: [&str; 12] = [
    "Muharrem", "Safer", "Rebiülevvel", "Rebiülahir", "Cemaziyelevvel", "Cemaziyelahir",
    "Recep", "Şaban", "Ramazan", "Şevval", "Zilkade", "Zilhicce",
];
const RAMAZAN: usize = 8;

struct Ay {
    ilk: i64,
    /// 0 = Muharrem
    ay: usize,
    yil: i64,
}

pub struct Takvim {
    aylar: Vec<Ay>,
    /// (gün, ad), tarih sırasıyla.
    pub gunler: Vec<(i64, String)>,
}

pub fn takvim() -> &'static Takvim {
    static T: OnceLock<Takvim> = OnceLock::new();
    T.get_or_init(|| coz(include_str!("../veri/dini_gunler.json")).expect("gömülü dini günler dosyası bozuk"))
}

fn coz(kaynak: &str) -> Option<Takvim> {
    let j: JsonValue = kaynak.parse().ok()?;
    let j = j.get::<HashMap<String, JsonValue>>()?;
    let sayi = |x: &JsonValue| x.get::<f64>().map(|x| *x as i64);
    let ilk = j.get("ilk_ay")?.get::<Vec<JsonValue>>()?;
    let sira = sayi(ilk.first()?)? * 12 + sayi(ilk.get(1)?)? - 1;
    let mut gunler = Vec::new();
    for (yil, l) in j.get("baslangiclar")?.get::<HashMap<String, JsonValue>>()? {
        for x in l.get::<Vec<JsonValue>>()? {
            let (a, g) = x.get::<String>()?.split_once('-')?;
            gunler.push(vakit::gun_no(yil.parse().ok()?, a.parse().ok()?, g.parse().ok()?));
        }
    }
    gunler.sort_unstable();
    let aylar: Vec<Ay> = gunler.into_iter().zip(sira..)
        .map(|(ilk, s)| Ay { ilk, ay: s.rem_euclid(12) as usize, yil: s.div_euclid(12) })
        .collect();
    let mut gunler: Vec<(i64, String)> = aylar.iter().flat_map(ozel_gunler).collect();
    gunler.sort_by_key(|g| g.0);
    Some(Takvim { aylar, gunler })
}

/// Bir hicrî aydaki dini günler. Kandiller, gecesi idrak edilen günle yazılır.
fn ozel_gunler(a: &Ay) -> Vec<(i64, String)> {
    let g = |n: i64| a.ilk + n - 1;
    let bayram = |ad: &str, ilk: i64, kac: i64| -> Vec<(i64, String)> {
        std::iter::once((g(ilk - 1), format!("{ad} arefesi")))
            .chain((0..kac).map(|i| (g(ilk + i), format!("{ad}, {}. gün", i + 1))))
            .collect()
    };
    let tek = |l: &[(i64, &str)]| l.iter().map(|&(n, ad)| (n, ad.to_string())).collect();
    match a.ay {
        0 => tek(&[(g(1), "Hicrî Yılbaşı"), (g(10), "Aşure Günü")]),
        2 => tek(&[(g(11), "Mevlid Kandili")]),
        6 => {
            // Regaib, Recep'in ilk cumasına bağlanan perşembe gecesidir. 1970-01-01 perşembeydi.
            let cuma = (a.ilk..).find(|n| n.rem_euclid(7) == 1).unwrap_or(a.ilk);
            tek(&[(g(1), "Üç ayların başlangıcı"), (cuma - 1, "Regaib Kandili"), (g(26), "Miraç Kandili")])
        }
        7 => tek(&[(g(14), "Berat Kandili")]),
        RAMAZAN => tek(&[(g(1), "Ramazan'ın başlangıcı"), (g(26), "Kadir Gecesi")]),
        9 => bayram("Ramazan Bayramı", 1, 3),
        11 => bayram("Kurban Bayramı", 10, 4),
        _ => Vec::new(),
    }
}

impl Takvim {
    /// "19 Recep 1448"; takvimin kapsamadığı günlerde boş.
    pub fn hicri(&self, gun: i64) -> String {
        match self.aylar.iter().rev().find(|a| a.ilk <= gun) {
            Some(a) if gun - a.ilk < 30 => format!("{} {} {}", gun - a.ilk + 1, AYLAR[a.ay], a.yil),
            _ => String::new(),
        }
    }

    /// O gün başlayan dini günler, virgülle.
    pub fn ozel(&self, gun: i64) -> String {
        self.gunler.iter().filter(|g| g.0 == gun).map(|g| g.1.as_str()).collect::<Vec<_>>().join(", ")
    }

    /// Takvimdeki Ramazanlar: (ilk gün, gün sayısı, hicrî yıl).
    pub fn ramazanlar(&self) -> Vec<(i64, i64, i64)> {
        self.aylar.windows(2).filter(|a| a[0].ay == RAMAZAN).map(|a| (a[0].ilk, a[1].ilk - a[0].ilk, a[0].yil)).collect()
    }

    /// Kapsanan ilk ve son miladi yıl.
    pub fn yillar(&self) -> (i64, i64) {
        let y = |a: Option<&Ay>| a.map_or(0, |a| vakit::tarih(a.ilk).0);
        (y(self.aylar.first()), y(self.aylar.last()))
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::vakit::gun_no;

    #[test]
    fn takvim_tutarli() {
        let t = takvim();
        assert_eq!(t.aylar.len(), 174);
        // Hicrî aylar 29 ya da 30 gündür.
        assert!(t.aylar.windows(2).all(|a| (29..=30).contains(&(a[1].ilk - a[0].ilk))));
        assert_eq!(t.yillar(), (2022, 2035));
        assert_eq!(t.hicri(gun_no(2026, 12, 28)), "19 Recep 1448");
        assert_eq!(t.hicri(gun_no(2027, 2, 25)), "18 Ramazan 1448");
        assert_eq!(t.hicri(gun_no(2035, 12, 31)), "1 Zilkade 1457");
        assert_eq!(t.hicri(gun_no(2021, 12, 31)), "");
        assert_eq!(t.hicri(gun_no(2036, 3, 1)), "");
        assert!(t.ramazanlar().contains(&(gun_no(2027, 2, 8), 29, 1448)));
    }

    /// Hesaplanan günler DİB'in yıllık listelerindeki tarihlerle aynı mı?
    #[test]
    fn dib_listesiyle_ayni() {
        let t = takvim();
        let bak = |ad: &str, gunler: &[(i64, i64, i64)]| {
            for &(y, a, g) in gunler {
                assert!(t.ozel(gun_no(y, a, g)).contains(ad), "{ad} {y}-{a}-{g}");
            }
        };
        bak("Regaib", &[(2022, 2, 3), (2023, 1, 26), (2024, 1, 11), (2025, 1, 2), (2025, 12, 25), (2026, 12, 10), (2027, 12, 2),
            (2028, 11, 23), (2029, 11, 8), (2030, 10, 31), (2031, 10, 16), (2032, 10, 7), (2033, 9, 29), (2034, 9, 14), (2035, 9, 6)]);
        bak("Miraç", &[(2022, 2, 27), (2026, 1, 15), (2027, 1, 4), (2027, 12, 24), (2028, 12, 13), (2030, 11, 22), (2035, 9, 28)]);
        bak("Berat", &[(2022, 3, 17), (2027, 1, 22), (2028, 1, 11), (2028, 12, 30), (2031, 11, 29), (2035, 10, 16)]);
        bak("Kadir", &[(2022, 4, 27), (2027, 3, 5), (2028, 2, 22), (2030, 1, 30), (2032, 1, 9), (2032, 12, 29), (2035, 11, 26)]);
        bak("Mevlid", &[(2022, 10, 7), (2026, 8, 24), (2027, 8, 13), (2028, 8, 2), (2030, 7, 12), (2035, 5, 19)]);
        bak("Aşure", &[(2022, 8, 8), (2027, 6, 15), (2028, 6, 3), (2035, 3, 20)]);
        bak("Ramazan Bayramı arefesi", &[(2022, 5, 1), (2027, 3, 8), (2030, 2, 3), (2033, 1, 1), (2033, 12, 22), (2035, 11, 30)]);
        bak("Kurban Bayramı arefesi", &[(2022, 7, 8), (2027, 5, 15), (2028, 5, 4), (2034, 2, 28), (2035, 2, 17)]);
        bak("Kurban Bayramı, 4. gün", &[(2022, 7, 12), (2027, 5, 19), (2032, 3, 25), (2035, 2, 21)]);
    }
}

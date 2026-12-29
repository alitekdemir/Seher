//! İl ve ilçe koordinatları. Liste exe'nin içinde gelir: `veri/konumlar.json`.

use tinyjson::JsonValue;

pub struct Ilce {
    pub ad: String,
    /// DİB'in ilçe numarası. Ayrı vakti olmayan ilçelerde il merkezinin numarası.
    #[cfg_attr(not(test), allow(dead_code))]
    pub id: u32,
    pub enlem: f64,
    pub boylam: f64,
}
pub struct Il {
    pub ad: String,
    /// İlk kayıt her zaman "Merkez"dir.
    pub ilceler: Vec<Ilce>,
}

pub fn iller() -> &'static [Il] {
    static LISTE: std::sync::OnceLock<Vec<Il>> = std::sync::OnceLock::new();
    LISTE.get_or_init(|| coz(include_str!("../veri/konumlar.json")).expect("gömülü konum dosyası bozuk"))
}

fn coz(kaynak: &str) -> Option<Vec<Il>> {
    let j: JsonValue = kaynak.parse().ok()?;
    let alan = |j: &JsonValue, ad: &str| j.get::<std::collections::HashMap<String, JsonValue>>()?.get(ad).cloned();
    let metin = |j: &JsonValue, ad| alan(j, ad)?.get::<String>().cloned();
    let sayi = |j: &JsonValue, ad| alan(j, ad)?.get::<f64>().copied();
    let liste = |j: &JsonValue, ad| alan(j, ad)?.get::<Vec<JsonValue>>().cloned();
    liste(&j, "iller")?
        .iter()
        .map(|il| {
            let ilceler = liste(il, "ilceler")?
                .iter()
                .map(|i| Some(Ilce { ad: metin(i, "ad")?, id: sayi(i, "id")? as u32, enlem: sayi(i, "enlem")?, boylam: sayi(i, "boylam")? }))
                .collect::<Option<Vec<_>>>()?;
            Some(Il { ad: metin(il, "ad")?, ilceler })
        })
        .collect()
}

/// "ARNAVUTKOY" ile "Arnavutköy" aynı sayılsın diye harfleri sadeleştirir.
fn sade(s: &str) -> String {
    s.chars()
        .filter_map(|c| match c {
            'ı' | 'I' | 'İ' | 'î' | 'Î' => Some('i'),
            'ş' | 'Ş' => Some('s'),
            'ğ' | 'Ğ' => Some('g'),
            'ü' | 'Ü' | 'û' => Some('u'),
            'ö' | 'Ö' => Some('o'),
            'ç' | 'Ç' => Some('c'),
            'â' | 'Â' => Some('a'),
            c if c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase()),
            _ => None,
        })
        .collect()
}

/// Ada göre (il sırası, ilçe sırası). İlçe bulunamazsa il merkezi döner.
pub fn bul(il: &str, ilce: &str) -> Option<(usize, usize)> {
    let aranan = match sade(il).as_str() {
        "afyon" => "afyonkarahisar".into(),
        "kmaras" => "kahramanmaras".into(),
        _ => sade(il),
    };
    let i = iller().iter().position(|x| sade(&x.ad) == aranan)?;
    let ilce = sade(ilce);
    let j = iller()[i].ilceler.iter().position(|x| sade(&x.ad) == ilce).unwrap_or(0);
    Some((i, j))
}

/// Arama kutusu: adı aranan metinle başlayanlar önce, içinde geçenler sonra.
pub fn ara(metin: &str) -> Vec<(usize, usize)> {
    let aranan = sade(metin);
    let mut l: Vec<(u8, usize, usize)> = Vec::new();
    for (i, il) in iller().iter().enumerate() {
        let il_adi = sade(&il.ad);
        for (j, ilce) in il.ilceler.iter().enumerate() {
            let ad = sade(&ilce.ad);
            let puan = if j == 0 && il_adi.starts_with(&aranan) { 0 }
                else if j > 0 && ad.starts_with(&aranan) { 1 }
                else if il_adi.starts_with(&aranan) { 2 }
                else if format!("{ad}{il_adi} {il_adi}{ad}").contains(&aranan) { 3 }
                else { continue };
            l.push((puan, i, j));
        }
    }
    l.sort();
    l.into_iter().map(|(_, i, j)| (i, j)).collect()
}

pub fn konum(il: usize, ilce: usize) -> (f64, f64) {
    let y = &iller()[il].ilceler[ilce];
    (y.enlem, y.boylam)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn liste_eksiksiz() {
        assert_eq!(iller().len(), 81);
        for il in iller() {
            assert_eq!(il.ilceler[0].ad, "Merkez");
            assert!(il.ilceler.iter().all(|i| i.id > 0));
            for i in &il.ilceler {
                assert!((35.7..42.2).contains(&i.enlem) && (25.6..45.0).contains(&i.boylam), "{}", i.ad);
            }
        }
    }

    #[test]
    fn arama() {
        let adlar = |m| ara(m).iter().map(|&(i, j)| format!("{}/{}", iller()[i].ad, iller()[i].ilceler[j].ad)).collect::<Vec<_>>();
        assert_eq!(adlar("arnavut"), ["İstanbul/Arnavutköy"]);
        assert_eq!(adlar("GÜNGÖREN"), ["İstanbul/Güngören"]);
        assert_eq!(adlar("konya")[0], "Konya/Merkez");
        assert_eq!(adlar("hatay arsuz"), ["Hatay/Arsuz"]);
        assert!(adlar("xyzq").is_empty());
    }

    #[test]
    fn eski_adlar_taninir() {
        let ad = |il, ilce| bul(il, ilce).map(|(a, b)| (iller()[a].ad.as_str(), iller()[a].ilceler[b].ad.as_str()));
        assert_eq!(ad("İstanbul", "ARNAVUTKOY"), Some(("İstanbul", "Arnavutköy")));
        assert_eq!(ad("İstanbul", "İSTANBUL"), Some(("İstanbul", "Merkez")));
        assert_eq!(ad("K.Maraş", "ELBISTAN"), Some(("Kahramanmaraş", "Elbistan")));
        assert_eq!(ad("Yok", ""), None);
    }
}

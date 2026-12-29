//! Tam ekranda üstten inip solan kısa bilgi: ne zaman çıkar, ne yazar, nasıl solar.
//! Çizimi `ui/bilgi.slint`, saydam penceresi `sistem::Kat` içindedir.

use crate::vakit;

/// Bilginin ekranda kaldığı süre ve inişi, saniye.
pub const SURE: f32 = 4.0;
const INIS: f32 = 0.45;
/// Bilgisayar uykudan bundan geç uyandıysa kaçan bilgi gösterilmez.
pub const GEC_SN: i64 = 120;

/// Çıkan her vaktin adı, sıradaki vakte göre. Öğleden önce çıkacak vakit yoktur.
const CIKAN: [&str; 6] = ["Yatsının", "Sabahın", "", "Öğlenin", "İkindinin", "Akşamın"];

#[derive(Clone, PartialEq, Debug)]
pub struct Bilgi {
    pub yazi: String,
    pub ek: String,
    /// Rengi: 0 normal (vakit girdi), 1 yaklaşıyor, 2 az kaldı.
    pub kademe: usize,
    /// Kalan süre bilgisinde vaktin çıkacağı an; geri sayım buna göre yapılır.
    pub hedef: Option<i64>,
}

/// `dk` dakika kala çıkan bilgi. `sirada`: girince bu vakti bitirecek olan vakit.
pub fn kaldi(sirada: usize, hedef: i64, dk: i32, kademe: usize) -> Option<Bilgi> {
    let ad = CIKAN[sirada];
    (!ad.is_empty()).then(|| Bilgi { yazi: format!("{ad} çıkmasına"), ek: format!("{dk} dk"), kademe, hedef: Some(hedef) })
}

/// Vakit girince çıkan bilgi.
pub fn girdi(vakit: usize, an: i64) -> Bilgi {
    let yazi = if vakit == 1 { "Güneş doğdu".into() } else { format!("{} vakti girdi", vakit::ADLAR[vakit]) };
    Bilgi { yazi, ek: vakit::saat_yaz(an), kademe: 0, hedef: None }
}

/// Renk kademesi az önce ilerlediyse, yani 45 ya da 15 dakika sınırı yeni geçildiyse doğru.
pub fn sinir_gecildi(eski: Option<usize>, kademe: usize, kalan: i64, esik: [i32; 2]) -> bool {
    eski.is_some_and(|k| kademe > k) && esik[kademe - 1] as i64 * 60 - kalan <= GEC_SN
}

/// Vakit girince ya da az kalınca nelere izin var?
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tepki {
    pub ses: bool,
    pub kutu: bool,
    pub bilgi: bool,
}
pub fn tepki(tam_ekran: bool, vakitte_gorun: bool) -> Tepki {
    Tepki { ses: !tam_ekran, kutu: !tam_ekran, bilgi: tam_ekran && vakitte_gorun }
}

/// Görünürlük (1 → 0); yazı ve zemin birlikte solar.
pub fn gorunurluk(t: f32) -> f32 {
    1.0 - (t / SURE).clamp(0.0, 1.0).powf(2.5)
}
/// Ekranın üstünde kalan pay (1 → 0): bilgi yukarıdan iner.
pub fn yukarida(t: f32) -> f32 {
    (1.0 - (t / INIS).clamp(0.0, 1.0)).powi(3)
}

/// "00:44:59"
pub fn geri_sayim(sn: i64) -> String {
    let sn = sn.max(0);
    format!("{:02}:{:02}:{:02}", sn / 3600, sn / 60 % 60, sn % 60)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn yazilar() {
        let b = kaldi(3, 1000, 45, 1).unwrap();
        assert_eq!((b.yazi.as_str(), b.ek.as_str(), b.kademe, b.hedef), ("Öğlenin çıkmasına", "45 dk", 1, Some(1000)));
        assert_eq!(kaldi(1, 0, 15, 2).unwrap().yazi, "Sabahın çıkmasına");
        assert_eq!(kaldi(0, 0, 15, 2).unwrap().yazi, "Yatsının çıkmasına");
        assert_eq!(kaldi(2, 0, 45, 1), None); // güneşle öğle arasında çıkacak vakit yok
        let g = girdi(3, 12 * 3600 + 30 * 60);
        assert_eq!((g.yazi.as_str(), g.ek.as_str()), ("İkindi vakti girdi", "15:30"));
        assert_eq!(girdi(1, 0).yazi, "Güneş doğdu");
        assert_eq!([2699, 0, -3, 5400].map(geri_sayim), ["00:44:59", "00:00:00", "00:00:00", "01:30:00"]);
    }

    #[test]
    fn sinirlar() {
        let e = [45, 15];
        assert!(sinir_gecildi(Some(0), 1, 45 * 60 - 1, e));
        assert!(sinir_gecildi(Some(1), 2, 15 * 60 - 1, e));
        assert!(!sinir_gecildi(Some(1), 1, 40 * 60, e));
        assert!(!sinir_gecildi(None, 1, 45 * 60 - 1, e)); // program yeni açıldı ya da ayar değişti
        assert!(sinir_gecildi(Some(0), 1, 43 * 60, e));
        assert!(!sinir_gecildi(Some(0), 1, 43 * 60 - 1, e)); // uykudan geç uyandı
        assert!(sinir_gecildi(Some(0), 2, 14 * 60, e)); // 45 uykuda geçti, 15 yetişti
    }

    #[test]
    fn tam_ekran_secenekleri() {
        assert_eq!(tepki(false, true), Tepki { ses: true, kutu: true, bilgi: false });
        assert_eq!(tepki(false, false), tepki(false, true));
        assert_eq!(tepki(true, true), Tepki { ses: false, kutu: false, bilgi: true }); // Vakitte Görün
        assert_eq!(tepki(true, false), Tepki { ses: false, kutu: false, bilgi: false }); // Gizlen
    }

    #[test]
    fn solma() {
        assert_eq!((gorunurluk(0.0), gorunurluk(SURE), gorunurluk(9.0)), (1.0, 0.0, 0.0));
        assert!(gorunurluk(1.0) > 0.95 && gorunurluk(3.5) < 0.3);
        assert_eq!((yukarida(0.0), yukarida(0.5)), (1.0, 0.0));
    }
}

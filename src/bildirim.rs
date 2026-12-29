//! Geri bildirim: Seher'in içinden proje sahibinin Google tablosuna gider (`araclar/geri_bildirim.gs`).
//! Gönderilemezse aynı mesaj GitHub'ın yeni issue sayfasında açılabilir.

use crate::{ag, guncelle, kayit, sistem};
use std::sync::{Arc, Mutex};

pub const TURLER: [&str; 3] = ["Hata", "Öneri", "Soru"];
/// Betiğin kabul ettiği en uzun mesaj.
pub const EN_UZUN: usize = 4000;
/// Tarayıcıya verilen adres bundan uzun olmaz; Windows daha uzununu açmayabilir.
const ADRES_SINIRI: usize = 2000;

#[derive(Clone, PartialEq, Debug, Default)]
pub enum Hal {
    #[default]
    Bos,
    Gidiyor,
    Gitti,
    Olmadi(String),
}

#[derive(Clone, Default)]
pub struct Bildirim {
    pub tur: usize,
    pub mesaj: String,
    pub iletisim: String,
    /// Kullanıcı istemediyse boş.
    pub kayit: String,
}

#[derive(Default)]
pub struct Gonderim(Arc<Mutex<Hal>>);

impl Gonderim {
    pub fn hal(&self) -> Hal {
        self.0.lock().map(|h| h.clone()).unwrap_or_default()
    }
    pub fn sifirla(&self) {
        yaz(&self.0, Hal::Bos);
    }
    pub fn gonder(&self, b: Bildirim) {
        if self.hal() == Hal::Gidiyor {
            return;
        }
        yaz(&self.0, Hal::Gidiyor);
        let hal = self.0.clone();
        std::thread::spawn(move || {
            let ilk = guncelle::bildirim_adresi();
            let mut s = yolla(&ilk, &b);
            if s.is_err() {
                // Adres sonradan değişmiş olabilir; son sürümün bilgisinden yenisine bakılır.
                let yeni = guncelle::bildirim_adresini_yenile();
                if yeni != ilk {
                    s = yolla(&yeni, &b);
                }
            }
            kayit::yaz(match &s {
                Ok(()) => "Geri bildirim gitti".to_string(),
                Err(h) => format!("SORUN: Geri bildirim gitmedi: {h}"),
            });
            yaz(&hal, s.map_or_else(Hal::Olmadi, |()| Hal::Gitti));
        });
    }
}

fn yaz(hal: &Mutex<Hal>, yeni: Hal) {
    if let Ok(mut h) = hal.lock() {
        *h = yeni;
    }
}

fn surum() -> String {
    format!("Seher {}, {}", env!("CARGO_PKG_VERSION"), sistem::surum())
}

fn yolla(adres: &str, b: &Bildirim) -> Result<(), String> {
    if adres.is_empty() {
        return Err("bu derlemede gönderme adresi yok".into());
    }
    let y = ag::gonder(adres, &[
        ("uygulama", "seher"), ("tur", TURLER[b.tur.min(2)]), ("mesaj", &b.mesaj),
        ("iletisim", &b.iletisim), ("surum", &surum()), ("kayit", &b.kayit),
    ])?;
    match y.as_str() {
        "TAMAM" => Ok(()),
        "DOLU" => Err("bugünlük sınır doldu".into()),
        "MESGUL" => Err("sunucu meşgul".into()),
        _ => Err("sunucu mesajı kabul etmedi".into()),
    }
}

/// Mesajı GitHub'ın yeni issue sayfasında açar. Kullanıcı orada onaylamadan bir şey gönderilmez.
pub fn githubda_ac(b: &Bildirim) {
    sistem::ac(&github_adresi(b));
}

fn github_adresi(b: &Bildirim) -> String {
    let satirlar: Vec<&str> = b.kayit.lines().collect();
    let harfler: Vec<char> = b.mesaj.chars().collect();
    let adres = |harf: usize, satir: usize| {
        let mut govde = format!("{}\n\n{}", harfler[..harf].iter().collect::<String>(), surum());
        if satir > 0 {
            govde += &format!("\n\n```\n{}\n```", satirlar[satirlar.len() - satir..].join("\n"));
        }
        // İletişim bilgisi eklenmez; issue herkese açıktır.
        format!("{}/issues/new?title={}&body={}", guncelle::DEPO, ag::kodla(&format!("{}: ", TURLER[b.tur.min(2)])), ag::kodla(&govde))
    };
    // Önce kayıt satırlarından, gerekirse mesajın sonundan kısılır.
    (0..=satirlar.len()).rev().map(|n| adres(harfler.len(), n))
        .chain((0..harfler.len()).rev().step_by(50).map(|n| adres(n, 0)))
        .find(|a| a.len() <= ADRES_SINIRI).unwrap_or_else(|| adres(0, 0))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn github_adresi_sigar() {
        let kayit = "2026-12-29 10:21:05  SORUN: Ses aygıtı açılamadı\n".repeat(20);
        let b = Bildirim { tur: 0, mesaj: "Ses çalmadı".into(), iletisim: "gizli@example.com".into(), kayit };
        let a = github_adresi(&b);
        assert!(a.len() <= ADRES_SINIRI && a.contains("Ses%20ayg%C4%B1t%C4%B1") && a.contains("Ses%20%C3%A7almad%C4%B1"), "{a}");
        assert!(!a.contains([' ', '\n', '`', 'ı']) && !a.contains("gizli"));
        let uzun = Bildirim { tur: 1, mesaj: "ğ".repeat(3000), ..Default::default() };
        let a = github_adresi(&uzun);
        assert!(a.contains("title=%C3%96neri%3A%20") && (1500..=ADRES_SINIRI).contains(&a.len()));
    }

    /// Ağ ister ve gerçekten gönderir: `SEHER_AG=1 cargo test`.
    #[test]
    fn gider() {
        if std::env::var("SEHER_AG").is_ok() {
            let b = Bildirim { tur: 2, mesaj: "Deneme: ığüşöç & = + %\n\"ikinci satır\"".into(), ..Default::default() };
            assert_eq!(yolla(&guncelle::bildirim_adresi(), &b), Ok(()));
        }
    }
}

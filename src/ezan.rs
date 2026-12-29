//! Ezan kayıtları programa gömülü değildir; `veri/ezanlar.json` içindeki adresten istenince iner.

use crate::{ag, kayit};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use tinyjson::JsonValue;

pub struct Ezan {
    pub ad: String,
    pub okuyan: String,
    pub sure: u32,
    pub boyut: u64,
    adres: String,
}

impl Ezan {
    pub fn dosya(&self) -> String {
        let ad = if self.okuyan.is_empty() { self.ad.clone() } else { format!("{}, {}", self.ad, self.okuyan) };
        format!("{ad}.mp3")
    }
    /// "sesler" klasörüne göre yolu; ayar dosyasında bu tutulur.
    pub fn anahtar(&self) -> String {
        format!("ezan/{}", self.dosya())
    }
}

pub fn liste() -> &'static [Ezan] {
    static L: OnceLock<Vec<Ezan>> = OnceLock::new();
    L.get_or_init(|| {
        let j: JsonValue = include_str!("../veri/ezanlar.json").parse().expect("ezanlar.json");
        let l: &Vec<JsonValue> = j.get().expect("liste");
        l.iter().map(|e| {
            let yazi = |a: &str| e[a].get::<String>().cloned().unwrap_or_default();
            let sayi = |a: &str| e[a].get::<f64>().copied().unwrap_or_default();
            Ezan { ad: yazi("ad"), okuyan: yazi("okuyan"), sure: sayi("sure") as u32, boyut: sayi("boyut") as u64, adres: yazi("adres") }
        }).collect()
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hal {
    Iniyor,
    Indi,
    Olmadi,
}

/// Süren bir indirme.
pub struct Indirme {
    hal: Arc<Mutex<Hal>>,
    gecici: PathBuf,
    boyut: u64,
}

impl Indirme {
    pub fn hal(&self) -> Hal {
        self.hal.lock().map_or(Hal::Olmadi, |h| *h)
    }
    pub fn yuzde(&self) -> u64 {
        std::fs::metadata(&self.gecici).map_or(0, |m| m.len() * 100 / self.boyut.max(1)).min(99)
    }
}

/// Kaydı arka planda indirir. Dosya ancak tamamı inince kendi adını alır.
pub fn indir(e: &Ezan, klasor: &Path) -> Indirme {
    let hedef = klasor.join(e.anahtar());
    let gecici = hedef.with_extension("iniyor");
    let i = Indirme { hal: Arc::new(Mutex::new(Hal::Iniyor)), gecici: gecici.clone(), boyut: e.boyut };
    let (hal, adres, boyut) = (i.hal.clone(), e.adres.clone(), e.boyut);
    std::thread::spawn(move || {
        if let Some(k) = hedef.parent() {
            let _ = std::fs::create_dir_all(k);
        }
        let sonuc = ag::getir(&adres, &gecici)
            .and_then(|()| match std::fs::metadata(&gecici) {
                Ok(m) if m.len() == boyut => Ok(()),
                _ => Err("dosyanın boyutu tutmadı".into()),
            })
            .and_then(|()| std::fs::rename(&gecici, &hedef).map_err(|h| h.to_string()));
        let ad = hedef.file_name().unwrap_or_default().to_string_lossy().into_owned();
        kayit::yaz(match &sonuc {
            Ok(()) => format!("Ezan indi: {ad}"),
            Err(h) => format!("SORUN: Ezan inmedi: {ad}: {h}"),
        });
        let oldu = sonuc.is_ok();
        if !oldu {
            let _ = std::fs::remove_file(&gecici);
        }
        if let Ok(mut h) = hal.lock() {
            *h = if oldu { Hal::Indi } else { Hal::Olmadi };
        }
    });
    i
}

/// Yarım kalmış indirmeleri siler; program kapanırken yarıda kalmış olabilir.
pub fn temizle(klasor: &Path) {
    for d in std::fs::read_dir(klasor.join("ezan")).into_iter().flatten().flatten() {
        if d.path().extension().is_some_and(|u| u == "iniyor") {
            let _ = std::fs::remove_file(d.path());
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn liste_tam() {
        let l = liste();
        assert_eq!(l.len(), 14);
        for e in l {
            assert!(e.adres.starts_with("https://") && e.sure > 60 && e.boyut > 500_000, "{}", e.ad);
            assert!(!e.dosya().contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|']), "{}", e.dosya());
        }
        let adlar: std::collections::HashSet<_> = l.iter().map(Ezan::dosya).collect();
        assert_eq!(adlar.len(), l.len());
    }

    /// Ağ ister: `SEHER_AG=1 cargo test`.
    #[test]
    fn iner() {
        if std::env::var("SEHER_AG").is_err() {
            return;
        }
        let d = std::env::temp_dir().join(format!("seher-ezan-{}", std::process::id()));
        let e = &liste()[4];
        let i = indir(e, &d);
        while i.hal() == Hal::Iniyor {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert_eq!(i.hal(), Hal::Indi);
        assert_eq!(crate::ses::suresi(&d.join(e.anahtar())), Some(e.sure));
        std::fs::remove_dir_all(d).unwrap();
    }
}

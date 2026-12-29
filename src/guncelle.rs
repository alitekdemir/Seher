//! Yeni sürüm denetimi ve Windows'ta kendi kendini güncelleme.
//!
//! Her yayında GitHub'a `surum.json` konur: sürüm, yenilikler, exe'nin adresi, boyutu ve SHA-256 özeti.
//! Güncellemede eski exe kenara alınır, yenisi yerine konup açılır. Yenisi açıldığını bildirmezse eskisi geri konur.

use crate::{ag, kayit};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tinyjson::JsonValue;

pub const DEPO: &str = "https://github.com/alitekdemir/Seher";
pub const GUN_SN: i64 = 86_400;
/// Geri bildirimi alan Google betiği. Depoda durmaz, derlerken `build.rs` verir. `yayin.yml` bunu `surum.json` içine de yazar;
/// adres değişirse eski sürümler oradan öğrenir.
const BILDIRIM_ADRESI: &str = env!("SEHER_BILDIRIM");
const BILDIRIM_BASI: &str = "https://script.google.com/macros/s/";
static BILDIRIM: Mutex<String> = Mutex::new(String::new());

pub fn bildirim_adresi() -> String {
    BILDIRIM.lock().ok().filter(|b| !b.is_empty()).map_or(BILDIRIM_ADRESI.into(), |b| b.clone())
}
/// Son sürümün bilgisine bakıp adresi yeniler.
pub fn bildirim_adresini_yenile() -> String {
    let gecici = std::env::temp_dir().join(format!("seher-{}.surum", std::process::id()));
    if ag::getir(&surum_adresi(), &gecici).is_ok() {
        std::fs::read_to_string(&gecici).ok().and_then(|m| oku(&m));
    }
    let _ = std::fs::remove_file(&gecici);
    bildirim_adresi()
}
fn surum_adresi() -> String {
    format!("{DEPO}/releases/latest/download/surum.json")
}

pub fn indirme_sayfasi() -> String {
    format!("{DEPO}/releases/latest")
}

#[derive(Clone, PartialEq, Debug)]
pub struct Yeni {
    pub surum: String,
    pub notlar: String,
    adres: String,
    boyut: u64,
    ozet: String,
}

#[cfg_attr(not(windows), allow(dead_code))] // yalnız Windows kendini günceller
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Hal {
    #[default]
    Bos,
    Denetleniyor,
    Guncel,
    Var(Yeni),
    Iniyor(Yeni),
    /// İndi ve doğrulandı; exe değiştirilebilir.
    Indi(Yeni),
    /// Neden; yeni sürüm biliniyorsa o da.
    Olmadi(String, Option<Yeni>),
}

#[derive(Default)]
pub struct Guncelleme {
    hal: Arc<Mutex<Hal>>,
    /// Sunucudan son yanıt alınan an.
    son: Arc<Mutex<i64>>,
}

impl Guncelleme {
    pub fn hal(&self) -> Hal {
        self.hal.lock().map(|h| h.clone()).unwrap_or_default()
    }
    pub fn hali_ayarla(&self, h: Hal) {
        yaz(&self.hal, h);
    }
    pub fn son(&self) -> i64 {
        self.son.lock().map_or(0, |s| *s)
    }
    pub fn mesgul(&self) -> bool {
        matches!(self.hal(), Hal::Denetleniyor | Hal::Iniyor(_) | Hal::Indi(_))
    }

    pub fn denetle(&self, dizin: &Path) {
        if self.mesgul() {
            return;
        }
        self.hali_ayarla(Hal::Denetleniyor);
        let (hal, son, gecici) = (self.hal.clone(), self.son.clone(), dizin.join("seher.surum"));
        std::thread::spawn(move || {
            let sonuc = ag::getir(&surum_adresi(), &gecici)
                .and_then(|()| std::fs::read_to_string(&gecici).map_err(|h| h.to_string()))
                .and_then(|m| oku(&m).ok_or_else(|| "sürüm bilgisi anlaşılamadı".into()));
            let _ = std::fs::remove_file(&gecici);
            if let (Ok(_), Ok(mut s)) = (&sonuc, son.lock()) {
                *s = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
            }
            yaz(&hal, match sonuc {
                Ok(y) if yeni_mi(&y.surum, env!("CARGO_PKG_VERSION")) => {
                    kayit::yaz(format!("Yeni sürüm var: {}", y.surum));
                    Hal::Var(y)
                }
                Ok(_) => Hal::Guncel,
                Err(h) => {
                    kayit::yaz(format!("Yeni sürüm denetlenemedi: {h}"));
                    Hal::Olmadi(format!("Yeni sürüm denetlenemedi: {h}."), None)
                }
            });
        });
    }

    /// Yeni exe'yi eskisinin yanına indirir ve doğrular.
    #[cfg(windows)]
    pub fn indir(&self) {
        let (Hal::Var(y) | Hal::Olmadi(_, Some(y))) = self.hal() else { return };
        self.hali_ayarla(Hal::Iniyor(y.clone()));
        kayit::yaz(format!("Güncelleme başladı: {} -> {}", env!("CARGO_PKG_VERSION"), y.surum));
        let hal = self.hal.clone();
        std::thread::spawn(move || {
            let gecici = yollar().yeni;
            let sonuc = std::fs::write(&gecici, "").map_err(|_| "bu klasöre yazılamıyor".to_string())
                .and_then(|()| ag::getir(&y.adres, &gecici))
                .and_then(|()| dogrula(&gecici, &y));
            yaz(&hal, match sonuc {
                Ok(()) => Hal::Indi(y),
                Err(h) => {
                    let _ = std::fs::remove_file(&gecici);
                    kayit::yaz(format!("SORUN: Yeni sürüm indirilemedi: {h}"));
                    Hal::Olmadi(format!("Yeni sürüm indirilemedi: {h}. Eski sürüm çalışmaya devam ediyor."), Some(y))
                }
            });
        });
    }

    pub fn yuzde(&self) -> u64 {
        match self.hal() {
            Hal::Iniyor(y) => std::fs::metadata(yollar().yeni).map_or(0, |m| m.len() * 100 / y.boyut.max(1)).min(99),
            _ => 0,
        }
    }
}

fn yaz(hal: &Mutex<Hal>, yeni: Hal) {
    if let Ok(mut h) = hal.lock() {
        *h = yeni;
    }
}

fn oku(metin: &str) -> Option<Yeni> {
    let j: JsonValue = metin.parse().ok()?;
    let j: &std::collections::HashMap<String, JsonValue> = j.get()?;
    let yazi = |ad: &str| j.get(ad).and_then(|x| x.get::<String>()).cloned();
    if let (Some(a), Ok(mut b)) = (yazi("geri_bildirim").filter(|a| a.starts_with(BILDIRIM_BASI)), BILDIRIM.lock()) {
        *b = a;
    }
    let y = Yeni {
        surum: yazi("surum")?,
        notlar: yazi("notlar").unwrap_or_default(),
        adres: yazi("adres")?,
        boyut: *j.get("boyut")?.get::<f64>()? as u64,
        ozet: yazi("sha256")?.to_lowercase(),
    };
    // Yalnız kendi depomuzdan inen dosya kabul edilir.
    (parcala(&y.surum).is_some() && y.adres.starts_with(&format!("{DEPO}/releases/download/")) && y.ozet.len() == 64).then_some(y)
}

fn parcala(s: &str) -> Option<[u32; 3]> {
    let l: Vec<u32> = s.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    l.try_into().ok()
}
fn yeni_mi(oteki: &str, bizim: &str) -> bool {
    matches!((parcala(oteki), parcala(bizim)), (Some(o), Some(b)) if o > b)
}

#[cfg_attr(not(windows), allow(dead_code))] // yalnız Windows kendini günceller
pub struct Yollar {
    pub exe: PathBuf,
    pub yeni: PathBuf,
    pub eski: PathBuf,
}
pub fn yollar() -> Yollar {
    let exe = std::env::current_exe().unwrap_or_default();
    Yollar { yeni: exe.with_extension("yeni"), eski: exe.with_extension("eski"), exe }
}

/// Önceki güncellemeden kalan dosyaları siler. Eski program tam kapanana kadar exe'si silinemez; bir süre dener.
pub fn temizle() {
    let y = yollar();
    let _ = std::fs::remove_file(&y.yeni);
    if y.eski.exists() {
        std::thread::spawn(move || {
            for _ in 0..40 {
                if std::fs::remove_file(&y.eski).is_ok() {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        });
    }
}

#[cfg(windows)]
fn dogrula(yol: &Path, y: &Yeni) -> Result<(), String> {
    let b = std::fs::read(yol).map_err(|h| h.to_string())?;
    if b.len() as u64 != y.boyut {
        return Err("dosya eksik indi".into());
    }
    if !b.starts_with(b"MZ") || crate::sistem::sha256(&b).as_deref() != Some(y.ozet.as_str()) {
        return Err("dosya doğrulanamadı".into());
    }
    Ok(())
}

#[cfg(windows)]
pub use gecis::Gecis;

/// Exe'nin değiştirilmesi ve yeni sürümün açılmasının beklenmesi.
#[cfg(windows)]
mod gecis {
    use super::*;
    use std::process::{Child, Command};
    use std::time::{Duration, Instant};

    pub struct Gecis {
        cocuk: Child,
        yollar: Yollar,
        isaret: PathBuf,
        bas: Instant,
    }

    /// Virüs tarayıcı yeni inen dosyayı kısa süre tutabilir; birkaç kez dener.
    fn tasi(a: &Path, b: &Path) -> std::io::Result<()> {
        let mut s = std::fs::rename(a, b);
        for _ in 0..10 {
            if s.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(200));
            s = std::fs::rename(a, b);
        }
        s
    }

    impl Gecis {
        /// Çağrılmadan önce tek kopya kilidi bırakılmış olmalıdır.
        pub fn basla(dizin: &Path) -> Result<Self, String> {
            let y = yollar();
            let isaret = dizin.join("seher.acildi");
            let _ = std::fs::remove_file(&isaret);
            let _ = std::fs::remove_file(&y.eski);
            tasi(&y.exe, &y.eski).map_err(|h| format!("eski dosya taşınamadı: {h}"))?;
            if let Err(h) = tasi(&y.yeni, &y.exe) {
                let _ = tasi(&y.eski, &y.exe);
                return Err(format!("yeni dosya yerine konamadı: {h}"));
            }
            match Command::new(&y.exe).arg("--guncellendi").spawn() {
                Ok(cocuk) => Ok(Gecis { cocuk, yollar: y, isaret, bas: Instant::now() }),
                Err(h) => {
                    let _ = tasi(&y.exe, &y.yeni);
                    let _ = tasi(&y.eski, &y.exe);
                    Err(format!("yeni sürüm başlatılamadı: {h}"))
                }
            }
        }

        /// Yeni sürüm açıldıysa doğru, açılamadıysa yanlış; henüz belli değilse boş.
        pub fn sonuc(&mut self) -> Option<bool> {
            if std::fs::remove_file(&self.isaret).is_ok() {
                Some(true)
            } else if matches!(self.cocuk.try_wait(), Ok(Some(_))) || self.bas.elapsed() > Duration::from_secs(20) {
                Some(false)
            } else {
                None
            }
        }

        pub fn geri_al(mut self) {
            let _ = self.cocuk.kill();
            let _ = self.cocuk.wait();
            let y = &self.yollar;
            if tasi(&y.exe, &y.yeni).is_ok() {
                let _ = tasi(&y.eski, &y.exe);
                let _ = std::fs::remove_file(&y.yeni);
            }
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn surum_karsilastirma() {
        assert!(yeni_mi("2.4.1", "2.4.0") && yeni_mi("2.10.0", "2.9.9") && yeni_mi("3.0.0", "2.9.9"));
        assert!(!yeni_mi("2.4.0", "2.4.0") && !yeni_mi("2.3.9", "2.4.0") && !yeni_mi("2.5", "2.4.0") && !yeni_mi("v2.5.0", "2.4.0"));
    }

    #[test]
    fn surum_bilgisi_okunur() {
        let m = |adres: &str, ozet: &str| format!(r#"{{"surum":"9.0.0","notlar":"- **Bir** şey","adres":"{adres}","boyut":123,"sha256":"{ozet}"}}"#);
        let (adres, ozet) = (format!("{DEPO}/releases/download/v9.0.0/Seher-Portable-x64.exe"), "AB".repeat(32));
        let y = oku(&m(&adres, &ozet)).unwrap();
        assert_eq!((y.surum.as_str(), y.boyut, y.ozet.as_str()), ("9.0.0", 123, "ab".repeat(32).as_str()));
        assert_eq!(oku(&m("https://example.com/a.exe", &ozet)), None);
        assert_eq!(oku(&m(&adres, "ab")), None);
        assert_eq!(oku("<html>"), None);
        assert!(BILDIRIM_ADRESI.is_empty() || BILDIRIM_ADRESI.starts_with(BILDIRIM_BASI) && BILDIRIM_ADRESI.ends_with("/exec"));
        oku(&m(&adres, &ozet).replace("{\"surum", "{\"geri_bildirim\":\"https://example.com/x\",\"surum"));
        assert_eq!(bildirim_adresi(), BILDIRIM_ADRESI);
        oku(&m(&adres, &ozet).replace("{\"surum", "{\"geri_bildirim\":\"https://script.google.com/macros/s/X/exec\",\"surum"));
        assert_eq!(bildirim_adresi(), "https://script.google.com/macros/s/X/exec");
        BILDIRIM.lock().unwrap().clear();
    }
}

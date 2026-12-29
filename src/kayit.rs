//! `seher.log`: olan bitenin kısa kaydı. Bilgisayarda kalır; konum yazılmaz, kendiliğinden gönderilmez.

use crate::{sistem, vakit};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const EN_COK: u64 = 256 * 1024;
const COKTU: &str = "ÇÖKTÜ: ";

static YOL: OnceLock<PathBuf> = OnceLock::new();
/// Genel sayfasında gösterilen son sorun.
static SORUN: Mutex<String> = Mutex::new(String::new());

pub fn baslat(dizin: &Path) {
    let yol = dizin.join("seher.log");
    if std::fs::metadata(&yol).is_ok_and(|m| m.len() > EN_COK) {
        let _ = std::fs::write(&yol, son_yarisi(&oku(&yol)));
    }
    // Çöken program "Kapandı" yazamaz; son satır çökmenin kendisidir.
    if let Some(m) = son_cokme(&oku(&yol)) {
        sorunu_ayarla(m);
    }
    let _ = YOL.set(yol);
    std::panic::set_hook(Box::new(|p| {
        let neden = p.payload().downcast_ref::<&str>().map(|s| s.to_string())
            .or_else(|| p.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        yaz(format!("{COKTU}{neden} ({})", p.location().map(|l| format!("{}:{}", l.file().replace('\\', "/"), l.line())).unwrap_or_default()));
    }));
    yaz(format!("Seher {} açıldı, {}", env!("CARGO_PKG_VERSION"), sistem::surum()));
}

fn son_cokme(kayit: &str) -> Option<String> {
    let (zaman, neden) = kayit.lines().last()?.split_once(COKTU)?;
    Some(format!("Seher son seferinde beklenmedik biçimde kapandı ({}). Nedeni: {neden}", zaman.trim()))
}
fn oku(yol: &Path) -> String {
    std::fs::read(yol).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}
fn son_yarisi(s: &str) -> &str {
    let mut orta = s.len() / 2;
    while !s.is_char_boundary(orta) {
        orta += 1;
    }
    s[orta..].split_once('\n').map_or("", |k| k.1)
}

pub fn yaz(metin: impl AsRef<str>) {
    let Some(yol) = YOL.get() else { return };
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    let (y, a, g) = vakit::tarih(vakit::yerel_gun(t));
    let sn = (t + vakit::DILIM_SN).rem_euclid(86_400);
    let satir = format!("{y}-{a:02}-{g:02} {:02}:{:02}:{:02}  {}\n", sn / 3600, sn / 60 % 60, sn % 60, metin.as_ref().replace(['\r', '\n'], " "));
    if let Ok(mut d) = std::fs::OpenOptions::new().create(true).append(true).open(yol) {
        let _ = d.write_all(satir.as_bytes());
    }
}

/// Kayda yazar, Genel sayfasında da gösterir.
pub fn sorun(metin: impl Into<String>) {
    let m = metin.into();
    yaz(format!("SORUN: {m}"));
    sorunu_ayarla(m);
}
fn sorunu_ayarla(m: String) {
    if let Ok(mut s) = SORUN.lock() {
        *s = m;
    }
}
pub fn son_sorun() -> String {
    SORUN.lock().map(|s| s.clone()).unwrap_or_default()
}

pub fn ac() {
    if let Some(y) = YOL.get() {
        sistem::ac(&y.display().to_string());
    }
}

/// Geri bildirime eklenen son satırlar.
pub fn son_satirlar() -> String {
    let k = YOL.get().map(|y| oku(y)).unwrap_or_default();
    let l: Vec<&str> = k.lines().collect();
    l[l.len().saturating_sub(20)..].join("\n")
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn cokme_kaydedilir() {
        let d = std::env::temp_dir().join(format!("seher-kayit-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        baslat(&d);
        let _ = std::thread::spawn(|| panic!("deneme\nçökmesi")).join();
        let _ = std::panic::take_hook();
        // Aynı anda koşan öteki testler de kayda yazabilir; satır sırasına bakılmaz.
        let kayit = oku(&d.join("seher.log"));
        let satir = kayit.lines().find(|s| s.contains(COKTU)).unwrap_or_else(|| panic!("çökme yazılmamış: {kayit}"));
        assert!(satir.contains("  ÇÖKTÜ: deneme çökmesi (src/kayit.rs:"), "{satir}");
        let m = son_cokme(satir).unwrap();
        assert!(m.contains("beklenmedik") && m.contains("deneme çökmesi"), "{m}");
        assert_eq!(son_cokme("2026-12-29 11:00:00  Kapandı\n"), None);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn kayit_kisalir() {
        assert_eq!(son_yarisi("bir\niki\nüç\ndört\n"), "dört\n");
        assert_eq!(son_yarisi(""), "");
    }
}

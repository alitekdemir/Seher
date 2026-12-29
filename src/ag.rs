//! İnternetten dosya indirme ve form gönderme. Windows 10'dan beri, macOS'ta ve çoğu Linux'ta bulunan curl
//! kullanılır; programa ağ kodu eklenmez. Veri, dosya adı yerine boruyla verilip alınır: adında Türkçe harf olan
//! klasörlerde de çalışsın.

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

fn curl(secenekler: &[&str], adres: &str) -> Command {
    let mut k = if cfg!(windows) {
        let w = std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
        Command::new(PathBuf::from(w).join("System32").join("curl.exe"))
    } else {
        Command::new("curl")
    };
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut k, 0x0800_0000); // konsol penceresi açılmasın
    k.args(["-fsSL", "--proto", "=https", "--connect-timeout", "15"]).args(secenekler).arg(adres)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    k
}

fn sonuc(s: std::io::Result<ExitStatus>) -> Result<(), String> {
    match s {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(match s.code() {
            Some(5 | 6 | 7 | 28 | 35) => "internete ulaşılamadı".into(),
            Some(22) => "sayfa sunucuda bulunamadı".into(),
            Some(23) => "diske yazılamadı".into(),
            k => format!("bağlantı yarıda kesildi, curl {}", k.unwrap_or(-1)),
        }),
        Err(h) => Err(format!("curl çalışmadı: {h}")),
    }
}

/// `adres`i `hedef` dosyasına indirir. Olmazsa nedenini döndürür.
pub fn getir(adres: &str, hedef: &Path) -> Result<(), String> {
    let dosya = File::create(hedef).map_err(|h| format!("dosya yazılamadı: {h}"))?;
    sonuc(curl(&["--speed-limit", "500", "--speed-time", "30"], adres).stdout(dosya).status())
}

/// Form alanlarını gönderir, sunucunun yanıtını döndürür.
pub fn gonder(adres: &str, alanlar: &[(&str, &str)]) -> Result<String, String> {
    let govde = alanlar.iter().map(|(ad, deger)| format!("{ad}={}", kodla(deger))).collect::<Vec<_>>().join("&");
    // "@-": gövde standart girdiden okunur.
    let mut c = curl(&["--max-time", "45", "--data-binary", "@-"], adres)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(|h| format!("curl çalışmadı: {h}"))?;
    if let Some(mut g) = c.stdin.take() {
        let _ = g.write_all(govde.as_bytes()); // kapanınca curl gövdenin bittiğini anlar
    }
    let o = c.wait_with_output().map_err(|h| h.to_string())?;
    sonuc(Ok(o.status))?;
    Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
}

/// Adreste ve formda kullanılan yüzdeli yazım.
pub fn kodla(s: &str) -> String {
    s.bytes().map(|b| match b {
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        _ => format!("%{b:02X}"),
    }).collect()
}

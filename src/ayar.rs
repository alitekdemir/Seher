//! `seher.json`: ayarların okunması ve yazılması. Eksik ya da geçersiz alan varsayılanla dolar.

use crate::yerlesim::{Yer, BAS, EKRAN_ALTI, ORTA, SERBEST, SON};
use crate::{renk, ses};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tinyjson::JsonValue;

pub const TARZ_SAYISI: usize = 8;
pub const CIZGI: i32 = 6;
pub const HALKA: i32 = 7;

#[derive(Clone, PartialEq, Debug)]
pub struct Ayar {
    pub il: String,
    pub ilce: String,
    /// 0 Dolgu, 1 Çerçeve, 2 Alt çizgi, 3 Su seviyesi, 4 Kum saati, 5 Rakam, 6 Kenar çizgisi, 7 Halka
    pub tarz: i32,
    pub dikey: bool,
    pub saniye: bool,
    /// Doğruysa ilerleme dolar, değilse boşalır.
    pub dolsun: bool,
    pub boy: f64,
    /// Halka tarzı. İçerik: 0 süre, 1 dakika, 2 yalnız halka. Zemin: 0 koyu, 1 açık, 2 sistem.
    pub halka_icerik: i32,
    pub halka_zemin: i32,
    /// Kenar çizgisi: ekranı baştan başa geçer; değilse `cubuk_uzunluk` kadardır. Ölçüler mantıksal piksel.
    pub cizgi_tam: bool,
    pub cubuk_uzunluk: i32,
    pub cubuk_kalinlik: i32,
    /// Ayarlar penceresi: 0 açık, 1 koyu, 2 sistem.
    pub tema: i32,
    /// Üç kademenin rengi (0xRRGGBB): normal, yaklaşıyor, az kaldı.
    pub renkler: [u32; 3],
    /// Yaklaşıyor ve az kaldı kademelerinin başladığı dakika.
    pub esik: [i32; 2],
    /// Vakit girince tıklanana kadar bekler, 10 dakika sonra bir kez daha hatırlatır.
    pub onay: bool,
    /// Tam ekranda kısa bilgi çıksın; değilse Seher orada hiç görünmez.
    pub vakitte_gorun: bool,
    /// Bilginin görünüşü: bant yerine kapsül, vakit adı yerine geri sayım, siyah yerine kademe rengi.
    pub bilgi_kapsul: bool,
    pub bilgi_sayac: bool,
    pub bilgi_renkli: bool,
    /// Bütün vakitlerin sesi; anahtarın biçimi `ses.rs` başında.
    pub ses: String,
    /// Doğruysa `ses` yerine her vaktin kendi sesi: imsak, öğle, ikindi, akşam, yatsı.
    pub vakte_gore: bool,
    pub vakit_sesleri: [String; 5],
    /// Sağ tık menüsündeki "Sesi kapat"; seçili sesleri değiştirmez.
    pub ses_kapali: bool,
    pub duzey: i32,
    pub az_kalinca: bool,
    /// Ses çalan vakitler: imsak, güneş, öğle, ikindi, akşam, yatsı.
    pub sesli_vakitler: [bool; 6],
    pub ustte: bool,
    /// Bildirim alanında simge.
    pub tepsi: bool,
    /// Menü çubuğundaki simgenin yanında kalan süre (macOS).
    pub menu_suresi: bool,
    /// Yeni sürüm günde bir kez denetlensin.
    pub surum_denetle: bool,
    /// Her tarzın kendi yeri. Hiç seçilmemiş tarzda boştur; bkz. `tarzi_sec`.
    pub yerler: [Option<Yer>; TARZ_SAYISI],
}

impl Default for Ayar {
    fn default() -> Self {
        Ayar {
            il: "İstanbul".into(),
            ilce: "Merkez".into(),
            tarz: 0,
            dikey: false,
            saniye: true,
            dolsun: false,
            boy: 1.0,
            halka_icerik: 0,
            halka_zemin: 2,
            cizgi_tam: true,
            cubuk_uzunluk: 640,
            cubuk_kalinlik: 3,
            tema: 2,
            renkler: renk::PLANLAR[0].2,
            esik: [45, 15],
            onay: true,
            vakitte_gorun: true,
            bilgi_kapsul: false,
            bilgi_sayac: false,
            bilgi_renkli: true,
            ses: ses::KISA[0].anahtar.into(),
            vakte_gore: false,
            vakit_sesleri: std::array::from_fn(|_| ses::KISA[0].anahtar.into()),
            ses_kapali: false,
            duzey: 60,
            az_kalinca: false,
            sesli_vakitler: [false, false, true, true, true, true],
            ustte: true,
            tepsi: true,
            menu_suresi: true,
            surum_denetle: true,
            yerler: [None; TARZ_SAYISI],
        }
    }
}

/// Alan listesi tek yerde: hem okuma hem yazma buradan üretilir.
macro_rules! alanlar {
    ($m:ident, $a:expr) => {
        $m!($a, il); $m!($a, ilce); $m!($a, tarz); $m!($a, dikey); $m!($a, saniye); $m!($a, dolsun);
        $m!($a, boy); $m!($a, cubuk_uzunluk); $m!($a, cubuk_kalinlik); $m!($a, tema); $m!($a, onay); $m!($a, vakitte_gorun); $m!($a, bilgi_kapsul); $m!($a, bilgi_sayac); $m!($a, bilgi_renkli);
        $m!($a, ses); $m!($a, vakte_gore); $m!($a, vakit_sesleri); $m!($a, ses_kapali); $m!($a, duzey); $m!($a, az_kalinca); $m!($a, sesli_vakitler); $m!($a, ustte);
        $m!($a, tepsi); $m!($a, menu_suresi); $m!($a, surum_denetle); $m!($a, halka_icerik); $m!($a, halka_zemin); $m!($a, cizgi_tam); $m!($a, yerler); $m!($a, renkler);
    };
}

trait Alan: Sized {
    fn oku(j: &JsonValue) -> Option<Self>;
    fn yaz(&self) -> String;
}
impl Alan for String {
    fn oku(j: &JsonValue) -> Option<Self> { j.get::<String>().cloned() }
    fn yaz(&self) -> String { JsonValue::from(self.clone()).stringify().unwrap_or_else(|_| "\"\"".into()) }
}
impl Alan for bool {
    fn oku(j: &JsonValue) -> Option<Self> { j.get::<bool>().copied() }
    fn yaz(&self) -> String { self.to_string() }
}
impl Alan for i32 {
    fn oku(j: &JsonValue) -> Option<Self> { j.get::<f64>().map(|x| *x as i32) }
    fn yaz(&self) -> String { self.to_string() }
}
impl Alan for f64 {
    fn oku(j: &JsonValue) -> Option<Self> { j.get::<f64>().copied() }
    fn yaz(&self) -> String { format!("{self:.2}") }
}

impl Alan for [String; 5] {
    fn oku(j: &JsonValue) -> Option<Self> {
        let l: Vec<String> = j.get::<Vec<JsonValue>>()?.iter().filter_map(String::oku).collect();
        l.try_into().ok()
    }
    fn yaz(&self) -> String { format!("[{}]", self.iter().map(Alan::yaz).collect::<Vec<_>>().join(", ")) }
}
impl Alan for [bool; 6] {
    fn oku(j: &JsonValue) -> Option<Self> {
        let l: Vec<bool> = j.get::<Vec<JsonValue>>()?.iter().filter_map(bool::oku).collect();
        l.try_into().ok()
    }
    fn yaz(&self) -> String { format!("{self:?}") }
}
impl Alan for [Option<Yer>; TARZ_SAYISI] {
    fn oku(j: &JsonValue) -> Option<Self> {
        // Yaslanma x, y; konum x, y; dikey mi.
        let l = j.get::<Vec<JsonValue>>()?;
        Some(std::array::from_fn(|i| {
            let [yas_x, yas_y, x, y, d] = sayilar(l.get(i))?;
            let mut yer = Yer { yas_x, yas_y, x, y, dikey: d == 1 };
            yer.duzelt();
            Some(yer)
        }))
    }
    fn yaz(&self) -> String {
        let l = self.map(|y| y.map_or("null".into(), |y| format!("[{}, {}, {}, {}, {}]", y.yas_x, y.yas_y, y.x, y.y, y.dikey as i32)));
        format!("[{}]", l.join(", "))
    }
}
impl Alan for [u32; 3] {
    fn oku(j: &JsonValue) -> Option<Self> {
        let l: Vec<u32> = j.get::<Vec<JsonValue>>()?.iter().filter_map(|x| renk::oku(x.get::<String>()?)).collect();
        l.try_into().ok()
    }
    fn yaz(&self) -> String { format!("[{}]", self.map(|c| format!("\"{}\"", renk::yaz(c))).join(", ")) }
}

fn sayilar<const N: usize>(j: Option<&JsonValue>) -> Option<[i32; N]> {
    let l: Vec<i32> = j?.get::<Vec<JsonValue>>()?.iter().filter_map(i32::oku).collect();
    l.try_into().ok()
}

impl Ayar {
    pub fn oku(kaynak: &str) -> Option<Ayar> {
        let j: JsonValue = kaynak.trim_start_matches('\u{feff}').parse().ok()?;
        let j = j.get::<HashMap<String, JsonValue>>()?;
        let mut a = Ayar::default();
        macro_rules! al { ($s:expr, $f:ident) => { if let Some(v) = j.get(stringify!($f)).and_then(Alan::oku) { $s.$f = v; } }; }
        alanlar!(al, a);
        // 2.1'e kadar renkler paletteki sırayla yazılıyordu.
        if let (None, Some(r)) = (j.get("renkler"), sayilar::<3>(j.get("renk"))) {
            a.renkler = r.map(|i| renk::PALET[i.clamp(0, 7) as usize].1);
        }
        if let Some(e) = sayilar(j.get("esik")) { a.esik = e; }
        // 2.4'e kadar imsak sesi, imsaka ayrı ses seçilmişse ya da gece sessizliği kapalıysa çalıyordu.
        if j.get("sesli_vakitler").is_none() {
            let gece_acik = j.get("gece_sessiz").and_then(bool::oku) == Some(false);
            a.sesli_vakitler[0] = gece_acik || a.vakte_gore && !a.vakit_sesleri[0].is_empty();
        }
        a.duzelt();
        if j.get("yerler").is_none() {
            let dogru = |ad| j.get(ad).and_then(bool::oku) == Some(true);
            a.eski_yeri_al(sayilar(j.get("konum")), dogru("sag"), dogru("alt"), dogru("orta_x"), dogru("orta_y"));
        }
        a.dikey = a.yer().dikey;
        Some(a)
    }

    /// 2.2'ye kadar bütün tarzların tek konumu vardı.
    fn eski_yeri_al(&mut self, konum: Option<[i32; 2]>, sag: bool, alt: bool, orta_x: bool, orta_y: bool) {
        let Some([x, y]) = konum else { return };
        let yas = |son, orta, v, uc| if son { uc } else if orta { ORTA } else if v == 0 { BAS } else { SERBEST };
        let mut yer = Yer { yas_x: yas(sag, orta_x, x, SON), yas_y: yas(alt, orta_y, y, EKRAN_ALTI), x, y, dikey: self.dikey };
        // Ekran boyundaki çizgi hem ortada hem uçta görünüyordu.
        self.cizgi_tam = self.tarz == CIZGI && (self.cubuk_uzunluk >= 1900 || if self.dikey { alt && orta_y } else { sag && orta_x });
        if self.cizgi_tam {
            *(if self.dikey { &mut yer.yas_y } else { &mut yer.yas_x }) = BAS;
            self.cubuk_uzunluk = Ayar::default().cubuk_uzunluk;
        }
        if self.tarz != CIZGI {
            self.cizgi_tam = true;
        }
        self.yerler[self.tarz as usize] = Some(yer);
    }

    pub fn yer(&self) -> Yer {
        self.yerler[self.tarz as usize].unwrap_or(if self.tarz == CIZGI { Yer::CIZGI } else { Yer { dikey: self.dikey, ..Yer::default() } })
    }
    /// Seçili tarzın yerini değiştirir; yön de yerle birlikte değişebilir.
    pub fn yeri_ayarla(&mut self, y: Yer) {
        self.yerler[self.tarz as usize] = Some(y);
        self.dikey = y.dikey;
    }
    /// Tarz son yerinde açılır. İlk kez seçilen tarz, çizgi değilse önceki tarzın yerini alır.
    pub fn tarzi_sec(&mut self, yeni: i32) {
        let onceki = self.yer();
        let cizgiden = self.tarz == CIZGI;
        self.yerler[self.tarz as usize] = Some(onceki);
        self.tarz = yeni;
        if self.yerler[yeni as usize].is_none() && yeni != CIZGI && !cizgiden {
            self.yerler[yeni as usize] = Some(onceki);
        } else if self.yerler[yeni as usize].is_none() {
            // Aynı ekranda kalsın.
            let ilk = if yeni == CIZGI { Yer::CIZGI } else { Yer::default() };
            self.yerler[yeni as usize] = Some(Yer { x: onceki.x, y: onceki.y, ..ilk });
        }
        self.dikey = self.yer().dikey;
    }

    /// Elle değiştirilmiş dosyadaki sınır dışı değerleri geçerli aralığa çeker.
    fn duzelt(&mut self) {
        self.tarz = self.tarz.clamp(0, TARZ_SAYISI as i32 - 1);
        self.halka_icerik = self.halka_icerik.clamp(0, 2);
        self.halka_zemin = self.halka_zemin.clamp(0, 2);
        self.tema = self.tema.clamp(0, 2);
        // 2.1'e kadarki yapay tonlar kalktı.
        if matches!(self.ses.as_str(), "ney" | "velveleli" | "kudum") { self.ses = ses::KISA[0].anahtar.into(); }
        self.boy = if self.boy.is_finite() { self.boy.clamp(0.8, 2.5) } else { 1.0 };
        self.cubuk_uzunluk = self.cubuk_uzunluk.clamp(60, 10_000);
        self.cubuk_kalinlik = self.cubuk_kalinlik.clamp(1, 16);
        self.duzey = self.duzey.clamp(0, 100);
        let ilk = self.esik[0].clamp(10, 90);
        self.esik = [ilk, self.esik[1].clamp(5, ilk - 5)];
        self.renkler = self.renkler.map(renk::okunur_yap);
    }

    pub fn yaz(&self) -> String {
        let mut s = String::from("{\n");
        macro_rules! ekle { ($s:expr, $f:ident) => { s += &format!("  \"{}\": {},\n", stringify!($f), $s.$f.yaz()); }; }
        alanlar!(ekle, self);
        s + &format!("  \"esik\": {:?}\n}}\n", self.esik)
    }

    pub fn yukle(yol: &Path) -> Ayar {
        let Ok(s) = std::fs::read_to_string(yol) else { return Ayar::default() };
        Ayar::oku(&s).unwrap_or_else(|| {
            // Bozuk dosyanın üstüne yazıp kullanıcının ayarını silme; kenara al.
            crate::kayit::sorun("Ayar dosyası okunamadı. Eskisi seher.bozuk.json adıyla saklandı, ayarlar varsayılana döndü.");
            let _ = std::fs::rename(yol, yol.with_extension("bozuk.json"));
            Ayar::default()
        })
    }

    pub fn kaydet(&self, yol: &Path) {
        let gecici = yol.with_extension("json.tmp");
        if std::fs::write(&gecici, self.yaz()).is_ok() && std::fs::rename(&gecici, yol).is_err() {
            // Hedef "salt okunur" işaretliyse Windows üstüne yazdırmaz; silip yeniden dene.
            if let Ok(m) = std::fs::metadata(yol) {
                let mut izin = m.permissions();
                #[allow(clippy::permissions_set_readonly_false)]
                izin.set_readonly(false);
                let _ = std::fs::set_permissions(yol, izin);
            }
            let _ = std::fs::rename(&gecici, yol);
        }
    }
}

/// Ayarların ve seslerin klasörü: programın yanı (taşınabilir). Oraya yazılamıyorsa kullanıcı klasörü.
pub fn dizin() -> PathBuf {
    #[cfg(target_os = "macos")]
    let pakette = crate::mac::pakette();
    #[cfg(not(target_os = "macos"))]
    let pakette = false;
    if let Some(d) = std::env::current_exe().ok().filter(|_| !pakette).and_then(|e| e.parent().map(Path::to_path_buf)) {
        let deneme = d.join("seher.deneme");
        if std::fs::write(&deneme, "").is_ok() {
            let _ = std::fs::remove_file(&deneme);
            return d;
        }
    }
    let ev = |ad: &str| PathBuf::from(std::env::var_os(ad).unwrap_or_default());
    let d = if cfg!(windows) {
        ev("APPDATA").join("Seher")
    } else if cfg!(target_os = "macos") {
        ev("HOME").join("Library/Application Support/Seher")
    } else {
        ev("HOME").join(".config/seher")
    };
    let _ = std::fs::create_dir_all(&d);
    d
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn yazilan_aynen_okunur() {
        let a = Ayar {
            ilce: "Tuhaf \"ad\"".into(), tarz: 6, dikey: true, boy: 1.3, halka_zemin: 1, cizgi_tam: false, tepsi: false, menu_suresi: false, surum_denetle: false,
            vakitte_gorun: false, bilgi_kapsul: true, bilgi_sayac: true, bilgi_renkli: false, sesli_vakitler: [true, false, true, false, true, false],
            yerler: std::array::from_fn(|i| (i % 3 == 0).then_some(Yer { yas_x: 1, yas_y: 5, x: -300, y: i as i32, dikey: i == 6 })),
            renkler: [0x5b48a8, 0x123456, 0x4d5b63], esik: [60, 10], ses: "zil.mp3".into(), vakte_gore: true,
            vakit_sesleri: ["ezan/Sabah, Medine.mp3", "", "kus", "a\\b", "sofyan"].map(String::from), ..Default::default()
        };
        assert_eq!(Ayar::oku(&a.yaz()), Some(a));
        assert_eq!(Ayar::oku(&Ayar::default().yaz()), Some(Ayar::default()));
    }

    #[test]
    fn eksik_bozuk_ve_sinir_disi() {
        assert_eq!(Ayar::oku("{}"), Some(Ayar::default()));
        assert_eq!(Ayar::oku("{bozuk"), None);
        let a = Ayar::oku(r#"{"tarz": 99, "boy": -4, "renk": [0, 50, -1], "esik": [1], "duzey": "çok"}"#).unwrap();
        assert_eq!((a.tarz, a.boy, a.esik, a.duzey), (7, 0.8, [45, 15], 60));
        assert_eq!(a.renkler, [0x23616f, 0x4d5b63, 0x23616f]); // eski palet sıraları renge çevrilir
        let a = Ayar::oku(r##"{"renkler": ["#ffff00", "#123456", "#654321"], "ses": "ney"}"##).unwrap();
        assert_eq!((a.renkler[1], a.ses.as_str()), (0x123456, "kus"));
        assert_ne!(a.renkler[0], 0xffff00); // yazı okunmayan renk koyultulur
    }
    #[test]
    fn eski_hatirlatma_tasinir() {
        let a = Ayar::oku(r#"{"onay": true, "tekrar": false, "tam_ekran_gizle": false, "gece_sessiz": true}"#).unwrap();
        assert_eq!((a.vakitte_gorun, a.sesli_vakitler), (true, [false, false, true, true, true, true]));
        let a = Ayar::oku(r#"{"vakte_gore": true, "vakit_sesleri": ["kus", "", "", "", ""]}"#).unwrap();
        assert!(a.sesli_vakitler[0]);
        assert!(!Ayar::oku(r#"{"vakte_gore": true, "vakit_sesleri": ["", "kus", "", "", ""]}"#).unwrap().sesli_vakitler[0]);
        assert!(Ayar::oku(r#"{"gece_sessiz": false}"#).unwrap().sesli_vakitler[0]);
        // Yeni dosyada kişinin seçimi esastır.
        assert!(!Ayar::oku(r#"{"gece_sessiz": false, "sesli_vakitler": [false, true, true, true, true, true]}"#).unwrap().sesli_vakitler[0]);
        for (yazilan, okunan) in [([5, 60], [10, 5]), ([90, 80], [90, 80]), ([30, 30], [30, 25]), ([120, 2], [90, 5])] {
            assert_eq!(Ayar::oku(&format!(r#"{{"esik": {yazilan:?}}}"#)).unwrap().esik, okunan);
        }
    }
    #[test]
    fn eski_konum_tasinir() {
        // 2.2'de ekran boyunca uzatılmış çizgi.
        let a = Ayar::oku(r#"{"tarz": 6, "cubuk_uzunluk": 1920, "cubuk_kalinlik": 3, "konum": [0, 0], "sag": true, "orta_x": true}"#).unwrap();
        assert!(a.cizgi_tam);
        assert_eq!((a.yer().kenar(), a.cubuk_kalinlik), (0, 3));
        // Sağa yaslı, dikeyde serbest Dolgu.
        let a = Ayar::oku(r#"{"konum": [1800, 400], "sag": true}"#).unwrap();
        assert_eq!(a.yer(), Yer { yas_x: SON, yas_y: SERBEST, x: 1800, y: 400, dikey: false });
        assert_eq!(Ayar::oku("{}").unwrap().yer().nokta(), 7);
    }

    #[test]
    fn her_tarz_yerini_hatirlar() {
        let mut a = Ayar::default();
        let mut y = a.yer();
        y.noktayi_sec(3);
        a.yeri_ayarla(y);
        a.tarzi_sec(HALKA);
        assert_eq!((a.yer().nokta(), a.dikey), (3, true)); // ilk seçilişte önceki yerde kalır
        y.noktayi_sec(9);
        a.yeri_ayarla(y);
        a.tarzi_sec(CIZGI);
        assert_eq!((a.yer().kenar(), a.dikey), (0, false));
        a.tarzi_sec(0);
        assert_eq!((a.yer().nokta(), a.dikey), (3, true));
        a.tarzi_sec(HALKA);
        assert_eq!((a.yer().nokta(), a.dikey), (9, false));
    }
}

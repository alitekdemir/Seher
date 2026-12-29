//! Ses çalma. Kısa sesler programın içindedir; ötekiler "sesler" klasöründen okunur.
//!
//! Bir sesin anahtarı: "" sessiz, `KISA` içindeki bir ad ya da "sesler" klasörüne göre dosya yolu
//! ("zil.mp3", "ezan/Türk üslubu, Remzi Er.mp3").

use crate::{kayit, sistem};
use rodio::{buffer::SamplesBuffer, Decoder, DeviceSinkBuilder, Player, Source};
use std::collections::HashMap;
use std::io::Cursor;
use std::path::Path;
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

const HIZ: u32 = 44_100;
/// Yeni bir ses başlayınca ya da "Tamam" denince çalan ses susar.
static SIRA: AtomicU64 = AtomicU64::new(0);
/// Şu anda çalan sesin anahtarı.
static CALAN: Mutex<String> = Mutex::new(String::new());

/// Ses düzeyi (0-100); çalarken de değişebilir.
static DUZEY: AtomicI32 = AtomicI32::new(0);

pub fn duzeyi_ayarla(duzey: i32) {
    DUZEY.store(duzey, Ordering::SeqCst);
}

pub struct Kisa {
    pub anahtar: &'static str,
    pub ad: &'static str,
    pub not: &'static str,
    pub saniye: u32,
    /// Boşsa ses programda üretilir.
    veri: &'static [u8],
}
/// Hazır kısa sesler. İlki varsayılandır; başka bir ses çalınamazsa onun yerine de bu çalar.
pub const KISA: [Kisa; 4] = [
    Kisa { anahtar: "kus", ad: "Seher kuşu", not: "karatavuk", saniye: 2, veri: include_bytes!("../veri/ses/karatavuk.mp3") },
    Kisa { anahtar: "sofyan", ad: "Sofyan", not: "düm tek-kâ, düm tek", saniye: 3, veri: include_bytes!("../veri/ses/sofyan.mp3") },
    Kisa { anahtar: "damla", ad: "Su damlası", not: "", saniye: 1, veri: include_bytes!("../veri/ses/su-damlasi.mp3") },
    Kisa { anahtar: "tahta", ad: "Tahta vuruş", not: "", saniye: 1, veri: &[] },
];

/// Bütün seslerin getirildiği duyulan düzey (LUFS).
const HEDEF_LUFS: f32 = -16.0;
/// `Guclu`nün yumuşatabileceği taşma (dB). Kazanç, tepeyi 0'ın bundan çok üstüne çıkaramaz.
const EN_COK_TASMA: f32 = 6.0;
/// Uzun ezanda düzey bu kadar bölümden anlaşılır; ses beklemeden başlar.
const OLCUM: Duration = Duration::from_secs(60);
/// Ölçülen kazançlar: (anahtar, dosya boyutu) -> çarpan. Uzun ezan her seferinde yeniden ölçülmesin.
static KAZANC: Mutex<Option<HashMap<(String, u64), f32>>> = Mutex::new(None);

/// İkinci dereceden süzgeç: (b0, b1, b2, a1, a2).
struct Suzgec([f32; 5], [f32; 2]);
impl Suzgec {
    fn gec(&mut self, x: f32) -> f32 {
        let [b0, b1, b2, a1, a2] = self.0;
        let y = b0 * x + self.1[0];
        self.1 = [b1 * x - a1 * y + self.1[1], b2 * x - a2 * y];
        y
    }
}
/// Kulağın duyarlığına yaklaşan iki süzgeç (ITU-R BS.1770 K ağırlığı).
fn k_agirligi(hiz: f32) -> [Suzgec; 2] {
    let tiz = {
        let (k, q) = ((std::f32::consts::PI * 1681.974_5 / hiz).tan(), 0.707_175_24f32);
        let vh = 10f32.powf(3.999_843_9 / 20.0);
        let vb = vh.powf(0.499_666_78);
        let a0 = 1.0 + k / q + k * k;
        [(vh + vb * k / q + k * k) / a0, 2.0 * (k * k - vh) / a0, (vh - vb * k / q + k * k) / a0, 2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0]
    };
    let bas = {
        let (k, q) = ((std::f32::consts::PI * 38.135_47 / hiz).tan(), 0.500_327_04f32);
        let a0 = 1.0 + k / q + k * k;
        [1.0, -2.0, 1.0, 2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0]
    };
    [Suzgec(tiz, [0.0; 2]), Suzgec(bas, [0.0; 2])]
}

/// Sesin duyulan düzeyi (LUFS) ve tepe değeri (dB). Sessiz bölümler ortalamayı düşürmez.
fn olc(k: Kaynak) -> Option<(f32, f32)> {
    let (hiz, kanal) = (k.sample_rate().get() as f32, k.channels().get() as usize);
    let mut suz: Vec<_> = (0..kanal).map(|_| k_agirligi(hiz)).collect();
    let dilim = (hiz * 0.1) as usize * kanal; // 0,1 saniye
    let (mut tepe, mut guc, mut dilimler, mut n) = (0f32, 0f32, Vec::new(), 0);
    for x in k.take_duration(OLCUM) {
        tepe = tepe.max(x.abs());
        let [t, b] = &mut suz[n % kanal];
        guc += b.gec(t.gec(x)).powi(2);
        n += 1;
        if n % dilim == 0 {
            dilimler.push(guc);
            guc = 0.0;
        }
    }
    if tepe <= 0.0 {
        return None;
    }
    // 0,4 saniyelik, birbirinin üstüne binen pencereler. Daha kısa ses tek penceredir.
    let kare = (dilim / kanal) as f32;
    let pencere: Vec<f32> = if dilimler.len() < 4 {
        vec![(dilimler.iter().sum::<f32>() + guc) / (n / kanal) as f32]
    } else {
        dilimler.windows(4).map(|p| p.iter().sum::<f32>() / (4.0 * kare)).collect()
    };
    let lufs = |g: f32| -0.691 + 10.0 * g.max(1e-12).log10();
    let ort = |esik: f32| {
        let l: Vec<f32> = pencere.iter().copied().filter(|&g| lufs(g) > esik).collect();
        lufs(l.iter().sum::<f32>() / l.len().max(1) as f32)
    };
    Some((ort(ort(-70.0) - 10.0), 20.0 * tepe.log10()))
}

/// Sesi hedef düzeye getiren çarpan. Kısık kayıt yükselir, yüksek kayıt kısılır.
fn kazanc((lufs, tepe): (f32, f32)) -> f32 {
    10f32.powf((HEDEF_LUFS - lufs).min(EN_COK_TASMA - tepe) / 20.0)
}

/// Kazanç uygulanmış ses. 0,7'yi aşan tepeler kesilmez, yumuşakça 1'in altına bükülür.
struct Guclu(Kaynak, f32);
impl Iterator for Guclu {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let x = self.0.next()? * self.1;
        let b = x.abs();
        Some(if b <= 0.7 { x } else { (0.7 + 0.3 * ((b - 0.7) / 0.3).tanh()).copysign(x) })
    }
}
impl Source for Guclu {
    fn current_span_len(&self) -> Option<usize> { self.0.current_span_len() }
    fn channels(&self) -> rodio::ChannelCount { self.0.channels() }
    fn sample_rate(&self) -> rodio::SampleRate { self.0.sample_rate() }
    fn total_duration(&self) -> Option<Duration> { self.0.total_duration() }
}

/// Windows'un sesi yarıdan kısıksa Seher'in sesi o oranda açılır; en çok sonuna kadar.
fn dengele(duzey: i32, sistem: Option<f32>) -> f32 {
    let bizim = (duzey as f32 / 100.0).powi(2);
    let ek = match sistem {
        Some(s) if s < 0.5 => (0.5 / s.max(0.01)).powf(1.66), // Windows sürgüsünün eğrisine yakın
        _ => 1.0,
    };
    (bizim * ek).min(1.0)
}

/// İki kısa tahta vuruşu.
fn tahta() -> Vec<f32> {
    let vurus = |t: f32| {
        let faz = 820.0 * std::f32::consts::TAU * t;
        if t < 0.0 { 0.0 } else { (t * 250.0).min(1.0) * (-t * 45.0).exp() * (faz.sin() * 0.6 + 0.3 * (1.6 * faz).sin()) }
    };
    (0..HIZ * 65 / 100).map(|i| i as f32 / HIZ as f32).map(|t| vurus(t) + vurus(t - 0.35)).collect()
}

type Kaynak = Box<dyn Source + Send>;

fn kisa_ac(k: &Kisa) -> Option<Kaynak> {
    if k.veri.is_empty() {
        return Some(Box::new(SamplesBuffer::new(1.try_into().ok()?, HIZ.try_into().ok()?, tahta())));
    }
    Some(Box::new(Decoder::new_mp3(Cursor::new(k.veri)).ok()?))
}

fn dosya_ac(yol: &Path) -> Option<Kaynak> {
    Some(Box::new(Decoder::try_from(std::fs::File::open(yol).ok()?).ok()?))
}

/// Dosyanın süresi, saniye. Çalınamıyorsa `None`.
pub fn suresi(yol: &Path) -> Option<u32> {
    let k = dosya_ac(yol)?;
    let t = k.total_duration().map(|t| t.as_secs_f32());
    let t = t.unwrap_or_else(|| {
        let saniyede = k.sample_rate().get() as f32 * k.channels().get() as f32;
        k.count() as f32 / saniyede
    });
    (t > 0.0).then(|| (t.round() as u32).max(1))
}

pub fn sustur() {
    SIRA.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut c) = CALAN.lock() {
        c.clear();
    }
}

pub fn calan() -> String {
    CALAN.lock().map(|c| c.clone()).unwrap_or_default()
}

/// Sesi arka planda çalar. Dosya silinmiş ya da bozuksa hatırlatma sessiz geçmesin diye ilk kısa ses çalar.
pub fn cal(ses: &str, duzey: i32, klasor: &Path) {
    sustur();
    if ses.is_empty() || duzey <= 0 {
        return;
    }
    duzeyi_ayarla(duzey);
    let sira = SIRA.load(Ordering::SeqCst);
    if let Ok(mut c) = CALAN.lock() {
        *c = ses.to_string();
    }
    let (ses, yol) = (ses.to_string(), klasor.join(ses));
    std::thread::spawn(move || {
        let ac = || match KISA.iter().find(|k| k.anahtar == ses) {
            Some(k) => kisa_ac(k),
            None => dosya_ac(&yol).or_else(|| kisa_ac(&KISA[0])),
        };
        if !ses.is_empty() && KISA.iter().all(|k| k.anahtar != ses) && dosya_ac(&yol).is_none() {
            kayit::sorun(format!("\"{ses}\" açılamadı, yerine {} çaldı.", KISA[0].ad));
        }
        let guncel = || SIRA.load(Ordering::SeqCst) == sira;
        let mut kaynak = ac();
        let aygit = DeviceSinkBuilder::open_default_sink();
        if let Err(h) = &aygit {
            kayit::sorun(format!("Ses çalınamadı, ses aygıtı açılmadı: {h}"));
        }
        if let Ok(mut aygit) = aygit {
            aygit.log_on_drop(false);
            let p = Player::connect_new(aygit.mixer());
            let kimlik = (ses.clone(), std::fs::metadata(&yol).map_or(0, |m| m.len()));
            let bilinen = KAZANC.lock().ok().and_then(|k| k.as_ref()?.get(&kimlik).copied());
            let k = bilinen.unwrap_or_else(|| {
                let k = ac().and_then(olc).map_or(1.0, kazanc);
                if let Ok(mut l) = KAZANC.lock() {
                    l.get_or_insert_default().insert(kimlik, k);
                }
                k
            });
            // Çalarken Windows'un sesi ya da sürgü değişirse saniyede iki kez uyum sağlanır.
            let olcer = sistem::SesOlcer::yeni();
            let mut sistem_sesi = None;
            for i in 0.. {
                if i % 10 == 0 {
                    sistem_sesi = olcer.duzey();
                }
                p.set_volume(dengele(DUZEY.load(Ordering::SeqCst), sistem_sesi));
                if let Some(s) = kaynak.take() {
                    p.append(Guclu(s, k));
                }
                if p.empty() || !guncel() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            p.stop();
        }
        if let (true, Ok(mut c)) = (guncel(), CALAN.lock()) {
            c.clear();
        }
    });
}

/// Klasördeki çalınabilir dosyalar, ada göre: (dosya adı, boyut).
pub fn dosyalar(klasor: &Path) -> Vec<(String, u64)> {
    let mut l: Vec<(String, u64)> = std::fs::read_dir(klasor)
        .into_iter()
        .flatten()
        .filter_map(|d| {
            let d = d.ok()?;
            let m = d.metadata().ok()?;
            m.is_file().then_some((d.file_name().into_string().ok()?, m.len()))
        })
        .filter(|(ad, _)| !ad.starts_with('.') && calinabilir(ad))
        .collect();
    l.sort_by_key(|(ad, _)| ad.to_lowercase());
    l
}

pub fn calinabilir(ad: &str) -> bool {
    matches!(ad.rsplit('.').next().map(str::to_lowercase).as_deref(), Some("wav" | "ogg" | "mp3"))
}

/// Dosyayı klasöre kopyalar. Aynı adda başka bir dosya varsa sonuna sayı ekler. Yeni adı verir.
pub fn ekle(kaynak: &Path, klasor: &Path) -> Result<String, &'static str> {
    let ad = kaynak.file_name().and_then(|a| a.to_str()).ok_or("Dosyanın adı okunamadı.")?;
    if !calinabilir(ad) || suresi(kaynak).is_none() {
        return Err("Bu dosya çalınamıyor. WAV, OGG ya da MP3 seç.");
    }
    let _ = std::fs::create_dir_all(klasor);
    let (govde, uzanti) = ad.rsplit_once('.').unwrap_or((ad, "mp3"));
    for i in 1.. {
        let yeni = if i == 1 { ad.to_string() } else { format!("{govde} ({i}).{uzanti}") };
        let hedef = klasor.join(&yeni);
        if hedef.exists() {
            if std::fs::read(&hedef).ok() == std::fs::read(kaynak).ok() {
                return Ok(yeni); // zaten eklenmiş
            }
            continue;
        }
        return std::fs::copy(kaynak, &hedef).map(|_| yeni).map_err(|_| "Dosya sesler klasörüne kopyalanamadı.");
    }
    unreachable!()
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn kisa_sesler_calinir() {
        for k in &KISA {
            let s = kisa_ac(k).unwrap_or_else(|| panic!("{} açılmadı", k.ad));
            let saniyede = s.sample_rate().get() as f32 * s.channels().get() as f32;
            let v: Vec<f32> = s.collect();
            let tepe = v.iter().fold(0.0f32, |a, x| a.max(x.abs()));
            assert!((0.2..=1.0).contains(&tepe), "{}: tepe {tepe}", k.ad);
            let sn = v.len() as f32 / saniyede;
            assert!((sn - k.saniye as f32).abs() < 0.7, "{}: {sn} sn", k.ad);
        }
    }

    #[test]
    fn sesler_esitlenir() {
        for k in &KISA {
            let (l, t) = olc(kisa_ac(k).unwrap()).unwrap();
            let g = kazanc((l, t));
            let cikan: Vec<f32> = Guclu(kisa_ac(k).unwrap(), g).collect();
            let tasan = cikan.iter().filter(|x| x.abs() > 1.0).count();
            let (kanal, hiz) = { let k = kisa_ac(k).unwrap(); (k.channels(), k.sample_rate()) };
            let (l2, t2) = olc(Box::new(SamplesBuffer::new(kanal, hiz, cikan))).unwrap();
            println!("{}: {l:.1} LUFS, tepe {t:.1} dB; kazanç {:.1} dB; sonuç {l2:.1} LUFS, tepe {t2:.1} dB, taşan {tasan}", k.ad, 20.0 * g.log10());
            assert!((l2 - HEDEF_LUFS).abs() < 2.5, "{}: {l2}", k.ad);
            assert_eq!(tasan, 0, "{} bozulur", k.ad);
        }
        // 1 kHz, tam genlikte tek kanal sinüs: tanım gereği -3 LUFS.
        let v: Vec<f32> = (0..HIZ * 2).map(|i| (i as f32 * 1000.0 * std::f32::consts::TAU / HIZ as f32).sin()).collect();
        let (l, _) = olc(Box::new(SamplesBuffer::new(1.try_into().unwrap(), HIZ.try_into().unwrap(), v))).unwrap();
        assert!((l + 3.01).abs() < 0.1, "{l}");
    }

    #[test]
    fn kisik_windows_dengelenir() {
        assert_eq!(dengele(50, None), 0.25);
        assert_eq!(dengele(50, Some(0.8)), 0.25);
        assert_eq!(dengele(50, Some(0.1)), 1.0); // yüzde 10'da sonuna kadar açılır
        assert!((0.5..0.7).contains(&dengele(50, Some(0.3))));
        assert!(dengele(10, Some(0.4)) < 0.02); // bilerek çok kısılmış ses yine kısık
        assert_eq!(dengele(0, Some(0.1)), 0.0);
    }

    #[test]
    fn ekleme() {
        let d = std::env::temp_dir().join(format!("seher-ses-{}", std::process::id()));
        let (disari, klasor) = (d.join("disari"), d.join("sesler"));
        std::fs::create_dir_all(&disari).unwrap();
        let (a, b) = (disari.join("kuş.mp3"), disari.join("yazı.mp3"));
        std::fs::write(&a, KISA[0].veri).unwrap();
        std::fs::write(&b, "ses değil").unwrap();
        assert_eq!(ekle(&a, &klasor).as_deref(), Ok("kuş.mp3"));
        assert_eq!(ekle(&a, &klasor).as_deref(), Ok("kuş.mp3")); // ikinci kez kopyalanmaz
        std::fs::write(&a, KISA[2].veri).unwrap();
        assert_eq!(ekle(&a, &klasor).as_deref(), Ok("kuş (2).mp3"));
        assert!(ekle(&b, &klasor).is_err());
        assert_eq!(dosyalar(&klasor).len(), 2);
        assert_eq!(suresi(&klasor.join("kuş.mp3")), Some(2));
        std::fs::remove_dir_all(d).unwrap();
    }

    /// SEHER_EZAN=klasör: indirilen kayıtların hepsi açılıyor mu, süresi ne kadar sürede bulunuyor?
    #[test]
    fn ezan_dosyalari() {
        let Ok(d) = std::env::var("SEHER_EZAN") else { return };
        for (ad, _) in dosyalar(Path::new(&d)) {
            let t = std::time::Instant::now();
            let sn = suresi(&Path::new(&d).join(&ad));
            let sure = t.elapsed();
            let o = dosya_ac(&Path::new(&d).join(&ad)).and_then(olc);
            println!("{ad}: {sn:?} sn ({sure:?}), {o:?} ({:?})", t.elapsed());
        }
    }
}

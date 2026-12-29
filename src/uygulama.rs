//! Uygulamanın akışı: sayaç, konum, hatırlatma ve ayarlar penceresi.

use crate::ayar::{self, Ayar, CIZGI, HALKA};
use crate::yerlesim::{Alan, Ekran, Yer};
use crate::guncelle::{self, Guncelleme, Hal, GUN_SN};
use crate::bildirim::{self, Bildirim, Gonderim};
use crate::{bilgi, dini, ezan, kayit, renk as renkler, ses, sistem, vakit, yer, yerlesim};
use slint::winit_030::{winit, WinitWindowAccessor};
use slint::{Color, ComponentHandle, Model, ModelRc, PhysicalPosition, PhysicalSize, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

slint::include_modules!();

const VAKITLER: i32 = 0;
const GIRDI: i32 = 1;
const MENU: i32 = 2;
const TEKRAR_SN: i64 = 600;
/// Beyaz bekleme, sıradaki vakte en çok bu kadar kalınca biter.
const BIRAKMA_DK: i32 = 15;
const GIRDI_KALINLIK: i32 = 6;
/// Ayarlar penceresinde Sesler sayfasının sırası.
const SESLER: i32 = 6;
const GENEL: i32 = 7;
const GERI_BILDIRIM: i32 = 8;
/// Yeni sürüme ilk kez açılıştan bu kadar sonra bakılır; yanıt gelmezse her saat yeniden.
const ILK_DENETIM_SN: i64 = 180;
const YENIDEN_DENETIM_SN: i64 = 3600;
/// Bundan uzun sesler yalnız vakit girince çalar; öteki hatırlatmalarda yerine ilk kısa ses çalar.
const UZUN_SN: u32 = 15;

#[derive(Clone, Copy, PartialEq)]
enum Neden {
    Girdi,
    Tekrar,
    AzKaldi,
}

/// Sesler sayfasının, ayar dosyasına yazılmayan durumu.
#[derive(Default)]
struct SesRafi {
    indirmeler: HashMap<usize, ezan::Indirme>,
    olmayanlar: HashSet<usize>,
    /// İnince çalınacak ezan.
    dinlenecek: Option<usize>,
    /// Kendi seslerinin süresi: (anahtar, boyut) -> saniye.
    sureler: HashMap<(String, u64), u32>,
    secici: Option<Receiver<Option<Vec<PathBuf>>>>,
    /// Silinmesi için ikinci tıklama beklenen ses.
    silinecek: String,
    not: String,
    /// Çalan ses, sayfadan dinleniyor; pencere kapanınca susar.
    deneme: bool,
}

#[derive(Default)]
struct Durum {
    /// (il, ilçe) sırası, önceki vakit ve sıradaki (vakit sırası, zaman).
    yer: (usize, usize),
    onceki: i64,
    sirada: (usize, i64),
    kademe: Option<usize>,
    /// Giren ve henüz onaylanmayan vakit; yeniden hatırlatma zamanı.
    bekleyen: Option<usize>,
    tekrar: Option<i64>,
    gizli: i64,
    gorunur: bool,
    /// Sürükleme sürüyor mu; biten sürüklemenin ardından gelen tıklama yutulsun mu.
    tasiniyor: bool,
    tik_yut: bool,
    /// Açık balonun türü.
    balon: Option<i32>,
    /// Son uygulanan yer ve boy: x, y, w, h. Değişmediyse pencereye dokunulmaz.
    kutu: Option<(i32, i32, i32, i32)>,
    /// Farenin çizginin üstüne geldiği an.
    cizgide: Option<Instant>,
    /// Yeni sürüme bakılacak an.
    denetim: i64,
    /// Bildirim alanından açılan menünün yeri; boşsa kutu widget'ın yanında açılır.
    balon_yeri: Option<(i32, i32)>,
    /// Widget'ın ekranında bir uygulama tam ekranda.
    tam_ekran: bool,
    /// Yeni sürümün açılması bekleniyor; o sürece widget görünmez.
    gecis: bool,
}

/// Ekranda oynayan kısa bilgi.
struct Oynayan {
    kat: sistem::Kat,
    resim: BilgiResmi,
    bas: Instant,
    /// Geri sayım yazıyorsa hedefi ve son çizilen saniyesi.
    sayac: Option<(i64, i64)>,
    yer: (i32, i32),
}

pub struct Uygulama {
    dizin: PathBuf,
    ayar: RefCell<Ayar>,
    d: RefCell<Durum>,
    widget: Widget,
    balon: Balon,
    ayarlar: RefCell<Option<Ayarlar>>,
    /// İlk açılış penceresi; yer seçilene kadar başka hiçbir şey görünmez.
    ilk: RefCell<Option<IlkAcilis>>,
    raf: RefCell<SesRafi>,
    saat: Timer,
    kaydet: Timer,
    balon_ac: Timer,
    balon_kapat: Timer,
    disari: Timer,
    fare: Timer,
    oynayan: RefCell<Option<Oynayan>>,
    bilgi_saati: Timer,
    guncelleme: Guncelleme,
    gonderim: Gonderim,
    #[cfg_attr(not(windows), allow(dead_code))]
    gecis_saati: Timer,
    /// Tek kopya kilidi; yeni sürüme geçerken bırakılır.
    #[allow(dead_code)]
    kilit: RefCell<Option<File>>,
    /// Bu açılış bir güncellemenin sonucu.
    guncellendi: bool,
}

impl Oynayan {
    fn ciz(&mut self) -> Result<(), String> {
        let (w, h) = self.kat.boyu();
        self.resim.window().set_size(PhysicalSize::new(w as u32, h as u32));
        let r = self.resim.window().take_snapshot().map_err(|h| h.to_string())?;
        // Windows küçük pencereyi büyütebilir; bilgi sol üsttedir, fazlası atılır.
        let (rw, rh) = (r.width() as usize, r.height() as usize);
        if rw < w as usize || rh < h as usize {
            return Err(format!("resim {rw}x{rh}, pencere {w}x{h}"));
        }
        let satirlar: Vec<u8> = r.as_bytes().chunks_exact(rw * 4).take(h as usize).flat_map(|s| &s[..w as usize * 4]).copied().collect();
        self.kat.resim(&satirlar);
        Ok(())
    }

    /// Sıradaki kareyi gösterir; süre dolunca yanlış döner.
    fn kare(&mut self) -> bool {
        let t = self.bas.elapsed().as_secs_f32();
        if let Some((hedef, son)) = self.sayac {
            let sn = hedef - simdi().0;
            if sn != son {
                self.sayac = Some((hedef, sn));
                self.resim.set_sayac(bilgi::geri_sayim(sn).into());
                if let Err(h) = self.ciz() {
                    kayit::yaz(format!("Bilgi yenilenemedi: {h}"));
                }
            }
        }
        let (x, y) = self.yer;
        // Üst kenardan kendi boyu ve aralığı kadar yukarıda başlar.
        let kayma = (self.kat.boyu().1 as f32 * 1.75 * bilgi::yukarida(t)).round() as i32;
        t < bilgi::SURE && self.kat.goster(x, y - kayma, bilgi::gorunurluk(t))
    }
}

/// Unix zamanı (saniye) ve saniyenin geçen milisaniyesi.
fn simdi() -> (i64, u64) {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    (t.as_secs() as i64, t.subsec_millis() as u64)
}
fn renk(c: u32) -> Color {
    Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
fn boya(c: u32) -> Boya {
    Boya { dolu: renk(c), bos: renk(renkler::boslugu(c)), isik: renk(renkler::isigi(c)), yazi: Color::from_rgb_u8(255, 255, 255) }
}
/// "4:09" ya da "3 sn"
fn sure_kisa(sn: u32) -> SharedString {
    match sn {
        0 => "".into(),
        1..60 => format!("{sn} sn").into(),
        _ => format!("{}:{:02}", sn / 60, sn % 60).into(),
    }
}
/// Dosya adından görünen ad: "su_damlası.mp3" -> "su damlası"
fn dosya_adi(ad: &str) -> String {
    ad.rsplit_once('.').map_or(ad, |k| k.0).replace('_', " ")
}
fn liste<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}
fn yazilar(p: &[String]) -> ModelRc<SharedString> {
    liste(p.iter().map(SharedString::from).collect())
}

/// Yuvarlak köşeli dikdörtgenin çevresinde sol üstten saat yönünde ilk `oran` kadarı.
fn cerceve(w: f32, h: f32, kalin: f32, oran: f32) -> String {
    let (a, r) = (kalin / 2.0, (kalin * 2.5 - kalin / 2.0).max(1.0));
    let mut n = vec![(a + r, a)];
    // Her köşe: yayın merkezi ve başlangıç açısı.
    for (mx, my, aci) in [(w - a - r, a + r, -90.0), (w - a - r, h - a - r, 0.0), (a + r, h - a - r, 90.0), (a + r, a + r, 180.0f32)] {
        for i in 0..=6 {
            let t = (aci + 15.0 * i as f32).to_radians();
            n.push((mx + r * t.cos(), my + r * t.sin()));
        }
    }
    let boy = |p: (f32, f32), q: (f32, f32)| ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt();
    let mut kalan = n.windows(2).map(|k| boy(k[0], k[1])).sum::<f32>() * oran.clamp(0.0, 1.0);
    let mut s = format!("M{:.2} {:.2}", n[0].0, n[0].1);
    for k in n.windows(2) {
        let b = boy(k[0], k[1]);
        let pay = if b > 0.0 { (kalan / b).min(1.0) } else { 0.0 };
        s += &format!("L{:.2} {:.2}", k[0].0 + (k[1].0 - k[0].0) * pay, k[0].1 + (k[1].1 - k[0].1) * pay);
        kalan -= b;
        if kalan <= 0.0 {
            break;
        }
    }
    s
}

/// Çemberin tepeden saat yönünde ilk `oran` kadarı.
fn yay(x: f32, y: f32, r: f32, oran: f32) -> String {
    let nokta = |i: i32| {
        let t = std::f32::consts::TAU * (i as f32 / 72.0).min(oran);
        format!("{:.2} {:.2}", x + r * t.sin(), y - r * t.cos())
    };
    let n = (72.0 * oran.clamp(0.0, 1.0)).ceil() as i32;
    (1..=n).fold(format!("M{}", nokta(0)), |s, i| s + "L" + &nokta(i))
}
/// Halka tarzının 20x20 kutudaki halkası.
fn halka(oran: f32) -> String {
    yay(9.0, 11.0, 6.75, oran)
}

/// Halka tarzının dakikalı yazısı: ["1 sa", "12 dk"]. Vakit girmeden "0 dk" yazmaz.
fn dakikali(sn: i64) -> Vec<String> {
    let (s, d) = (sn / 3600, sn / 60 % 60);
    let mut p = if s > 0 { vec![format!("{s} sa")] } else { vec![] };
    p.push(format!("{} dk", if s == 0 && sn > 0 { d.max(1) } else { d }));
    p
}

/// "Aralık" -> "Ara"
fn kisa(ad: &str) -> String {
    ad.chars().take(3).collect()
}
fn gun_kisa(ad: &str) -> &'static str {
    match ad {
        "Pazartesi" => "Pzt",
        "Salı" => "Sal",
        "Çarşamba" => "Çar",
        "Perşembe" => "Per",
        "Cuma" => "Cum",
        "Cumartesi" => "Cmt",
        _ => "Paz",
    }
}

fn yer_satiri((i, j): (usize, usize)) -> YerSatiri {
    let il = &yer::iller()[i];
    let (ad, yan) = if j == 0 { (&il.ad, "il merkezi") } else { (&il.ilceler[j].ad, il.ad.as_str()) };
    YerSatiri { ad: ad.as_str().into(), il: yan.into(), i: i as i32, j: j as i32 }
}

/// Geri bildirim sayfasındaki formda yazılanlar.
fn yazilan_bildirim(p: &Ayarlar) -> Bildirim {
    Bildirim {
        tur: p.get_bildirim_turu() as usize,
        mesaj: p.get_bildirim_mesaji().trim().chars().take(bildirim::EN_UZUN).collect(),
        iletisim: p.get_bildirim_iletisimi().trim().into(),
        kayit: if p.get_bildirim_kayitli() { p.get_bildirim_kaydi().into() } else { String::new() },
    }
}

/// Önizlemedeki süreler, renk kademelerinin başladığı andır: son 15 dakika için 14:59.
fn ornegi_doldur(p: &Ayarlar, a: &Ayar) {
    let baslar = [4350.max(a.esik[0] as i64 * 60 + 630), a.esik[0] as i64 * 60 - 1, a.esik[1] as i64 * 60 - 1];
    p.set_ornekler(liste(baslar.map(|sn| {
        let parcalar = vakit::kalan_parcalar(sn, a.saniye);
        let dk = dakikali(sn);
        Ornek { metin: parcalar.join(":").into(), parcalar: yazilar(&parcalar), kalan: sn as f32 / 9000.0, dakika: yazilar(&dk), dakika_metin: dk.join(" ").into() } // iki vakit arası 2,5 saat varsayılır
    }).to_vec()));
}

impl Uygulama {
    fn yeni(dizin: PathBuf, kilit: File, guncellendi: bool) -> Result<Rc<Self>, slint::PlatformError> {
        let ayar = Ayar::yukle(&dizin.join("seher.json"));
        let yer = yer::bul(&ayar.il, &ayar.ilce).or_else(|| yer::bul("İstanbul", "")).unwrap_or_default();
        Ok(Rc::new(Uygulama {
            dizin,
            ayar: RefCell::new(ayar),
            d: RefCell::new(Durum { yer, gorunur: true, denetim: simdi().0 + ILK_DENETIM_SN, ..Default::default() }),
            widget: Widget::new()?,
            balon: Balon::new()?,
            ayarlar: RefCell::new(None),
            ilk: RefCell::new(None),
            raf: RefCell::default(),
            saat: Timer::default(),
            kaydet: Timer::default(),
            balon_ac: Timer::default(),
            balon_kapat: Timer::default(),
            disari: Timer::default(),
            fare: Timer::default(),
            oynayan: RefCell::default(),
            bilgi_saati: Timer::default(),
            guncelleme: Guncelleme::default(),
            gonderim: Gonderim::default(),
            gecis_saati: Timer::default(),
            kilit: RefCell::new(Some(kilit)),
            guncellendi,
        }))
    }

    fn sesler(&self) -> PathBuf {
        self.dizin.join("sesler")
    }

    /// Bir süre sonra bir kez çalışacak iş kurar.
    fn sonra(self: &Rc<Self>, t: &Timer, ms: u64, f: impl Fn(&Rc<Self>) + 'static) {
        let u = Rc::downgrade(self);
        t.start(TimerMode::SingleShot, Duration::from_millis(ms), move || {
            if let Some(u) = u.upgrade() {
                f(&u);
            }
        });
    }

    // ------------------------------------------------------------------ sayaç

    fn saat_vurdu(self: &Rc<Self>) {
        let tam_ekran = self.widget.window().with_winit_window(sistem::tam_ekran_var).unwrap_or(false);
        let onceden = std::mem::replace(&mut self.d.borrow_mut().tam_ekran, tam_ekran);
        if tam_ekran && !onceden && self.d.borrow().balon == Some(GIRDI) {
            self.balonu_kapat(); // sunum açılırken "vakti girdi" kutusu üstünde kalmasın
        }
        self.guncelle();
        let a = self.ayar.borrow().clone();
        let gizli = simdi().0 < self.d.borrow().gizli;
        self.widget.window().with_winit_window(|w| {
            let gorunur = !gizli && !self.d.borrow().gecis && !tam_ekran;
            if gorunur != self.d.borrow().gorunur {
                self.d.borrow_mut().gorunur = gorunur;
                w.set_visible(gorunur);
            }
            if gorunur && a.ustte && self.d.borrow().balon.is_none() {
                sistem::one_al(w);
            }
        });
        self.yerlestir(); // ekran çözünürlüğü ya da görev çubuğu değişmiş olabilir
        self.temayi_uygula(); // sistem kipi değişmiş ya da pencere yeni açılmış olabilir
        if self.pencere(|p| p.window().is_visible() && p.get_sayfa() == SESLER) == Some(true) {
            self.sesleri_tazele(); // klasöre dosya konmuş, ezan inmiş ya da ses bitmiş olabilir
        }
        self.surumu_izle();
        self.tepsiyi_tazele();
        if self.pencere(|p| p.window().is_visible() && [GENEL, GERI_BILDIRIM].contains(&p.get_sayfa())) == Some(true) {
            self.geneli_doldur();
        }
        // İkinci kez açılan kopya bu dosyayı bırakır: "kendini göster".
        if std::fs::remove_file(self.dizin.join("seher.goster")).is_ok() {
            self.goster();
            self.ayarlari_ac();
        }
        // Kurulum ve kaldırma programı `Seher.exe --kapat` ile ister.
        if std::fs::remove_file(self.dizin.join("seher.kapat")).is_ok() {
            self.kapat();
        }
        // Bir sonraki tam saniyeye kurulur; böylece saniye atlamaz.
        self.sonra(&self.saat, 1000 - simdi().1 + 5, |u| u.saat_vurdu());
    }

    /// Zamanı hesaplar, renk kademesini ve vaktin girişini işler, widget'ı tazeler.
    fn guncelle(self: &Rc<Self>) {
        let an = simdi().0;
        let a = self.ayar.borrow().clone();
        let mut d = self.d.borrow_mut();
        let (e, b) = yer::konum(d.yer.0, d.yer.1);
        let eski = d.sirada;
        (d.onceki, d.sirada) = vakit::aralik(an, e, b);
        let (mut girdi, mut dogdu) = (false, false);
        let mut giren = d.bekleyen;
        // Sıradaki vakit az önce geride kaldı. Güneş bir namaz vakti olmadığı için onay beklemez.
        if eski.1 != 0 && eski.1 == d.onceki && eski.0 != 1 {
            girdi = true;
            giren = Some(eski.0);
            d.kademe = None;
            if a.onay {
                d.bekleyen = Some(eski.0);
                d.tekrar = Some(an + TEKRAR_SN);
            }
        } else if eski.1 != 0 && eski.1 == d.onceki {
            dogdu = true;
            d.kademe = None;
            d.bekleyen = None;
        }
        let tekrar = d.bekleyen.is_some() && d.tekrar.is_some_and(|t| an >= t);
        if tekrar {
            d.tekrar = None;
        }

        let kalan = d.sirada.1 - an;
        let dk = (kalan / 60) as i32;
        // Onay beklerken sıradaki vakit de yaklaştıysa widget artık onu göstermeli.
        let birakildi = dk < a.esik[1].min(BIRAKMA_DK) && d.bekleyen.take().is_some();
        let kademe = if dk < a.esik[1] { 2 } else if dk < a.esik[0] { 1 } else { 0 };
        let gecis = d.kademe.is_some_and(|k| kademe > k) && d.bekleyen.is_none();
        let sinir = bilgi::sinir_gecildi(d.kademe, kademe, kalan, a.esik);
        d.kademe = Some(kademe);
        let (sirada, onceki) = (d.sirada, d.onceki);
        let tepki = bilgi::tepki(d.tam_ekran, a.vakitte_gorun);
        let gizli = an < d.gizli;
        let bekliyor = d.bekleyen.is_some();
        let pay = kalan as f32 / (d.sirada.1 - d.onceki).max(1) as f32;
        let uyku = an - d.onceki; // bilgisayar uykudan geç uyandıysa ses çalma
        drop(d);

        if birakildi && self.d.borrow().balon == Some(GIRDI) {
            self.balonu_kapat();
        }

        if girdi {
            kayit::yaz(format!("Vakit girdi: {}", vakit::ADLAR[giren.unwrap_or(0)]));
        }
        let w = &self.widget;
        let p = vakit::kalan_parcalar(if bekliyor { 0 } else { kalan }, a.saniye);
        w.set_parcalar(yazilar(&p));
        w.set_metin(p.join(":").into());
        w.set_kalan(if bekliyor { 0.0 } else { pay });
        w.set_dolsun(a.dolsun && !bekliyor);
        w.set_boya(if bekliyor {
            let (beyaz, koyu) = (renk(0xffffff), renk(0x10262d));
            Boya { dolu: beyaz, bos: beyaz, isik: koyu, yazi: koyu }
        } else {
            boya(a.renkler[kademe])
        });
        w.set_tarz(a.tarz);
        w.set_dikey(a.dikey);
        w.set_boy(a.boy as f32);
        w.set_saniye(a.saniye);
        w.set_cubuk_uzunluk(if a.cizgi_tam { self.cubuk_en_cok(a.dikey) } else { a.cubuk_uzunluk as f32 });
        w.set_hiza(if a.cizgi_tam { 0 } else { a.yer().kenar() % 3 + 1 }); // kendi yerimde (-1) 0 olur
        let dk = dakikali(if bekliyor { 0 } else { kalan });
        w.set_dakika(yazilar(&dk));
        w.set_dakika_metin(dk.join(" ").into());
        w.set_icerik(a.halka_icerik);
        w.set_acik(a.tarz == HALKA && self.halka_acik(a.halka_zemin));
        w.set_nokta(kademe == 2);
        w.set_girdi(bekliyor);
        // İnce çizgi vakit girince kalınlaşır ki fark edilsin ve tıklanabilsin.
        w.set_cubuk_kalinlik(if bekliyor { a.cubuk_kalinlik.max(GIRDI_KALINLIK) } else { a.cubuk_kalinlik } as f32);

        if self.d.borrow().balon == Some(VAKITLER) {
            self.vakit_balonunu_doldur(); // açıkken de süre ve renk güncel kalsın
        }
        if tepki.bilgi && !gizli {
            let yeni = if (girdi || dogdu) && uyku < bilgi::GEC_SN {
                Some(bilgi::girdi((sirada.0 + 5) % 6, onceki))
            } else if sinir {
                bilgi::kaldi(sirada.0, sirada.1, a.esik[kademe - 1], kademe)
            } else {
                None
            };
            if let Some(b) = yeni {
                self.bilgi_goster(b);
            }
        }
        if gecis {
            w.invoke_parla();
            if kademe == 2 && a.az_kalinca && tepki.ses {
                self.cal(self.d.borrow().sirada.0, Neden::AzKaldi);
            }
        }
        if dogdu && uyku < bilgi::GEC_SN && tepki.ses {
            self.cal(1, Neden::Girdi);
        }
        if (girdi && uyku < bilgi::GEC_SN) || tekrar {
            w.invoke_parla();
            if tepki.ses {
                self.cal(giren.unwrap_or(0), if girdi { Neden::Girdi } else { Neden::Tekrar });
            } else {
                kayit::yaz("Ses çalmadı: tam ekranda bir uygulama var");
            }
            if a.onay && tepki.kutu {
                self.balon_goster(GIRDI);
            }
        } else if girdi {
            kayit::yaz("Vakit bilgisayar uykudayken girdi, ses çalmadı");
        }
        if girdi || eski.0 != self.d.borrow().sirada.0 {
            self.ayarlari_doldur_vakitler();
        }
    }

    fn cal(&self, vakit: usize, neden: Neden) {
        let a = self.ayar.borrow();
        if a.ses_kapali {
            return kayit::yaz("Ses çalmadı: ses kapalı");
        }
        // Vakitler: imsak, güneş, öğle... Güneş yaklaşırken imsak için seçilen ses çalar.
        let ses = if a.vakte_gore { &a.vakit_sesleri[vakit.saturating_sub(1)] } else { &a.ses };
        if !a.sesli_vakitler[vakit] {
            return kayit::yaz(format!("Ses çalmadı: {} için kapalı", vakit::ADLAR[vakit]));
        }
        // Güneş doğarken ezan okunmaz.
        let kisalt = (neden != Neden::Girdi || vakit == 1) && !ses.is_empty() && self.ses_bilgisi(ses).1 > UZUN_SN;
        self.raf.borrow_mut().deneme = false;
        let ses = if kisalt { ses::KISA[0].anahtar } else { ses };
        kayit::yaz(format!("Ses: {}, düzey {}", if ses.is_empty() { "sessiz" } else { ses }, a.duzey));
        ses::cal(ses, a.duzey, &self.sesler());
    }

    // --------------------------------------------------------- tam ekranda bilgi

    /// Bilgiyi widget'ın ekranının üstünden indirir; bir süre sonra solup kapanır.
    fn bilgi_goster(self: &Rc<Self>, b: bilgi::Bilgi) {
        self.bilgi_saati.stop();
        *self.oynayan.borrow_mut() = None;
        let a = self.ayar.borrow().clone();
        let k = self.widget.window().scale_factor();
        let ((w, h), p) = (self.widget_boyu(), self.widget.window().position());
        let e = self.ekran(p.x + w / 2, p.y + h / 2);
        let Ok(resim) = BilgiResmi::new() else { return kayit::sorun("Bilgi penceresi açılamadı") };
        // Resim penceresi hiç gösterilmez; kendi ölçeği ekranınkinden farklıysa farkı çarpan kapatır.
        let s = resim.window().scale_factor();
        resim.set_k(k / s);
        resim.set_genislik(e.w as f32 / s);
        resim.set_kapsul(a.bilgi_kapsul);
        resim.set_renkli(a.bilgi_renkli);
        resim.set_renk(renk(a.renkler[b.kademe]));
        resim.set_yazi(b.yazi.as_str().into());
        resim.set_ek(b.ek.as_str().into());
        let sayac = b.hedef.filter(|_| a.bilgi_sayac).map(|h| (h, h - simdi().0));
        if let Some((_, sn)) = sayac {
            resim.set_sayac(bilgi::geri_sayim(sn).into());
        }
        let boy = ((resim.get_en() * s).round() as i32, (resim.get_boy() * s).round() as i32);
        let Some(kat) = sistem::Kat::ac(boy.0, boy.1) else { return };
        let mut o = Oynayan {
            kat, resim, bas: Instant::now(), sayac,
            yer: (e.x + (e.w - boy.0) / 2, e.y + if a.bilgi_kapsul { (20.0 * k) as i32 } else { 0 }),
        };
        if let Err(h) = o.ciz() {
            return kayit::sorun(format!("Bilgi çizilemedi: {h}"));
        }
        kayit::yaz(format!("Bilgi: {} {}", b.yazi, b.ek));
        *self.oynayan.borrow_mut() = Some(o);
        let u = Rc::downgrade(self);
        self.bilgi_saati.start(TimerMode::Repeated, Duration::from_millis(16), move || {
            if let Some(u) = u.upgrade() {
                let bitti = u.oynayan.borrow_mut().as_mut().is_none_or(|o| !o.kare());
                if bitti {
                    u.bilgi_saati.stop();
                    *u.oynayan.borrow_mut() = None;
                }
            }
        });
    }

    fn onayla(self: &Rc<Self>) {
        ses::sustur();
        let mut d = self.d.borrow_mut();
        (d.bekleyen, d.tekrar) = (None, None);
        drop(d);
        self.balonu_kapat();
        self.guncelle();
        self.yerlestir();
    }

    // ------------------------------------------------------------------ konum

    /// Bağlı ekranlar; birincil olan başta.
    fn ekranlar(&self) -> Vec<Alan> {
        self.widget.window().with_winit_window(|w| {
            let birincil = w.primary_monitor();
            let mut l: Vec<_> = w.available_monitors().collect();
            l.sort_by_key(|m| Some(m) != birincil.as_ref());
            l.iter().map(|m| {
                let (p, s) = (m.position(), m.size());
                Alan { x: p.x, y: p.y, w: s.width as i32, h: s.height as i32 }
            }).filter(|e| e.w > 0).collect()
        }).unwrap_or_default()
    }

    /// Noktaya en yakın ekran.
    fn ekran(&self, x: i32, y: i32) -> Alan {
        self.ekranlar().into_iter().min_by_key(|e| e.uzaklik(x, y)).unwrap_or(Alan { x: 0, y: 0, w: 1920, h: 1080 })
    }

    /// Noktaya en yakın ekran, görev çubuğuyla birlikte.
    fn ekran_bilgisi(&self, x: i32, y: i32) -> Ekran {
        let alan = self.ekran(x, y);
        let (is, cubuk) = sistem::is_alani(alan, self.widget.window().scale_factor());
        Ekran { alan, is, cubuk }
    }

    /// Kenar çizgisi en çok bulunduğu ekranın kenarı kadar uzar.
    fn cubuk_en_cok(&self, dikey: bool) -> f32 {
        let y = self.ayar.borrow().yer();
        let e = self.ekran(y.x, y.y);
        (if dikey { e.h } else { e.w }) as f32 / self.widget.window().scale_factor()
    }

    fn halka_acik(&self, zemin: i32) -> bool {
        zemin == 1 || zemin == 2 && self.widget.window().with_winit_window(sistem::koyu_mu).flatten() == Some(false)
    }

    fn widget_boyu(&self) -> (i32, i32) {
        let k = self.widget.window().scale_factor();
        let b = |v: f32| (v * k).ceil() as i32;
        (b(self.widget.get_en()), b(self.widget.get_yukseklik()))
    }

    /// Widget'ı içeriğine göre boyutlar, kayıtlı yerine koyar, ekran dışına taşırmaz.
    fn yerlestir(&self) {
        if self.d.borrow().tasiniyor {
            return;
        }
        let a = self.ayar.borrow();
        let (w, h) = self.widget_boyu();
        let yer = a.yer();
        let (x, y) = yer.kose((w, h), &self.ekran_bilgisi(yer.x, yer.y), self.cubuk_arasi());
        if self.d.borrow_mut().kutu.replace((x, y, w, h)) == Some((x, y, w, h)) {
            return;
        }
        let p = self.widget.window();
        p.set_size(PhysicalSize::new(w as u32, h as u32));
        p.set_position(PhysicalPosition::new(x, y));
        p.with_winit_window(|w| sistem::kose(w, a.tarz != CIZGI));
    }

    /// Görev çubuğunun içinde uçlara bırakılan boşluk.
    fn cubuk_arasi(&self) -> i32 {
        (8.0 * self.widget.window().scale_factor()) as i32
    }

    /// `dx, dy`: farenin, basıldığı noktaya göre pencere içindeki uzaklığı.
    fn tasi(&self, dx: f32, dy: f32) {
        let p = self.widget.window();
        let k = p.scale_factor();
        let (dx, dy) = ((dx * k).round() as i32, (dy * k).round() as i32);
        if !self.d.borrow().tasiniyor {
            if dx.abs() < 4 && dy.abs() < 4 {
                return; // titreyen el tıklamayı sürüklemeye çevirmesin
            }
            self.d.borrow_mut().tasiniyor = true;
            self.d.borrow_mut().kutu = None;
            self.balonu_kapat();
        }
        let yer = p.position();
        let yeni = self.yapisik_yer((yer.x + dx, yer.y + dy));
        if (yeni.x, yeni.y) != (yer.x, yer.y) {
            p.set_position(PhysicalPosition::new(yeni.x, yeni.y));
        }
    }

    /// Köşesi `kose`ye getirilen widget'ın yapışacağı yer: kenarlar, ekranın ortası, görev çubuğu.
    fn yapisik_yer(&self, kose: (i32, i32)) -> Yer {
        let a = self.ayar.borrow();
        let boy = self.widget_boyu();
        let e = self.ekran_bilgisi(kose.0 + boy.0 / 2, kose.1 + boy.1 / 2);
        let pay = (14.0 * self.widget.window().scale_factor()) as i32;
        let mut y = a.yer();
        y.yapistir(kose, boy, &e, self.cubuk_arasi(), pay, a.tarz == CIZGI, a.tarz == CIZGI && a.cizgi_tam);
        y
    }

    fn birak(self: &Rc<Self>) {
        let tasindi = std::mem::take(&mut self.d.borrow_mut().tasiniyor);
        self.d.borrow_mut().tik_yut = tasindi;
        if !tasindi {
            return;
        }
        let p = self.widget.window().position();
        let yer = self.yapisik_yer((p.x, p.y));
        self.ayar.borrow_mut().yeri_ayarla(yer);
        self.guncelle(); // kısa çizginin dolma yönü yere göre değişir
        self.yerlestir();
        self.yeri_doldur();
        self.kaydet_yakinda();
    }

    /// Kenar çizgisi alttaki pencereyi engellemez: tıklama altına geçer. Fare yarım saniye durursa
    /// vakit kutusu açılır ve çizgi, fare ayrılana kadar tıklanabilir olur.
    fn cizgiyi_izle(self: &Rc<Self>) {
        self.fare.stop();
        let cizgi = self.ayar.borrow().tarz == CIZGI;
        let gecir = |evet| {
            self.widget.window().with_winit_window(|w| sistem::gecirgen_yap(w, evet));
        };
        if !cizgi || sistem::fare_yeri().is_none() {
            self.d.borrow_mut().cizgide = None;
            return gecir(false);
        }
        let k = self.widget.window().scale_factor();
        let (p, (w, h)) = (self.widget.window().position(), self.widget_boyu());
        let ustunde = sistem::fare_yeri().is_some_and(|n| Alan { x: p.x, y: p.y, w, h }.icinde(n, (2.0 * k) as i32));
        let (gorunur, tasiniyor, bekliyor, balon) = {
            let d = self.d.borrow();
            (d.gorunur, d.tasiniyor, d.bekleyen.is_some(), d.balon)
        };
        // Fare çizgiden açılan kutuya geçtiyse kutu kapanmaz.
        let kutuda = balon.is_some() && {
            let b = self.balon.window();
            let (p, s) = (b.position(), b.size());
            sistem::fare_yeri().is_some_and(|n| Alan { x: p.x, y: p.y, w: s.width as i32, h: s.height as i32 }.icinde(n, 0))
        };
        if ustunde && gorunur {
            let bas = *self.d.borrow_mut().cizgide.get_or_insert_with(Instant::now);
            if bas.elapsed() >= Duration::from_millis(500) {
                gecir(false);
                self.balon_kapat.stop();
                if balon.is_none() && !tasiniyor && !bekliyor {
                    self.balon_goster(VAKITLER);
                }
            }
        } else if !kutuda && self.d.borrow_mut().cizgide.take().is_some() {
            self.uzerinde(false);
        }
        let durdu = self.d.borrow().cizgide.is_some_and(|b| b.elapsed() >= Duration::from_millis(500));
        if bekliyor || tasiniyor {
            gecir(false);
        } else if balon.is_none() && !durdu {
            gecir(true);
        }
        self.sonra(&self.fare, 100, |u| u.cizgiyi_izle());
    }

    fn kaydet_yakinda(self: &Rc<Self>) {
        self.sonra(&self.kaydet, 300, |u| u.ayar.borrow().kaydet(&u.dizin.join("seher.json")));
    }

    // ------------------------------------------------------------------ balon

    fn vakit_satirlari(&self) -> (i64, Vec<VakitSatiri>) {
        let d = self.d.borrow();
        let (e, b) = yer::konum(d.yer.0, d.yer.1);
        // Yatsıdan sonra yarının vakitleri gösterilir.
        let gun = vakit::yerel_gun(d.sirada.1);
        let v = vakit::gun_vakitleri(gun, e, b);
        (gun, v.iter().enumerate().map(|(i, &t)| VakitSatiri {
            ad: vakit::ADLAR[i].into(),
            saat: vakit::saat_yaz(t).into(),
            sirada: i == d.sirada.0,
            gecti: t < d.sirada.1,
        }).collect())
    }

    fn yer_adi(&self) -> String {
        let (i, j) = self.d.borrow().yer;
        let il = &yer::iller()[i];
        if j == 0 { il.ad.clone() } else { format!("{}, {}", il.ilceler[j].ad, il.ad) }
    }

    fn vakit_balonunu_doldur(&self) {
        let (gun, v) = self.vakit_satirlari();
        let kalan = self.d.borrow().sirada.1 - simdi().0;
        let b = &self.balon;
        b.set_baslik(self.yer_adi().into());
        b.set_alt_baslik(format!("{} · {} kaldı", vakit::gun_yaz(gun), vakit::sure_yaz(kalan)).into());
        b.set_vakitler(liste(v));
        b.set_vurgu(renk(self.ayar.borrow().renkler[self.d.borrow().kademe.unwrap_or(0)]));
    }

    fn balon_goster(self: &Rc<Self>, tur: i32) {
        let b = &self.balon;
        b.set_tur(tur);
        match tur {
            VAKITLER => self.vakit_balonunu_doldur(),
            GIRDI => {
                let Some(i) = self.d.borrow().bekleyen else { return };
                b.set_baslik(format!("{} vakti girdi", vakit::ADLAR[i]).into());
            }
            _ => {
                b.set_sessiz(self.ayar.borrow().ses_kapali);
                b.set_gizli(simdi().0 < self.d.borrow().gizli);
                b.set_yeni_surum(self.yeni_surum().unwrap_or_default().into());
            }
        }
        self.d.borrow_mut().balon = Some(tur);
        let tepsiden = self.d.borrow_mut().balon_yeri.take();

        // Yatay widget'ın üstünde ya da altında, dikey widget'ın yanında açılır.
        let k = self.widget.window().scale_factor();
        let (bw, bh) = ((b.get_en() * k).ceil() as i32, (b.get_yukseklik() * k).ceil() as i32);
        let (p, (w, h)) = match tepsiden {
            Some((x, y)) => (PhysicalPosition::new(x, y), (1, 1)),
            None => (self.widget.window().position(), self.widget_boyu()),
        };
        let e = self.ekran(p.x + w / 2, p.y + h / 2);
        let ara = (8.0 * k) as i32;
        // Uzun çizgide kutu ortada değil, farenin yanında açılır; fare oraya geçebilsin.
        let fare = sistem::fare_yeri().filter(|_| self.ayar.borrow().tarz == CIZGI && tur != GIRDI && tepsiden.is_none());
        let (ox, oy) = fare.unwrap_or((p.x + w / 2, p.y + h / 2));
        let (x, y) = if w >= h {
            (ox - bw / 2, if p.y + h / 2 > e.y + e.h / 2 { p.y - bh - ara } else { p.y + h + ara })
        } else {
            (if p.x + w / 2 > e.x + e.w / 2 { p.x - bw - ara } else { p.x + w + ara }, oy - bh / 2)
        };
        let yer = PhysicalPosition::new(x.min(e.x + e.w - bw).max(e.x), y.min(e.y + e.h - bh).max(e.y));
        let kur = move |b: &Balon| {
            b.window().set_size(PhysicalSize::new(bw as u32, bh as u32));
            b.window().set_position(yer);
            b.window().with_winit_window(|w| sistem::kucuk_pencere(w, true));
        };
        kur(b);
        let _ = b.show();
        kur(b);
        if tur == GIRDI {
            // Widget beyaz kalır; balon bir süre sonra çekilir, tıklayınca geri gelir.
            self.sonra(&self.balon_kapat, 30_000, |u| u.balonu_kapat());
        }
        if tur == MENU {
            if !cfg!(windows) {
                b.window().with_winit_window(|w| w.focus_window());
            }
            // Menüyü açan sağ tık da "basıldı" sayılır; ilk okuma onu temizler.
            b.window().with_winit_window(sistem::disari_tiklandi);
            self.disariyi_izle(if cfg!(windows) { 40 } else { 500 }); // odağın gelmesi beklenir
        }
    }

    /// Menü açıkken başka bir yere tıklanırsa kapatır.
    fn disariyi_izle(self: &Rc<Self>, ms: u64) {
        self.sonra(&self.disari, ms, |u| {
            if u.d.borrow().balon != Some(MENU) {
                return;
            }
            if u.balon.window().with_winit_window(sistem::disari_tiklandi).unwrap_or(false) {
                u.balonu_kapat();
            } else {
                u.disariyi_izle(40);
            }
        });
    }

    fn balonu_kapat(&self) {
        self.balon_ac.stop();
        self.balon_kapat.stop();
        if self.d.borrow_mut().balon.take().is_some() {
            let _ = self.balon.hide();
        }
    }

    fn uzerinde(self: &Rc<Self>, evet: bool) {
        let acik = self.d.borrow().balon;
        if acik == Some(GIRDI) || self.d.borrow().tasiniyor {
            return;
        }
        if evet {
            self.balon_kapat.stop();
            if acik.is_none() {
                self.sonra(&self.balon_ac, 450, |u| u.balon_goster(VAKITLER));
            }
        } else {
            self.balon_ac.stop();
            self.sonra(&self.balon_kapat, if acik == Some(MENU) { 1200 } else { 350 }, |u| u.balonu_kapat());
        }
    }

    fn tik(self: &Rc<Self>) {
        if std::mem::take(&mut self.d.borrow_mut().tik_yut) {
            return;
        }
        if self.d.borrow().bekleyen.is_some() {
            self.onayla();
        } else {
            ses::sustur(); // onay istenmiyorsa da tıklayınca ezan susar
        }
    }

    // --------------------------------------------------------------- ayarlar

    fn ayarlari_ac(self: &Rc<Self>) {
        self.pencereyi_ac(None);
    }

    fn pencereyi_ac(self: &Rc<Self>, sayfa: Option<i32>) {
        self.balonu_kapat();
        let ilk = self.ayarlar.borrow().is_none();
        if ilk {
            match self.ayarlari_kur() {
                Ok(p) => *self.ayarlar.borrow_mut() = Some(p),
                Err(_) => return,
            }
        }
        self.ayarlari_doldur();
        if let Some(p) = &*self.ayarlar.borrow() {
            if let Some(s) = sayfa {
                p.set_sayfa(s);
            }
            let _ = p.show();
            if ilk {
                self.ortala(p.window());
            }
            p.window().with_winit_window(|w| {
                w.set_minimized(false);
                w.focus_window();
            });
        }
        self.temayi_uygula();
    }

    /// Ayarlar penceresini widget'ın bulunduğu ekranın ortasına, o ekrana sığacak boyda açar.
    fn ortala(&self, p: &slint::Window) {
        let (yer, k) = (self.widget.window().position(), self.widget.window().scale_factor());
        let e = self.ekran(yer.x, yer.y);
        let (w, h) = (((980.0 * k) as i32).min(e.w), ((760.0 * k) as i32).min(e.h - (96.0 * k) as i32));
        p.set_size(PhysicalSize::new(w as u32, h as u32));
        p.set_position(PhysicalPosition::new(e.x + (e.w - w) / 2, e.y + (e.h - h) / 2 - (24.0 * k) as i32));
    }

    fn ayarlari_kur(self: &Rc<Self>) -> Result<Ayarlar, slint::PlatformError> {
        let p = Ayarlar::new()?;
        p.global::<Yardim>().on_cerceve(|w, h, k, o| cerceve(w, h, k, o).into());
        p.global::<Yardim>().on_halka(|o| halka(o).into());
        p.global::<Yardim>().on_nokta(|r| yay(16.2, 3.8, r, 1.0).into());
        p.set_surum(env!("CARGO_PKG_VERSION").into());
        p.set_tepsi_var(cfg!(any(windows, target_os = "macos")));
        p.set_mac(cfg!(target_os = "macos"));
        p.set_tam_ekran_bilgisi_var(cfg!(windows));
        p.set_vakit_adlari(yazilar(&vakit::ADLAR.map(String::from)));
        p.set_palet(liste(renkler::PALET.map(|(ad, r)| PaletRengi { ad: ad.into(), renk: renk(r) }).to_vec()));
        p.set_planlar(liste(renkler::PLANLAR.map(|(ad, not, r)| RenkPlani { ad: ad.into(), not: not.into(), renkler: liste(r.map(renk).to_vec()) }).to_vec()));
        let z = Rc::downgrade(self);
        p.window().on_close_requested(move || {
            if let Some(u) = z.upgrade() {
                if std::mem::take(&mut u.raf.borrow_mut().deneme) {
                    ses::sustur();
                }
            }
            slint::CloseRequestResponse::HideWindow
        });
        macro_rules! bagla {
            ($olay:ident, |$u:ident $(, $x:ident)*| $govde:expr) => {{
                let z = Rc::downgrade(self);
                p.$olay(move |$($x),*| if let Some($u) = z.upgrade() { $govde });
            }};
        }
        bagla!(on_degisti, |u| u.ayarlari_oku());
        bagla!(on_yeri_sec, |u, i| {
            {
                let mut a = u.ayar.borrow_mut();
                let mut y = a.yer();
                if a.tarz == CIZGI { y.kenari_sec(i) } else { y.noktayi_sec(i) }
                a.yeri_ayarla(y);
            }
            u.pencere(|p| p.set_yon(u.ayar.borrow().dikey as i32));
            u.ayarlari_oku();
        });
        bagla!(on_ekran_degisti, |u| {
            let e = u.pencere(|p| p.get_ekran()).unwrap_or(0) as usize;
            if let Some(e) = u.ekranlar().get(e) {
                let mut a = u.ayar.borrow_mut();
                let y = a.yer();
                a.yeri_ayarla(Yer { x: e.x + e.w / 2, y: e.y + e.h / 2, ..y });
            }
            u.uygula();
            u.yeri_doldur();
        });
        bagla!(on_plan_sec, |u, i| {
            u.ayar.borrow_mut().renkler = renkler::PLANLAR[i as usize].2;
            u.renkleri_doldur(true);
            u.uygula();
        });
        bagla!(on_renk_sec, |u, i| u.rengi_ayarla(renkler::PALET[i as usize].1, true));
        bagla!(on_bilgi_goster, |u, i| {
            let dk = u.ayar.borrow().esik[i as usize];
            // Örnek olarak ikindiden önceki hatırlatma.
            if let Some(b) = bilgi::kaldi(3, simdi().0 + dk as i64 * 60, dk, i as usize + 1) {
                u.bilgi_goster(b);
            }
        });
        bagla!(on_surgu_degisti, |u| {
            if let Some(s) = u.pencere(|p| [p.get_ton(), p.get_canlilik(), p.get_koyuluk()]) {
                u.rengi_ayarla(renkler::surguden(s), false);
            }
        });
        bagla!(on_kod_yaz, |u, k, bitti| match renkler::oku(&k) {
            Some(c) => u.rengi_ayarla(renkler::okunur_yap(c), true),
            None if bitti => u.renkleri_doldur(false),
            None => {}
        });
        bagla!(on_ara, |u, m| u.yerleri_listele(&m));
        bagla!(on_yer_sec, |u, i, j| {
            u.yeri_degistir(i as usize, j as usize);
            u.uygula();
            u.ayarlari_doldur_vakitler();
        });
        bagla!(on_ses_dinle, |u, k| u.sesi_dinle(&k));
        bagla!(on_ses_sec, |u, i, k| u.sesi_sec(i as usize, &k));
        bagla!(on_duzey_bitti, |u| {
            let k = u.pencere(|p| p.get_secili_sesler().row_data(0)).flatten();
            if let (true, Some(k)) = (ses::calan().is_empty(), k) {
                u.sesi_dinle(&k.anahtar);
            }
        });
        bagla!(on_duzen_degisti, |u| u.ses_duzenini_oku());
        bagla!(on_raf_islem, |u, i| u.raf_islemi(i as usize));
        bagla!(on_raf_degisti, |u| {
            {
                let mut r = u.raf.borrow_mut();
                r.not.clear();
                r.silinecek.clear();
            }
            u.sesleri_tazele();
        });
        bagla!(on_ses_ekle, |u| {
            let mut r = u.raf.borrow_mut();
            if r.secici.is_none() {
                r.secici = u.pencere(|p| p.window().with_winit_window(sistem::dosya_sec)).flatten();
            }
        });
        bagla!(on_kademe_degisti, |u| u.renkleri_doldur(true));
        bagla!(on_dini_degisti, |u| u.dini_gunleri_doldur());
        bagla!(on_imsakiye_degisti, |u| u.imsakiyeyi_doldur());
        bagla!(on_surum_islem, |u| u.surum_islemi());
        bagla!(on_indirme_sayfasi, |_u| sistem::ac(&guncelle::indirme_sayfasi()));
        bagla!(on_kaynak_kodu, |_u| sistem::ac(guncelle::DEPO));
        bagla!(on_kaydi_ac, |_u| kayit::ac());
        bagla!(on_bildirim_ac, |u| {
            if u.gonderim.hal() != bildirim::Hal::Gidiyor {
                u.gonderim.sifirla();
            }
            u.pencere(|p| p.set_bildirim_kaydi(kayit::son_satirlar().into()));
            u.geneli_doldur();
        });
        bagla!(on_bildirim_gonder, |u| {
            if let Some(b) = u.pencere(yazilan_bildirim).filter(|b| !b.mesaj.is_empty()) {
                u.gonderim.gonder(b);
            }
            u.geneli_doldur();
        });
        bagla!(on_bildirim_github, |u| {
            if let Some(b) = u.pencere(yazilan_bildirim) {
                bildirim::githubda_ac(&b);
            }
        });
        bagla!(on_ses_klasoru, |u| sistem::klasor_ac(&u.sesler()));
        bagla!(on_baslat_degisti, |u| {
            if let Some(v) = u.pencere(|p| p.get_baslat()) {
                sistem::baslat_ayarla(v);
            }
        });
        Ok(p)
    }

    fn pencere<R>(&self, f: impl FnOnce(&Ayarlar) -> R) -> Option<R> {
        self.ayarlar.borrow().as_ref().map(f)
    }

    /// Ayarları pencereye yazar.
    fn ayarlari_doldur(self: &Rc<Self>) {
        let a = self.ayar.borrow().clone();
        self.pencere(|p| {
            p.set_tarz(a.tarz);
            p.set_yon(a.dikey as i32);
            p.set_akis(a.dolsun as i32);
            p.set_saniye(a.saniye);
            p.set_boy(a.boy as f32);
            p.set_cizgi_tam(a.cizgi_tam);
            p.set_halka_icerik(a.halka_icerik);
            p.set_halka_zemin(a.halka_zemin);
            p.set_cubuk_en_cok(self.cubuk_en_cok(a.dikey));
            p.set_cubuk_uzunluk(a.cubuk_uzunluk as f32);
            p.set_cubuk_kalinlik(a.cubuk_kalinlik as f32);
            p.set_tema(a.tema);
            p.set_esik1(a.esik[0] as f32);
            p.set_esik2(a.esik[1] as f32);
            p.set_onay(a.onay);
            p.set_tam_ekran(a.vakitte_gorun as i32);
            p.set_bilgi_kapsul(a.bilgi_kapsul as i32);
            p.set_bilgi_sayac(a.bilgi_sayac as i32);
            p.set_bilgi_renkli(a.bilgi_renkli as i32);
            p.set_vakte_gore(a.vakte_gore as i32);
            p.set_ses_kapali(a.ses_kapali);
            p.set_duzey(a.duzey as f32);
            p.set_az_kalinca(a.az_kalinca);
            p.set_sesli_vakitler(liste(a.sesli_vakitler.to_vec()));
            p.set_ustte(a.ustte);
            p.set_tepsi(a.tepsi);
            p.set_menu_suresi(a.menu_suresi);
            p.set_surum_denetle(a.surum_denetle);
            p.set_baslat(sistem::baslat_acik());
            ornegi_doldur(p, &a);
        });
        self.geneli_doldur();
        self.yeri_doldur();
        self.renkleri_doldur(true);
        self.sesleri_tazele();
        self.yerleri_listele("");
        self.ayarlari_doldur_vakitler();
    }

    /// Görünüm sayfasındaki küçük ekranı doldurur.
    fn yeri_doldur(&self) {
        let a = self.ayar.borrow().clone();
        let y = a.yer();
        let (w, h) = self.widget_boyu();
        let (x0, y0) = self.d.borrow().kutu.map_or((y.x, y.y), |k| (k.0, k.1));
        let e = self.ekran_bilgisi(y.x, y.y);
        let ekranlar = self.ekranlar();
        let pay = |v: i32, bas: i32, bos: i32| if bos > 0 { ((v - bas) as f32 / bos as f32).clamp(0.0, 1.0) } else { 0.5 };
        self.pencere(|p| {
            p.set_yer(if a.tarz == CIZGI { y.kenar() } else { y.nokta() });
            p.set_yer_x(pay(x0, e.alan.x, e.alan.w - w));
            p.set_yer_y(pay(y0, e.alan.y, e.alan.h - h));
            p.set_cubuk_var(e.cubuk.is_some());
            p.set_ekranlar(liste((1..=ekranlar.len()).map(|i| i.to_string().into()).collect()));
            p.set_ekran(ekranlar.iter().position(|x| *x == e.alan).unwrap_or(0) as i32);
            p.set_halka_acik(self.halka_acik(a.halka_zemin));
        });
    }

    fn ayarlari_doldur_vakitler(&self) {
        let (gun, v) = self.vakit_satirlari();
        let (i, j) = self.d.borrow().yer;
        self.pencere(|p| {
            p.set_il(i as i32);
            p.set_ilce(j as i32);
            p.set_yer_adi(self.yer_adi().into());
            p.set_tarih(vakit::gun_yaz(gun).into());
            p.set_vakitler(liste(v));
        });
        self.imsakiyeyi_doldur();
        self.dini_gunleri_doldur();
    }

    // --------------------------------------------------------------- renkler

    /// Seçili kademenin rengini değiştirir.
    fn rengi_ayarla(self: &Rc<Self>, c: u32, surguleri_yaz: bool) {
        let k = self.pencere(|p| p.get_kademe()).unwrap_or(0) as usize;
        self.ayar.borrow_mut().renkler[k] = c;
        self.renkleri_doldur(surguleri_yaz);
        self.uygula();
    }

    /// Sürgü oynarken sürgülerin kendisi yazılmaz; yuvarlama yüzünden elden kaçmasınlar.
    fn renkleri_doldur(&self, surguleri_yaz: bool) {
        let r = self.ayar.borrow().renkler;
        self.pencere(|p| {
            let c = r[p.get_kademe() as usize];
            if surguleri_yaz {
                let [t, d, k] = renkler::surguler(c);
                (p.set_ton(t), p.set_canlilik(d), p.set_koyuluk(k));
            }
            p.set_boyalar(liste(r.map(boya).to_vec()));
            p.set_seritler(liste(renkler::seritler([p.get_ton(), p.get_canlilik(), p.get_koyuluk()]).map(renk).to_vec()));
            p.set_kod(renkler::yaz(c).into());
            p.set_plan(renkler::PLANLAR.iter().position(|x| x.2 == r).map_or(-1, |i| i as i32));
            p.set_renk_sirasi(renkler::PALET.iter().position(|x| x.1 == c).map_or(-1, |i| i as i32));
        });
    }

    // ---------------------------------------------------------------- sesler

    /// Sesin görünen adı ve süresi. Dosyası silinmişse yerine çalacak olan söylenir.
    fn ses_bilgisi(&self, anahtar: &str) -> (String, u32) {
        if anahtar.is_empty() {
            return ("Sessiz".into(), 0);
        }
        if let Some(k) = ses::KISA.iter().find(|k| k.anahtar == anahtar) {
            return (k.ad.into(), k.saniye);
        }
        let Ok(m) = std::fs::metadata(self.sesler().join(anahtar)) else {
            return (format!("{} (dosya yok, {} çalar)", dosya_adi(anahtar.rsplit('/').next().unwrap_or("")), ses::KISA[0].ad), 0);
        };
        if let Some(e) = ezan::liste().iter().find(|e| e.anahtar() == anahtar) {
            return (e.ad.clone(), e.sure);
        }
        let kimlik = (anahtar.to_string(), m.len());
        let bilinen = self.raf.borrow().sureler.get(&kimlik).copied();
        let sure = bilinen.unwrap_or_else(|| {
            let t = ses::suresi(&self.sesler().join(anahtar)).unwrap_or(0);
            self.raf.borrow_mut().sureler.insert(kimlik, t);
            t
        });
        (dosya_adi(anahtar.rsplit('/').next().unwrap_or("")), sure)
    }

    /// "sesler/ezan" klasöründeki dosyalar; listedekilerden olmayanlar da çıkar.
    fn ezan_dosyalari(&self) -> Vec<String> {
        let mut l: Vec<String> = ses::dosyalar(&self.sesler().join("ezan")).into_iter().map(|d| format!("ezan/{}", d.0)).collect();
        l.sort_by_key(|k| ezan::liste().iter().position(|e| e.anahtar() == *k).unwrap_or(usize::MAX));
        l
    }

    /// Klasöre, indirmelere ve çalan sese bakıp Sesler sayfasını tazeler.
    fn sesleri_tazele(self: &Rc<Self>) {
        self.bitenleri_isle();
        let a = self.ayar.borrow().clone();
        let ezanlar = self.ezan_dosyalari();
        let kendi: Vec<String> = ses::dosyalar(&self.sesler()).into_iter().map(|d| d.0).collect();

        let satir = |baslik: &str, anahtar: &str| {
            let (ad, sure) = self.ses_bilgisi(anahtar);
            SesSatiri { baslik: baslik.into(), ad: ad.into(), sure: sure_kisa(sure), anahtar: anahtar.into() }
        };
        let mut secenekler = vec![satir("", "")];
        let kisalar: Vec<String> = ses::KISA.iter().map(|k| k.anahtar.into()).collect();
        for (baslik, l) in [("Kısa sesler", &kisalar), ("Ezanlar", &ezanlar), ("Kendi seslerin", &kendi)] {
            // Süresi bulunamayan dosya çalınamıyordur; seçenekler arasına girmez.
            let calinan = l.iter().filter(|k| self.ses_bilgisi(k).1 > 0);
            secenekler.extend(calinan.enumerate().map(|(i, k)| satir(if i == 0 { baslik } else { "" }, k)));
        }
        let secili: Vec<SesSatiri> = if a.vakte_gore {
            ["İmsak", "Öğle", "İkindi", "Akşam", "Yatsı"].iter().zip(&a.vakit_sesleri).map(|(v, k)| satir(v, k)).collect()
        } else {
            vec![satir("Bütün vakitler", &a.ses)]
        };

        let tur = self.pencere(|p| p.get_raf_turu()).unwrap_or(0);
        let sureler: HashMap<String, u32> = ezanlar.iter().chain(&kendi).map(|k| (k.clone(), self.ses_bilgisi(k).1)).collect();
        let r = self.raf.borrow();
        let kendi_raf = |k: &String| {
            let ad = dosya_adi(k.rsplit('/').next().unwrap_or(""));
            let sure = sureler.get(k).copied().unwrap_or(0);
            RafSatiri { ad: ad.into(), not: if sure == 0 { "çalınamıyor" } else { "" }.into(), sure: sure_kisa(sure), anahtar: k.into(), islem: if r.silinecek == *k { "Silinsin mi?" } else { "Sil" }.into(), bekle: false }
        };
        let raf: Vec<RafSatiri> = match tur {
            0 => ses::KISA.iter().map(|k| RafSatiri { ad: k.ad.into(), not: k.not.into(), sure: sure_kisa(k.saniye), anahtar: k.anahtar.into(), ..Default::default() }).collect(),
            1 => ezan::liste().iter().enumerate().map(|(i, e)| {
                let k = e.anahtar();
                let iniyor = r.indirmeler.get(&i);
                let islem = if let Some(x) = iniyor {
                    format!("İniyor, %{}", x.yuzde())
                } else if ezanlar.contains(&k) {
                    "Sil".into()
                } else if r.olmayanlar.contains(&i) {
                    "Yeniden dene".into()
                } else {
                    format!("İndir, {:.1} MB", e.boyut as f64 / 1_048_576.0).replace('.', ",")
                };
                RafSatiri { ad: e.ad.as_str().into(), not: e.okuyan.as_str().into(), sure: sure_kisa(e.sure), anahtar: k.into(), islem: islem.into(), bekle: iniyor.is_some() }
            }).chain(ezanlar.iter().filter(|k| !ezan::liste().iter().any(|e| e.anahtar() == **k)).map(kendi_raf)).collect(),
            _ => kendi.iter().map(kendi_raf).collect(),
        };
        self.pencere(|p| {
            // Değişmeyen liste yeniden yazılmaz; yoksa kaydırılan yer kaybolur.
            macro_rules! yaz {
                ($al:ident, $ver:ident, $yeni:expr) => {{
                    let yeni = $yeni;
                    if p.$al().iter().ne(yeni.iter().cloned()) {
                        p.$ver(liste(yeni));
                    }
                }};
            }
            yaz!(get_ses_secenekleri, set_ses_secenekleri, secenekler);
            yaz!(get_secili_sesler, set_secili_sesler, secili);
            yaz!(get_raf, set_raf, raf);
            p.set_calan(ses::calan().into());
            p.set_ses_notu(r.not.as_str().into());
        });
    }

    /// Biten indirmeleri ve dosya seçme penceresinin sonucunu alır.
    fn bitenleri_isle(self: &Rc<Self>) {
        let mut r = self.raf.borrow_mut();
        let biten: Vec<(usize, ezan::Hal)> = r.indirmeler.iter().map(|(i, x)| (*i, x.hal())).filter(|x| x.1 != ezan::Hal::Iniyor).collect();
        let mut cal = None;
        for (i, hal) in biten {
            r.indirmeler.remove(&i);
            let bekleniyordu = r.dinlenecek.take_if(|d| *d == i).is_some();
            if hal == ezan::Hal::Indi {
                r.not.clear();
                cal = bekleniyordu.then_some(i);
            } else {
                r.olmayanlar.insert(i);
                r.not = format!("{} inmedi. İnternet bağlantını denetleyip yeniden dene.", ezan::liste()[i].ad);
            }
        }
        let secilen = r.secici.as_ref().and_then(|s| s.try_recv().ok());
        if secilen.is_some() {
            r.secici = None;
        }
        match secilen {
            Some(Some(dosyalar)) if !dosyalar.is_empty() => {
                let sonuc: Vec<_> = dosyalar.iter().map(|d| ses::ekle(d, &self.sesler())).collect();
                r.not = match (sonuc.iter().find_map(|s| s.as_ref().err()), sonuc.as_slice()) {
                    (Some(h), _) => h.to_string(),
                    (_, [Ok(ad)]) => format!("{} eklendi.", dosya_adi(ad)),
                    (_, l) => format!("{} ses eklendi.", l.len()),
                };
                self.pencere(|p| p.set_raf_turu(2));
            }
            Some(None) => sistem::klasor_ac(&self.sesler()), // dosya seçme penceresi yok
            _ => {}
        }
        drop(r);
        if let Some(i) = cal {
            self.sesi_dinle(&ezan::liste()[i].anahtar());
        }
    }

    /// Dinle düğmesi: çalıyorsa susturur, inmemiş ezanı önce indirir.
    fn sesi_dinle(self: &Rc<Self>, anahtar: &str) {
        let ezan = ezan::liste().iter().position(|e| e.anahtar() == anahtar);
        if !ses::calan().is_empty() && ses::calan() == anahtar {
            ses::sustur();
        } else if let Some(i) = ezan.filter(|_| !self.sesler().join(anahtar).exists()) {
            self.ezani_indir(i);
            self.raf.borrow_mut().dinlenecek = Some(i);
        } else {
            ses::cal(anahtar, self.ayar.borrow().duzey, &self.sesler());
            let mut r = self.raf.borrow_mut();
            (r.deneme, r.dinlenecek) = (true, None);
        }
        self.sesleri_tazele();
    }

    fn ezani_indir(&self, i: usize) {
        let mut r = self.raf.borrow_mut();
        r.olmayanlar.remove(&i);
        r.not.clear();
        let klasor = self.sesler();
        r.indirmeler.entry(i).or_insert_with(|| ezan::indir(&ezan::liste()[i], &klasor));
    }

    fn sesi_sec(self: &Rc<Self>, satir: usize, anahtar: &str) {
        {
            let mut a = self.ayar.borrow_mut();
            if a.vakte_gore { a.vakit_sesleri[satir] = anahtar.into() } else { a.ses = anahtar.into() }
        }
        self.kaydet_yakinda();
        // Kısa sesler seçilince bir kez duyulur; ezan için Dinle düğmesi var.
        if !anahtar.is_empty() && ses::calan() != anahtar && self.ses_bilgisi(anahtar).1 <= UZUN_SN {
            self.sesi_dinle(anahtar);
        }
        self.sesleri_tazele();
    }

    fn ses_duzenini_oku(self: &Rc<Self>) {
        {
            let mut a = self.ayar.borrow_mut();
            a.vakte_gore = self.pencere(|p| p.get_vakte_gore()) == Some(1);
            // İlk geçişte bütün vakitler, o ana kadarki sesle başlar.
            if a.vakte_gore && a.vakit_sesleri == Ayar::default().vakit_sesleri {
                a.vakit_sesleri = std::array::from_fn(|_| a.ses.clone());
            }
        }
        self.kaydet_yakinda();
        self.sesleri_tazele();
    }

    /// Raftaki satırın düğmesi: İndir ya da Sil.
    fn raf_islemi(self: &Rc<Self>, i: usize) {
        let Some(s) = self.pencere(|p| p.get_raf().row_data(i)).flatten() else { return };
        let anahtar = s.anahtar.to_string();
        let listede = ezan::liste().iter().position(|e| e.anahtar() == anahtar);
        let yol = self.sesler().join(&anahtar);
        if let (Some(e), false) = (listede, yol.exists()) {
            self.ezani_indir(e);
        } else if listede.is_none() && self.raf.borrow().silinecek != anahtar {
            // Kullanıcının kendi dosyası geri gelmez; ikinci tıklama istenir.
            self.raf.borrow_mut().silinecek = anahtar;
        } else {
            if ses::calan() == anahtar {
                ses::sustur();
            }
            let silindi = std::fs::remove_file(&yol).is_ok();
            {
                let mut r = self.raf.borrow_mut();
                r.silinecek.clear();
                r.not = if silindi { String::new() } else { "Dosya silinemedi; başka bir program kullanıyor olabilir.".into() };
            }
            if silindi {
                let mut a = self.ayar.borrow_mut();
                let a = &mut *a;
                for k in a.vakit_sesleri.iter_mut().chain([&mut a.ses]).filter(|k| **k == anahtar) {
                    *k = ses::KISA[0].anahtar.into();
                }
            }
            self.kaydet_yakinda();
        }
        self.sesleri_tazele();
    }

    /// Seçili ayın ya da Ramazan'ın vakit tablosu.
    fn imsakiyeyi_doldur(&self) {
        let (i, j) = self.d.borrow().yer;
        let (e, b) = yer::konum(i, j);
        let bugun = vakit::yerel_gun(simdi().0);
        let t = dini::takvim();
        self.pencere(|p| {
            let (ilk, adet) = if p.get_imsakiye_tur() == 1 {
                // Oklar Ramazandan Ramazana geçer; 0, bitmemiş ilk Ramazandır.
                let l = t.ramazanlar();
                let ilk = l.iter().position(|r| r.0 + r.1 > bugun).unwrap_or(l.len() - 1) as i32;
                let i = (ilk + p.get_imsakiye_ay()).clamp(0, l.len() as i32 - 1);
                p.set_imsakiye_ay(i - ilk);
                let (gun, adet, yil) = l[i as usize];
                p.set_imsakiye_baslik(format!("Ramazan {yil}").into());
                (gun, adet)
            } else {
                let (y, a, _) = vakit::tarih(bugun);
                let ay = y * 12 + a as i64 - 1 + p.get_imsakiye_ay() as i64;
                let bas = |ay: i64| vakit::gun_no(ay.div_euclid(12), ay.rem_euclid(12) + 1, 1);
                p.set_imsakiye_baslik(format!("{} {}", vakit::AYLAR[ay.rem_euclid(12) as usize], ay.div_euclid(12)).into());
                (bas(ay), bas(ay + 1) - bas(ay))
            };
            p.set_imsakiye_bugun((bugun - ilk).clamp(0, adet) as i32);
            p.set_imsakiye(liste((ilk..ilk + adet).map(|gun| {
                let yazi = vakit::gun_yaz(gun);
                let mut k = yazi.split(' ');
                let (g, ay, ad) = (k.next().unwrap_or(""), k.next().unwrap_or(""), k.next().unwrap_or(""));
                ImsakiyeGunu {
                    gun: format!("{g} {} {}", kisa(ay), gun_kisa(ad)).into(),
                    hicri: t.hicri(gun).into(),
                    vakitler: yazilar(&vakit::gun_vakitleri(gun, e, b).map(vakit::saat_yaz)),
                    bugun: gun == bugun,
                    ozel: t.ozel(gun).into(),
                }
            }).collect()));
        });
    }

    fn dini_gunleri_doldur(&self) {
        let bugun = vakit::yerel_gun(simdi().0);
        let t = dini::takvim();
        self.pencere(|p| {
            // 0: dini günü kalan ilk yıl.
            let (ilk, son) = t.yillar();
            let yil = |g: i64| vakit::tarih(g).0;
            if p.get_dini_yil() == 0 {
                p.set_dini_yil(t.gunler.iter().find(|g| g.0 >= bugun).map_or(son, |g| yil(g.0)) as i32);
            }
            let secili = (p.get_dini_yil() as i64).clamp(ilk, son);
            p.set_dini_yil(secili as i32);
            p.set_dini_gunler(liste(t.gunler.iter().filter(|g| yil(g.0) == secili).map(|(gun, ad)| {
                let yazi = vakit::gun_yaz(*gun);
                let (tarih, gun_adi) = yazi.rsplit_once(' ').unwrap_or((&yazi, ""));
                DiniGun {
                    ad: ad.as_str().into(),
                    hicri: t.hicri(*gun).into(),
                    tarih: format!("{tarih} {} {gun_adi}", vakit::tarih(*gun).0).into(),
                    kalan: match gun - bugun {
                        0 => "bugün".into(),
                        n if n > 0 => format!("{n} gün").into(),
                        _ => "geçti".into(),
                    },
                }
            }).collect()));
        });
    }

    /// Arama sonuçları; kutu boşken seçili yer ve ilin bütün ilçeleri.
    fn yeri_degistir(&self, i: usize, j: usize) {
        let il = &yer::iller()[i];
        let mut a = self.ayar.borrow_mut();
        (a.il, a.ilce) = (il.ad.clone(), il.ilceler[j].ad.clone());
        let mut d = self.d.borrow_mut();
        d.yer = (i, j);
        (d.sirada, d.kademe, d.bekleyen) = ((0, 0), None, None);
    }

    fn yerleri_listele(&self, metin: &str) {
        let bos = metin.trim().is_empty();
        let (si, sj) = self.d.borrow().yer;
        let l = if bos {
            let n = yer::iller()[si].ilceler.len();
            std::iter::once((si, sj)).chain((0..n).filter(|&j| j != sj).map(|j| (si, j))).collect()
        } else {
            yer::ara(metin)
        };
        let baslik = if bos { format!("{}: {} yer", yer::iller()[si].ad, l.len()) } else { format!("{} sonuç", l.len()) };
        self.pencere(|p| {
            p.set_yer_sayisi(baslik.into());
            p.set_yerler(liste(l.into_iter().map(yer_satiri).collect()));
        });
    }

    /// Penceredeki değerleri ayarlara alır.
    fn ayarlari_oku(self: &Rc<Self>) {
        self.pencere(|p| {
            let mut a = self.ayar.borrow_mut();
            if a.tarz != p.get_tarz() {
                a.tarzi_sec(p.get_tarz()); // yeni tarz kendi yerinde ve yönünde açılır
                p.set_yon(a.dikey as i32);
            } else {
                let mut y = a.yer();
                y.dikey = p.get_yon() == 1;
                if y.dikey && y.yas_y == yerlesim::CUBUKTA {
                    y.yas_y = yerlesim::SON; // dikey widget görev çubuğuna sığmaz
                }
                a.yeri_ayarla(y);
            }
            a.cizgi_tam = p.get_cizgi_tam();
            a.halka_icerik = p.get_halka_icerik();
            a.halka_zemin = p.get_halka_zemin();
            a.dolsun = p.get_akis() == 1;
            a.saniye = p.get_saniye();
            a.boy = p.get_boy() as f64;
            // Yön değişince ekranın öteki kenarı esas alınır.
            let dikey = a.dikey;
            drop(a);
            let en_cok = self.cubuk_en_cok(dikey);
            let mut a = self.ayar.borrow_mut();
            p.set_cubuk_en_cok(en_cok);
            p.set_cubuk_uzunluk(p.get_cubuk_uzunluk().min(en_cok));
            a.cubuk_uzunluk = p.get_cubuk_uzunluk().round() as i32;
            a.cubuk_kalinlik = p.get_cubuk_kalinlik().round() as i32;
            a.tema = p.get_tema();
            a.esik = [p.get_esik1().round() as i32, p.get_esik2().round() as i32];
            a.onay = p.get_onay();
            a.vakitte_gorun = p.get_tam_ekran() == 1;
            a.bilgi_kapsul = p.get_bilgi_kapsul() == 1;
            a.bilgi_sayac = p.get_bilgi_sayac() == 1;
            a.bilgi_renkli = p.get_bilgi_renkli() == 1;
            a.ses_kapali = p.get_ses_kapali();
            a.duzey = p.get_duzey().round() as i32;
            ses::duzeyi_ayarla(a.duzey);
            a.az_kalinca = p.get_az_kalinca();
            for (i, sesli) in p.get_sesli_vakitler().iter().take(6).enumerate() {
                a.sesli_vakitler[i] = sesli;
            }
            a.ustte = p.get_ustte();
            a.tepsi = p.get_tepsi();
            a.menu_suresi = p.get_menu_suresi();
            a.surum_denetle = p.get_surum_denetle();
            ornegi_doldur(p, &a);
        });
        self.d.borrow_mut().kademe = None;
        self.temayi_uygula();
        self.uygula();
        self.yeri_doldur();
    }

    /// Değişen ayarı widget'a yansıtır ve kaydeder.
    fn uygula(self: &Rc<Self>) {
        self.guncelle();
        self.d.borrow_mut().kutu = None;
        self.yerlestir();
        self.cizgiyi_izle();
        let ustte = self.ayar.borrow().ustte;
        self.widget.window().with_winit_window(|w| {
            use winit::window::WindowLevel::*;
            w.set_window_level(if ustte { AlwaysOnTop } else { Normal });
        });
        self.tepsiyi_tazele();
        self.kaydet_yakinda();
    }

    fn temayi_uygula(&self) {
        let tema = self.ayar.borrow().tema;
        self.pencere(|p| {
            let boya = |koyu: bool| {
                let t = p.global::<Tema>();
                if t.get_koyu() != koyu {
                    t.set_koyu(koyu);
                }
            };
            if tema != 2 {
                boya(tema == 1); // pencere henüz oluşmadıysa da doğru renkle açılsın
            }
            p.window().with_winit_window(|w| {
                use winit::window::Theme::*;
                let koyu = if tema == 2 { sistem::koyu_mu(w).unwrap_or(true) } else { tema == 1 };
                boya(koyu);
                let baslik = if koyu { Dark } else { Light };
                if w.theme() != Some(baslik) && (tema != 2 || cfg!(windows)) {
                    w.set_theme(Some(baslik));
                }
            });
        });
    }

    // ------------------------------------------------- sürüm ve bildirim alanı

    /// Bilinen yeni sürüm.
    fn yeni_surum(&self) -> Option<String> {
        match self.guncelleme.hal() {
            Hal::Var(y) | Hal::Iniyor(y) | Hal::Indi(y) | Hal::Olmadi(_, Some(y)) => Some(y.surum),
            _ => None,
        }
    }

    /// Zamanı gelince yeni sürüme bakar; indirme bitince geçişi başlatır.
    fn surumu_izle(self: &Rc<Self>) {
        let an = simdi().0;
        let vakti = an >= self.d.borrow().denetim && an - self.guncelleme.son() >= GUN_SN;
        if self.ayar.borrow().surum_denetle && vakti {
            self.d.borrow_mut().denetim = an + YENIDEN_DENETIM_SN;
            self.guncelleme.denetle(&self.dizin);
        }
        #[cfg(windows)]
        if let Hal::Indi(_) = self.guncelleme.hal() {
            if !self.d.borrow().gecis {
                self.surume_gec();
            }
        }
    }

    /// Genel sayfasındaki sürüm düğmesi.
    fn surum_islemi(self: &Rc<Self>) {
        match self.guncelleme.hal() {
            #[cfg(windows)]
            Hal::Var(_) | Hal::Olmadi(_, Some(_)) => self.guncelleme.indir(),
            #[cfg(not(windows))]
            Hal::Var(_) => sistem::ac(&guncelle::indirme_sayfasi()),
            _ => self.guncelleme.denetle(&self.dizin),
        }
        self.geneli_doldur();
    }

    /// İnen sürümü yerine koyup açar. Yenisi açıldığını bildirince bu kopya kapanır, bildirmezse eskisi geri gelir.
    #[cfg(windows)]
    fn surume_gec(self: &Rc<Self>) {
        self.kaydet.stop();
        self.ayar.borrow().kaydet(&self.dizin.join("seher.json"));
        self.kilit.borrow_mut().take();
        match guncelle::Gecis::basla(&self.dizin) {
            Ok(g) => {
                ses::sustur();
                self.balonu_kapat();
                self.d.borrow_mut().gecis = true;
                self.widget.window().with_winit_window(|w| {
                    w.set_visible(false);
                    sistem::tepsi(w, None, false);
                });
                self.d.borrow_mut().gorunur = false;
                self.gecisi_bekle(Rc::new(RefCell::new(Some(g))));
            }
            Err(h) => self.gecis_olmadi(&h),
        }
    }

    #[cfg(windows)]
    fn gecisi_bekle(self: &Rc<Self>, g: Rc<RefCell<Option<guncelle::Gecis>>>) {
        self.sonra(&self.gecis_saati, 200, move |u| {
            let sonuc = g.borrow_mut().as_mut().and_then(|x| x.sonuc());
            match sonuc {
                None => u.gecisi_bekle(g.clone()),
                Some(true) => {
                    kayit::yaz("Yeni sürüm açıldı, eskisi kapanıyor");
                    let _ = slint::quit_event_loop();
                }
                Some(false) => {
                    if let Some(x) = g.borrow_mut().take() {
                        x.geri_al();
                    }
                    u.gecis_olmadi("yeni sürüm açılmadı");
                }
            }
        });
    }

    #[cfg(windows)]
    fn gecis_olmadi(self: &Rc<Self>, neden: &str) {
        *self.kilit.borrow_mut() = File::create(self.dizin.join("seher.lock")).ok().filter(|k| k.try_lock().is_ok());
        kayit::yaz(format!("SORUN: Güncellenemedi: {neden}"));
        let Hal::Indi(y) = self.guncelleme.hal() else { return };
        self.guncelleme.hali_ayarla(Hal::Olmadi(format!("Güncellenemedi: {neden}. Eski sürüm geri geldi."), Some(y)));
        self.d.borrow_mut().gecis = false;
        self.geneli_doldur();
    }

    /// Genel sayfasının değişen bölümleri: sürüm ve son sorun.
    fn geneli_doldur(&self) {
        let hal = self.guncelleme.hal();
        let (durum, dugme) = match &hal {
            Hal::Bos if self.guncellendi => (format!("{} sürümüne güncellendi.", env!("CARGO_PKG_VERSION")), "Şimdi bak"),
            Hal::Bos => (format!("Seher {}.{}", env!("CARGO_PKG_VERSION"), if self.ayar.borrow().surum_denetle { " Günde bir kez sessizce bakar." } else { "" }), "Şimdi bak"),
            Hal::Denetleniyor => ("Bakılıyor…".into(), "Şimdi bak"),
            Hal::Guncel => (format!("Seher {} güncel. Son bakış: {}", env!("CARGO_PKG_VERSION"), vakit::saat_yaz(self.guncelleme.son())), "Şimdi bak"),
            Hal::Var(y) => (format!("Yeni sürüm var: {}", y.surum), if cfg!(windows) { "Güncelle" } else { "İndirme sayfası" }),
            Hal::Iniyor(y) => (format!("{} iniyor, %{}", y.surum, self.guncelleme.yuzde()), "Güncelle"),
            Hal::Indi(y) => (format!("{} açılıyor…", y.surum), "Güncelle"),
            Hal::Olmadi(h, _) => (h.clone(), "Yeniden dene"),
        };
        let notlar = match &hal {
            Hal::Var(y) | Hal::Iniyor(y) => y.notlar.replace("**", "").replace("\n- ", "\n• ").trim().replacen("- ", "• ", 1),
            _ => String::new(),
        };
        let (gidis, gonderiliyor) = match self.gonderim.hal() {
            bildirim::Hal::Olmadi(h) => (format!("Gönderilemedi: {h}. Yazdıkların duruyor; yeniden dene ya da GitHub'da yaz."), false),
            h => (String::new(), h == bildirim::Hal::Gidiyor),
        };
        let gitti = self.gonderim.hal() == bildirim::Hal::Gitti;
        self.pencere(|p| {
            p.set_bildirim_durumu(gidis.into());
            p.set_bildirim_gidiyor(gonderiliyor);
            if gitti && !p.get_bildirim_gitti() {
                p.set_bildirim_mesaji("".into());
                p.set_bildirim_kayitli(false);
            }
            p.set_bildirim_gitti(gitti);
            p.set_surum_durumu(durum.into());
            p.set_surum_dugmesi(dugme.into());
            p.set_surum_mesgul(self.guncelleme.mesgul());
            p.set_surum_notlari(notlar.into());
            p.set_yeni_var(self.yeni_surum().is_some());
            p.set_sayfa_dugmesi(matches!(hal, Hal::Olmadi(_, Some(_))));
            p.set_sorun(kayit::son_sorun().into());
        });
    }

    fn tepsiyi_tazele(&self) {
        if self.d.borrow().gecis {
            return;
        }
        let ipucu = self.ayar.borrow().tepsi.then(|| {
            let d = self.d.borrow();
            match d.bekleyen {
                Some(i) => format!("{} vakti girdi", vakit::ADLAR[i]),
                None => format!("{} · {}", vakit::ADLAR[d.sirada.0], dakikali(d.sirada.1 - simdi().0).join(" ")),
            }
        });
        let nokta = self.yeni_surum().is_some();
        #[cfg(target_os = "macos")]
        crate::mac::menu_cubugu(ipucu.map(|bilgi| self.menu_cubugu(bilgi)));
        #[cfg(not(target_os = "macos"))]
        self.widget.window().with_winit_window(|w| sistem::tepsi(w, ipucu.as_deref(), nokta));
        self.pencere(|p| p.set_yeni_var(nokta));
    }

    /// macOS menü çubuğunda yazanlar; komutlar sağ tık menüsüyle aynıdır.
    #[cfg(target_os = "macos")]
    fn menu_cubugu(&self, bilgi: String) -> crate::mac::Cubuk {
        use crate::mac::Komut::*;
        let (a, d) = (self.ayar.borrow(), self.d.borrow());
        let yazi = match d.bekleyen {
            _ if !a.menu_suresi => String::new(),
            Some(i) => vakit::ADLAR[i].into(),
            None => vakit::kalan_parcalar(d.sirada.1 - simdi().0, false).join(":"),
        };
        let mut satirlar = vec![(Ac, "Ayarlar".to_string())];
        if let Some(y) = self.yeni_surum() {
            satirlar.insert(0, (YeniSurum, format!("Yeni sürüm: {y}")));
        }
        satirlar.push((Ses, if a.ses_kapali { "Sesi aç" } else { "Sesi kapat" }.into()));
        satirlar.push((Gizle, if simdi().0 < d.gizli { "Göster" } else { "1 saat gizle" }.into()));
        satirlar.push((Kapat, "Kapat".into()));
        crate::mac::Cubuk { yazi, bilgi, satirlar }
    }

    /// Bildirim alanındaki simge: tıklayınca ayarlar, sağ tıklayınca menü.
    #[cfg(not(target_os = "macos"))]
    fn tepsi_tiklandi(self: &Rc<Self>, sag: bool) {
        if !sag {
            return self.ayarlari_ac();
        }
        self.balonu_kapat();
        self.d.borrow_mut().balon_yeri = sistem::fare_yeri();
        self.balon_goster(MENU);
    }

    /// Gizlenen widget'ı geri getirir.
    fn goster(&self) {
        self.d.borrow_mut().gizli = 0;
        self.d.borrow_mut().kutu = None;
        self.yerlestir();
    }

    fn kapat(&self) {
        self.ayar.borrow().kaydet(&self.dizin.join("seher.json"));
        #[cfg(not(target_os = "macos"))]
        self.widget.window().with_winit_window(|w| sistem::tepsi(w, None, false));
        #[cfg(target_os = "macos")]
        crate::mac::menu_cubugu(None);
        kayit::yaz("Kapandı");
        let _ = slint::quit_event_loop();
    }

    // ------------------------------------------------------------- ilk açılış

    /// "Neredesin?" penceresi. Yer seçilmeden kapatılırsa program da kapanır, ayar yazılmaz; sonraki açılışta yine sorar.
    fn ilk_acilis(self: &Rc<Self>) -> Result<(), slint::PlatformError> {
        let p = IlkAcilis::new()?;
        // Kurulum programında seçilen neyse o; kurulmadan çalışanda açık gelir.
        p.set_baslat(!sistem::kurulu() || sistem::baslat_acik());
        p.window().on_close_requested(|| {
            let _ = slint::quit_event_loop();
            slint::CloseRequestResponse::HideWindow
        });
        let z = Rc::downgrade(self);
        p.on_ara(move |m| {
            if let Some(u) = z.upgrade() {
                let l = if m.trim().is_empty() { vec![] } else { yer::ara(&m) };
                u.ilk_pencere(|p| p.set_yerler(liste(l.into_iter().map(yer_satiri).collect())));
            }
        });
        let z = Rc::downgrade(self);
        p.on_yer_sec(move |i, j| {
            let Some(u) = z.upgrade() else { return };
            let yer = (i as usize, j as usize);
            u.yeri_degistir(yer.0, yer.1);
            {
                let (e, b) = yer::konum(yer.0, yer.1);
                let mut d = u.d.borrow_mut();
                (d.onceki, d.sirada) = vakit::aralik(simdi().0, e, b);
            }
            let (gun, v) = u.vakit_satirlari();
            let bugun = gun == vakit::yerel_gun(simdi().0);
            u.ilk_pencere(|p| {
                p.set_yerler(liste(vec![yer_satiri(yer)]));
                p.set_gun(format!("{}, {}", if bugun { "Bugün" } else { "Yarın" }, u.yer_adi()).into());
                p.set_vakitler(liste(v));
                p.set_secildi(true);
            });
        });
        let z = Rc::downgrade(self);
        p.on_tamam(move || {
            let Some(u) = z.upgrade() else { return };
            let Some(p) = u.ilk.borrow_mut().take() else { return };
            if p.get_baslat() != sistem::baslat_acik() {
                sistem::baslat_ayarla(p.get_baslat());
            }
            let _ = p.hide();
            u.ayar.borrow().kaydet(&u.dizin.join("seher.json"));
            // Seçerken bulunan vakit eskimiş olabilir; sayım baştan başlar.
            u.d.borrow_mut().sirada = (0, 0);
            u.guncelle();
            let _ = u.widget.show();
            u.basla();
        });
        p.show()?;
        *self.ilk.borrow_mut() = Some(p);
        self.ilki_izle(false);
        Ok(())
    }

    fn ilk_pencere<R>(&self, f: impl FnOnce(&IlkAcilis) -> R) -> Option<R> {
        self.ilk.borrow().as_ref().map(f)
    }

    /// İlk pencere açıkken yerini ve temasını verir, öteki kopyaların isteklerine bakar.
    fn ilki_izle(self: &Rc<Self>, yerlesti: bool) {
        self.sonra(&self.saat, if yerlesti { 500 } else { 10 }, move |u| {
            if u.ilk.borrow().is_none() {
                return;
            }
            let goster = std::fs::remove_file(u.dizin.join("seher.goster")).is_ok();
            let hazir = u.ilk_pencere(|p| p.window().with_winit_window(|w| {
                p.global::<Tema>().set_koyu(sistem::koyu_mu(w).unwrap_or(true));
                if !yerlesti {
                    if let Some(m) = w.current_monitor().or_else(|| w.primary_monitor()) {
                        let (e, b, y) = (m.size(), w.outer_size(), m.position());
                        let orta = |bas: i32, e: u32, b: u32| bas + (e as i32 - b as i32).max(0) / 2;
                        w.set_outer_position(winit::dpi::PhysicalPosition::new(orta(y.x, e.width, b.width), orta(y.y, e.height, b.height)));
                    }
                }
                if goster || !yerlesti {
                    w.set_minimized(false);
                    w.focus_window();
                }
            }).is_some()).unwrap_or(false);
            if std::fs::remove_file(u.dizin.join("seher.kapat")).is_ok() {
                let _ = slint::quit_event_loop();
                return;
            }
            u.ilki_izle(yerlesti || hazir);
        });
    }

    // ------------------------------------------------------------- başlangıç

    /// Pencere, olay döngüsü başladıktan biraz sonra oluşur; oluşana kadar yeniden dener.
    fn basla(self: &Rc<Self>) {
        self.sonra(&self.saat, 5, move |u| {
            if u.widget.window().with_winit_window(|w| sistem::kucuk_pencere(w, true)).is_none() {
                return u.basla();
            }
            {
                // Yeri hiç seçilmemiş widget birincil ekranda açılır.
                let e = u.ekranlar().first().copied();
                let mut a = u.ayar.borrow_mut();
                if let (None, Some(e)) = (a.yerler[a.tarz as usize], e) {
                    let y = a.yer();
                    a.yeri_ayarla(Yer { x: e.x + e.w / 2, y: e.y + e.h / 2, ..y });
                }
            }
            u.uygula();
            u.saat_vurdu();
            if u.guncellendi {
                let _ = std::fs::write(u.dizin.join("seher.acildi"), ""); // eski sürüm bunu bekliyor
                u.pencereyi_ac(Some(GENEL));
            }
            guncelle::temizle();
            sistem::yuklu_surumu_yaz();
        });
    }

    fn bagla(self: &Rc<Self>) {
        let (w, b) = (&self.widget, &self.balon);
        w.global::<Yardim>().on_cerceve(|w, h, k, o| cerceve(w, h, k, o).into());
        w.global::<Yardim>().on_halka(|o| halka(o).into());
        w.global::<Yardim>().on_nokta(|r| yay(16.2, 3.8, r, 1.0).into());
        w.set_saydam(!cfg!(windows));
        macro_rules! bagla {
            ($kim:ident.$olay:ident, |$u:ident $(, $x:ident)*| $govde:expr) => {{
                let z = Rc::downgrade(self);
                $kim.$olay(move |$($x),*| if let Some($u) = z.upgrade() { $govde });
            }};
        }
        bagla!(w.on_tasi, |u, x, y| u.tasi(x, y));
        bagla!(w.on_birak, |u| u.birak());
        bagla!(w.on_tik, |u| u.tik());
        bagla!(w.on_ayarlar, |u| u.ayarlari_ac());
        bagla!(w.on_menu, |u| {
            u.balonu_kapat();
            u.balon_goster(MENU)
        });
        bagla!(w.on_uzerinde, |u, e| u.uzerinde(e));
        bagla!(b.on_uzerinde, |u, e| u.uzerinde(e));
        bagla!(b.on_menu, |u| {
            u.balonu_kapat();
            u.balon_goster(MENU)
        });
        bagla!(b.on_tamam, |u| u.onayla());
        bagla!(b.on_sonra, |u| {
            ses::sustur();
            u.d.borrow_mut().tekrar = Some(simdi().0 + TEKRAR_SN);
            u.balonu_kapat();
        });
        bagla!(b.on_ayarlar, |u| u.ayarlari_ac());
        bagla!(b.on_ses, |u| {
            {
                let mut a = u.ayar.borrow_mut();
                a.ses_kapali = !a.ses_kapali;
            }
            ses::sustur();
            u.balonu_kapat();
            u.ayarlari_doldur();
            u.kaydet_yakinda();
        });
        bagla!(b.on_gizle, |u| {
            if simdi().0 < u.d.borrow().gizli {
                u.goster();
            } else {
                u.d.borrow_mut().gizli = simdi().0 + 3600;
            }
            u.balonu_kapat();
        });
        bagla!(b.on_guncelle, |u| u.pencereyi_ac(Some(GENEL)));
        bagla!(b.on_kapat, |u| u.kapat());
        let z = Rc::downgrade(self);
        #[cfg(target_os = "macos")]
        crate::mac::menu_bagla(move |k| {
            use crate::mac::Komut::*;
            let Some(u) = z.upgrade() else { return };
            match k {
                Ac => {
                    u.goster();
                    u.ayarlari_ac();
                }
                YeniSurum => u.balon.invoke_guncelle(),
                Ses => u.balon.invoke_ses(),
                Gizle => u.balon.invoke_gizle(),
                Kapat => u.kapat(),
            }
            u.tepsiyi_tazele();
        });
        #[cfg(not(target_os = "macos"))]
        sistem::tepsi_bagla(move |sag| if let Some(u) = z.upgrade() { u.tepsi_tiklandi(sag) });
    }
}

/// Kilit dosyasını alır; başka kopya çalışıyorsa `sure` boyunca bırakmasını bekler.
fn kilidi_al(dizin: &std::path::Path, sure: Duration) -> std::io::Result<Option<File>> {
    let kilit = File::create(dizin.join("seher.lock"))?;
    let bas = Instant::now();
    while kilit.try_lock().is_err() {
        if bas.elapsed() >= sure {
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(Some(kilit))
}

pub fn calistir(secenek: &str) -> Result<(), Box<dyn std::error::Error>> {
    let dizin = ayar::dizin();
    let guncellendi = secenek == "--guncellendi";
    let kilit = kilidi_al(&dizin, Duration::from_secs(if guncellendi { 10 } else { 0 }))?;
    if secenek == "--kapat" {
        if kilit.is_none() {
            std::fs::write(dizin.join("seher.kapat"), "")?;
            kilidi_al(&dizin, Duration::from_secs(8))?;
        }
        return Ok(());
    }
    // Tek kopya: kilit alınamıyorsa program zaten çalışıyordur; ona "kendini göster" de.
    let Some(kilit) = kilit else {
        std::fs::write(dizin.join("seher.goster"), "")?;
        return Ok(());
    };
    for d in ["seher.goster", "seher.kapat"] {
        let _ = std::fs::remove_file(dizin.join(d));
    }
    kayit::baslat(&dizin);
    sistem::cokmeyi_yakala();
    ezan::temizle(&dizin.join("sesler"));
    let ilk = !dizin.join("seher.json").exists();

    let u = Uygulama::yeni(dizin, kilit, guncellendi)?;
    u.bagla();
    if ilk {
        u.ilk_acilis()?;
    } else {
        u.guncelle();
        u.widget.show()?;
        u.basla();
    }
    slint::run_event_loop_until_quit()?;
    Ok(())
}

#[cfg(test)]
mod testler {
    use super::{cerceve, dakikali, halka};

    #[test]
    fn halka_yolu_ve_dakika() {
        assert_eq!(halka(0.0), "M9.00 4.25");
        assert!(halka(0.25).ends_with("L15.75 11.00"), "{}", halka(0.25));
        assert!(halka(1.0).ends_with("L9.00 4.25"));
        assert_eq!([4350, 2280, 40, 0].map(|s| dakikali(s).join(" ")), ["1 sa 12 dk", "38 dk", "1 dk", "0 dk"]);
    }

    #[test]
    fn cerceve_yolu() {
        assert_eq!(cerceve(92.0, 30.0, 2.0, 0.0), "M5.00 1.00L5.00 1.00");
        let tam = cerceve(92.0, 30.0, 2.0, 1.0);
        assert!(tam.ends_with("L5.00 1.00"), "{tam}"); // başladığı yerde biter
        assert!(cerceve(92.0, 30.0, 2.0, 0.5).len() < tam.len());
    }
}

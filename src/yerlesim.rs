//! Widget'ın ekrandaki yeri: kenara, ortaya ya da görev çubuğuna yaslanma. Pencerelerden bağımsız hesap.

/// Fiziksel piksel dikdörtgen.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Alan {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Alan {
    pub fn sag(&self) -> i32 {
        self.x + self.w
    }
    pub fn alt(&self) -> i32 {
        self.y + self.h
    }
    pub fn icinde(&self, (x, y): (i32, i32), pay: i32) -> bool {
        (self.x - pay..self.sag() + pay).contains(&x) && (self.y - pay..self.alt() + pay).contains(&y)
    }
    /// Noktaya uzaklığın karesi; içindeyse 0.
    pub fn uzaklik(&self, x: i32, y: i32) -> i64 {
        let d = |v: i32, bas: i32, boy: i32| (bas - v).max(v - (bas + boy - 1)).max(0) as i64;
        d(x, self.x, self.w).pow(2) + d(y, self.y, self.h).pow(2)
    }
}

/// Ekranın altındaki yatay görev çubuğu.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cubuk {
    pub alan: Alan,
    /// Saatin ve bildirim simgelerinin başladığı yer.
    pub saat_x: i32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ekran {
    pub alan: Alan,
    /// Görev çubuğunun dışında kalan bölüm.
    pub is: Alan,
    pub cubuk: Option<Cubuk>,
}

// Yatayda ve dikeyde yaslanma.
pub const SERBEST: i32 = 0;
pub const BAS: i32 = 1;
pub const ORTA: i32 = 2;
/// Yatayda sağ, dikeyde görev çubuğunun üstü.
pub const SON: i32 = 3;
/// Yalnız dikeyde: ekranın en altı ve görev çubuğunun içi.
pub const EKRAN_ALTI: i32 = 4;
pub const CUBUKTA: i32 = 5;

/// Görünüm sayfasındaki küçük ekranın noktaları.
const NOKTALAR: [(i32, i32); 10] = [
    (BAS, BAS), (ORTA, BAS), (SON, BAS), (BAS, ORTA), (SON, ORTA), (BAS, SON), (ORTA, SON), (SON, SON), (BAS, CUBUKTA), (SON, CUBUKTA),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Yer {
    pub yas_x: i32,
    pub yas_y: i32,
    /// Son konumun köşesi. Hangi ekranda olduğunu ve yaslanmayan yöndeki yeri söyler.
    pub x: i32,
    pub y: i32,
    pub dikey: bool,
}
impl Default for Yer {
    /// Görev çubuğunun üstü, sağ.
    fn default() -> Self {
        Yer { yas_x: SON, yas_y: SON, x: 0, y: 0, dikey: false }
    }
}

impl Yer {
    pub const CIZGI: Yer = Yer { yas_x: BAS, yas_y: BAS, x: 0, y: 0, dikey: false };

    pub fn duzelt(&mut self) {
        self.yas_x = self.yas_x.clamp(SERBEST, SON);
        self.yas_y = self.yas_y.clamp(SERBEST, CUBUKTA);
    }

    /// Küçük ekranda seçili nokta; "kendi yerim" ise -1.
    pub fn nokta(&self) -> i32 {
        NOKTALAR.iter().position(|n| *n == (self.yas_x, self.yas_y)).map_or(-1, |i| i as i32)
    }
    pub fn noktayi_sec(&mut self, i: i32) {
        (self.yas_x, self.yas_y) = NOKTALAR[i.clamp(0, 9) as usize];
        self.dikey = matches!(i, 3 | 4); // yan kenarlarda dikey, ötekilerde yatay
    }

    /// Kenar çizgisinin yeri: kenar * 3 + bölüm. Kenarlar: üst, görev çubuğunun üstü, alt, sol, sağ.
    pub fn kenar(&self) -> i32 {
        let (kenar, bolum) = if self.dikey {
            (match self.yas_x { BAS => 3, SON => 4, _ => return -1 }, match self.yas_y { BAS => 0, ORTA => 1, SON | EKRAN_ALTI => 2, _ => return -1 })
        } else {
            (match self.yas_y { BAS => 0, SON => 1, EKRAN_ALTI => 2, _ => return -1 }, match self.yas_x { SERBEST => return -1, x => x - 1 })
        };
        kenar * 3 + bolum
    }
    pub fn kenari_sec(&mut self, i: i32) {
        let (kenar, bolum) = (i.clamp(0, 14) / 3, i.clamp(0, 14) % 3);
        self.dikey = kenar > 2;
        (self.yas_x, self.yas_y) = if self.dikey {
            (if kenar == 3 { BAS } else { SON }, [BAS, ORTA, EKRAN_ALTI][bolum as usize])
        } else {
            (bolum + 1, [BAS, SON, EKRAN_ALTI][kenar as usize])
        };
    }

    /// `w`×`h` boyundaki widget'ın sol üst köşesi. `ara`: görev çubuğunda uçlara bırakılan boşluk.
    pub fn kose(&self, (w, h): (i32, i32), e: &Ekran, ara: i32) -> (i32, i32) {
        let cubuk = e.cubuk.filter(|_| self.yas_y == CUBUKTA);
        let y = match (self.yas_y, cubuk) {
            (CUBUKTA, Some(c)) => c.alan.y + (c.alan.h - h) / 2,
            (BAS, _) => e.alan.y,
            (ORTA, _) => e.alan.y + (e.alan.h - h) / 2,
            (SON, _) => e.is.alt() - h,
            (EKRAN_ALTI | CUBUKTA, _) => e.alan.alt() - h,
            _ => self.y,
        };
        let x = match (self.yas_x, cubuk) {
            (BAS, Some(c)) => c.alan.x + ara,
            (SON, Some(c)) => c.saat_x - ara - w,
            (BAS, _) => e.alan.x,
            (ORTA, _) => e.alan.x + (e.alan.w - w) / 2,
            (SON, _) => e.alan.sag() - w,
            _ => self.x,
        };
        (x.min(e.alan.sag() - w).max(e.alan.x), y.min(e.alan.alt() - h).max(e.alan.y))
    }

    /// Sürüklenen widget'ın köşesi `(x, y)` iken yakındaki yere yapışır. `boydan`: ekranı baştan başa geçen çizgi.
    pub fn yapistir(&mut self, (x, y): (i32, i32), boy: (i32, i32), e: &Ekran, ara: i32, pay: i32, cizgi: bool, boydan: bool) {
        (self.yas_x, self.yas_y, self.x, self.y) = (SERBEST, SERBEST, x, y);
        // Önce dikey yön: görev çubuğunun içindeyken uçlar değişir.
        let ys: &[i32] = if boydan && self.dikey { &[BAS] } else if cizgi { &[BAS, SON, EKRAN_ALTI, ORTA] } else { &[BAS, SON, CUBUKTA, EKRAN_ALTI, ORTA] };
        for &v in ys {
            let deneme = Yer { yas_y: v, ..*self };
            if (v != CUBUKTA || e.cubuk.is_some()) && (boydan && self.dikey || (deneme.kose(boy, e, ara).1 - y).abs() < pay) {
                self.yas_y = v;
                break;
            }
        }
        let xs: &[i32] = if boydan && !self.dikey { &[BAS] } else { &[BAS, SON, ORTA] };
        for &v in xs {
            let deneme = Yer { yas_x: v, ..*self };
            if boydan && !self.dikey || (deneme.kose(boy, e, ara).0 - x).abs() < pay {
                self.yas_x = v;
                break;
            }
        }
        (self.x, self.y) = self.kose(boy, e, ara);
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    const E: Ekran = Ekran {
        alan: Alan { x: 0, y: 0, w: 1920, h: 1080 },
        is: Alan { x: 0, y: 0, w: 1920, h: 1032 },
        cubuk: Some(Cubuk { alan: Alan { x: 0, y: 1032, w: 1920, h: 48 }, saat_x: 1700 }),
    };
    const BOY: (i32, i32) = (110, 30);

    #[test]
    fn noktalar_yerine_gider() {
        let kose = |i| {
            let mut y = Yer::default();
            y.noktayi_sec(i);
            assert_eq!(y.nokta(), i);
            y.kose(BOY, &E, 8)
        };
        assert_eq!([0, 1, 2].map(kose), [(0, 0), (905, 0), (1810, 0)]);
        assert_eq!([3, 4].map(kose), [(0, 525), (1810, 525)]);
        assert_eq!([5, 6, 7].map(kose), [(0, 1002), (905, 1002), (1810, 1002)]);
        assert_eq!([8, 9].map(kose), [(8, 1041), (1582, 1041)]);
    }

    #[test]
    fn cizgi_secilen_kenarda_kalir() {
        for i in 0..15 {
            let mut y = Yer::CIZGI;
            y.kenari_sec(i);
            assert_eq!(y.kenar(), i);
        }
        // Boydan boya çizgi kısalınca sağa sıçramaz.
        let y = Yer::CIZGI;
        assert_eq!((y.kose((1920, 2), &E, 8), y.kose((400, 2), &E, 8)), ((0, 0), (0, 0)));
        let mut y = Yer::CIZGI;
        y.kenari_sec(5);
        assert_eq!(y.kose((400, 2), &E, 8), (1520, 1030)); // görev çubuğunun üstü, sağ
    }

    #[test]
    fn suruklenen_yapisir() {
        let sur = |x, y, cizgi, boydan| {
            let mut z = Yer::default();
            z.yapistir((x, y), BOY, &E, 8, 14, cizgi, boydan);
            z
        };
        assert_eq!(sur(5, 9, false, false).nokta(), 0);
        assert_eq!(sur(1800, 995, false, false).nokta(), 7);
        assert_eq!(sur(1590, 1045, false, false).nokta(), 9);
        let s = sur(700, 300, false, false);
        assert_eq!((s.nokta(), s.kose(BOY, &E, 8)), (-1, (700, 300)));
        // Yalnız sağa yaslanan, boyu değişince sağda kalır.
        let s = sur(1805, 300, false, false);
        assert_eq!((s.nokta(), s.kose((200, 30), &E, 8)), (-1, (1720, 300)));
        assert_eq!(sur(300, 4, true, true).kenar(), 0);
    }

    #[test]
    fn baska_ekran_ve_cubuksuz() {
        let sol = Ekran { alan: Alan { x: -1280, y: 100, w: 1280, h: 720 }, is: Alan { x: -1280, y: 100, w: 1280, h: 720 }, cubuk: None };
        let mut y = Yer::default();
        assert_eq!(y.kose(BOY, &sol, 8), (-110, 790));
        y.noktayi_sec(9);
        assert_eq!(y.kose(BOY, &sol, 8), (-110, 790));
        assert!(E.alan.uzaklik(-5, 10) > 0 && E.alan.icinde((0, 1080), 2));
    }
}

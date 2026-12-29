//! Widget renkleri: hazır planlar, ton/canlılık/koyuluk hesabı ve bir renkten üç tonluk boya.

/// Hazır planlar: ad, açıklama, normal / yaklaşıyor / az kaldı renkleri. İlki varsayılandır.
pub const PLANLAR: [(&str, &str, [u32; 3]); 6] = [
    ("Seher", "Varsayılan", [0x23616f, 0x9c5410, 0xc62840]),
    ("Deniz", "Mavi, yeşil, turuncu", [0x14607a, 0x2a6b52, 0xa8500c]),
    ("Orman", "Yeşil, hardal, kiremit", [0x2f6b47, 0x7a5c0e, 0xb3372b]),
    ("Gece", "Lacivert, mor, gül", [0x2b559c, 0x84409a, 0xb02a50]),
    ("Sade", "Gri, kum, kızıl", [0x4d5b63, 0x6e5a3a, 0xb3263a]),
    ("Belirgin", "Renk körlüğünde de seçilir", [0x1f5fa8, 0x8a5200, 0x8f1c6a]),
];
/// Tek tek seçilebilen renkler. 2.1'e kadar ayar dosyası bu sırayı tutuyordu; sırası değişmez.
pub const PALET: [(&str, u32); 8] = [
    ("Petrol", 0x23616f),
    ("Lacivert", 0x2b559c),
    ("Mor", 0x5b48a8),
    ("Gül", 0xa23a72),
    ("Kızıl", 0xc62840),
    ("Bakır", 0x9c5410),
    ("Orman", 0x2f6b47),
    ("Arduvaz", 0x4d5b63),
];
const EN_KOYU: f32 = 0.12;

fn parcala(c: u32) -> [f32; 3] {
    [c >> 16, c >> 8, c].map(|x| (x & 255) as f32 / 255.0)
}
fn birlestir(p: [f32; 3]) -> u32 {
    p.iter().fold(0, |c, x| c << 8 | (x.clamp(0.0, 1.0) * 255.0).round() as u32)
}

/// Ton (0-360), doygunluk ve açıklık (0-1).
pub fn hsl(c: u32) -> (f32, f32, f32) {
    let [r, g, b] = parcala(c);
    let (x, n) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((x + n) / 2.0, x - n);
    if d == 0.0 {
        return (0.0, 0.0, l);
    }
    let t = if x == r { (g - b) / d } else if x == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    ((t * 60.0).rem_euclid(360.0), d / (1.0 - (2.0 * l - 1.0).abs()), l)
}
pub fn yap(t: f32, d: f32, l: f32) -> u32 {
    let a = d * l.min(1.0 - l);
    birlestir([0.0, 8.0, 4.0].map(|n: f32| {
        let k = (n + t / 30.0).rem_euclid(12.0);
        l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    }))
}

/// Beyaz yazının bu zemindeki kontrastı.
fn kontrast(c: u32) -> f32 {
    let [r, g, b] = parcala(c).map(|x| if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) });
    1.05 / (0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05)
}
/// Bu tonda beyaz yazının okunduğu en açık renk.
fn en_acik(t: f32, d: f32) -> f32 {
    (0..=50).map(|i| 0.6 - i as f32 / 100.0).find(|&l| kontrast(yap(t, d, l)) >= 4.5).unwrap_or(0.1)
}
/// Çok açık rengi, yazı okunana kadar koyultur.
pub fn okunur_yap(c: u32) -> u32 {
    if kontrast(c) >= 4.5 {
        return c;
    }
    let (t, d, l) = hsl(c);
    yap(t, d, l.min(en_acik(t, d)))
}

/// Sürgülerin değerleri: ton (0-359), canlılık ve koyuluk (0-100).
pub fn surguler(c: u32) -> [f32; 3] {
    let (t, d, l) = hsl(c);
    let u = en_acik(t, d);
    [t.round() % 360.0, (d * 100.0).round(), (100.0 * (1.0 - (l.min(u) - EN_KOYU) / (u - EN_KOYU))).round().clamp(0.0, 100.0)]
}
pub fn surguden([t, d, k]: [f32; 3]) -> u32 {
    let u = en_acik(t, d / 100.0);
    yap(t, d / 100.0, EN_KOYU + (1.0 - k / 100.0) * (u - EN_KOYU))
}
/// Sürgülerin zemin renkleri: ton için 7, canlılık ve koyuluk için ikişer durak.
pub fn seritler(s: [f32; 3]) -> [u32; 11] {
    let (t, d) = (s[0], s[1] / 100.0);
    let l = hsl(surguden(s)).2;
    let mut v = [0; 11];
    for (i, r) in v.iter_mut().take(7).enumerate() {
        *r = yap(i as f32 * 60.0, 0.6, 0.42);
    }
    [v[7], v[8], v[9], v[10]] = [yap(t, 0.0, l), yap(t, 1.0, l), yap(t, d, en_acik(t, d)), yap(t, d, EN_KOYU)];
    v
}

fn karistir(c: u32, hedef: u32, oran: f32) -> u32 {
    let (a, b) = (parcala(c), parcala(hedef));
    birlestir([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * oran))
}
/// Rengin boş zemini (koyu) ve çizgilerde kullanılan ışığı (açık).
pub fn boslugu(c: u32) -> u32 {
    karistir(c, 0x0b1013, 0.68)
}
pub fn isigi(c: u32) -> u32 {
    let (t, d, _) = hsl(c);
    yap(t, (d * 1.15).min(1.0), 0.7)
}

/// "#23616F" ya da "23616f".
pub fn oku(s: &str) -> Option<u32> {
    let s = s.trim().trim_start_matches('#');
    (s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit())).then(|| u32::from_str_radix(s, 16).ok()).flatten()
}
pub fn yaz(c: u32) -> String {
    format!("#{c:06X}")
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn hazir_renklerde_yazi_okunur() {
        for c in PLANLAR.iter().flat_map(|p| p.2).chain(PALET.map(|p| p.1)) {
            assert!(kontrast(c) >= 4.5, "{}: {}", yaz(c), kontrast(c));
            assert!(kontrast(boslugu(c)) > 10.0);
        }
    }

    #[test]
    fn surgu_ve_kod() {
        for c in PALET.map(|p| p.1) {
            // Sürgüler tam sayı olduğu için geri dönüşte kanal başına küçük bir fark kalır.
            let g = surguden(surguler(c));
            let fark = parcala(c).iter().zip(parcala(g)).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
            assert!(fark < 0.03, "{} -> {}", yaz(c), yaz(g));
            assert_eq!(oku(&yaz(c)), Some(c));
        }
        for t in 0..360 {
            for d in [0.0, 50.0, 100.0] {
                assert!(kontrast(surguden([t as f32, d, 0.0])) >= 4.49, "{t} {d}");
            }
        }
        assert!(kontrast(okunur_yap(0xffff00)) >= 4.5);
        assert_eq!((oku("#12345"), oku("çççççç"), oku("+12345")), (None, None, None));
    }
}

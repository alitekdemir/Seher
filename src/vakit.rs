//! Namaz vakti hesabı. İnternet gerektirmez, Windows'a bağlı değildir.
//!
//! Güneş konumu Meeus'un düşük duyarlıklı formülleriyle bulunur. DİB'in yayımladığı
//! vakitlerle eşleşen düzen (bkz. aşağıdaki testler):
//!   * Güneşin konumu gün için bir kez, 00:00 UT anında hesaplanır.
//!   * İmsak -18°, yatsı -17°, güneş ve akşam -0,833°, ikindi asr-ı evvel.
//!   * Temkin: güneş -7, öğle +5, ikindi +4, akşam +7 dakika.
//!   * Sonuç en yakın dakikaya yuvarlanır.

pub const ADLAR: [&str; 6] = ["İmsak", "Güneş", "Öğle", "İkindi", "Akşam", "Yatsı"];
const TEMKIN: [i32; 6] = [0, -7, 5, 4, 7, 0];
/// Türkiye saati, bilgisayarın saat diliminden bağımsız olarak UTC+3.
pub const DILIM_SN: i64 = 3 * 3600;
const GUN_SN: i64 = 86_400;

/// Güneşin deklinasyonu (derece) ve zaman denklemi (saat).
fn gunes(jd: f64) -> (f64, f64) {
    let sin = |d: f64| d.to_radians().sin();
    let cos = |d: f64| d.to_radians().cos();
    let t = (jd - 2_451_545.0) / 36_525.0;
    let l0 = (280.46646 + 36_000.76983 * t + 0.0003032 * t * t).rem_euclid(360.0);
    let m = 357.52911 + 35_999.05029 * t - 0.0001537 * t * t;
    let c = (1.914602 - 0.004817 * t) * sin(m)
        + (0.019993 - 0.000101 * t) * sin(2.0 * m)
        + 0.000289 * sin(3.0 * m);
    let om = 125.04 - 1934.136 * t;
    let boylam = l0 + c - 0.00569 - 0.00478 * sin(om);
    let eps = 23.439291 - 0.0130042 * t + 0.00256 * cos(om);
    let ra = (cos(eps) * sin(boylam)).atan2(cos(boylam)).to_degrees();
    let dek = (sin(eps) * sin(boylam)).asin().to_degrees();
    let denklem = (l0 - 0.0057183 - ra + 180.0).rem_euclid(360.0) - 180.0;
    (dek, denklem / 15.0)
}

/// Bir günün altı vakti, Unix saniyesi olarak. `gun`: 1970-01-01'den beri gün sayısı.
pub fn gun_vakitleri(gun: i64, enlem: f64, boylam: f64) -> [i64; 6] {
    let (dek, denklem) = gunes(gun as f64 + 2_440_587.5);
    let (fi, d) = (enlem.to_radians(), dek.to_radians());
    let ogle = 12.0 - denklem + 3.0 - boylam / 15.0;
    let saat_acisi = |irtifa: f64| {
        let x = (irtifa.to_radians().sin() - fi.sin() * d.sin()) / (fi.cos() * d.cos());
        x.clamp(-1.0, 1.0).acos().to_degrees() / 15.0
    };
    let ikindi = (1.0 / (1.0 + (fi - d).abs().tan())).atan().to_degrees();
    let ham = [
        ogle - saat_acisi(-18.0),
        ogle - saat_acisi(-0.833),
        ogle,
        ogle + saat_acisi(ikindi),
        ogle + saat_acisi(-0.833),
        ogle + saat_acisi(-17.0),
    ];
    std::array::from_fn(|i| {
        let dk = (ham[i] * 60.0 + 0.5).floor() as i64 + TEMKIN[i] as i64;
        gun * GUN_SN + dk * 60 - DILIM_SN
    })
}

/// Türkiye saatine göre gün numarası.
pub fn yerel_gun(simdi: i64) -> i64 {
    (simdi + DILIM_SN).div_euclid(GUN_SN)
}

/// Şu anı çevreleyen vakitler: önceki vaktin saniyesi ve sıradaki (vakit sırası, saniye).
pub fn aralik(simdi: i64, enlem: f64, boylam: f64) -> (i64, (usize, i64)) {
    let bugun = yerel_gun(simdi);
    let mut onceki = 0;
    for gun in bugun - 1..=bugun + 1 {
        for (i, t) in gun_vakitleri(gun, enlem, boylam).into_iter().enumerate() {
            if t > simdi {
                return (onceki, (i, t));
            }
            onceki = t;
        }
    }
    unreachable!("yarının vakitleri her zaman ileridedir")
}

/// Unix saniyesini Türkiye saatiyle "SS:DD" yazar.
pub fn saat_yaz(t: i64) -> String {
    let dk = (t + DILIM_SN).rem_euclid(GUN_SN) / 60;
    format!("{:02}:{:02}", dk / 60, dk % 60)
}

/// (yıl, ay, gün) tarihinin 1970-01-01'den beri gün sayısı.
pub fn gun_no(y: i64, a: i64, g: i64) -> i64 {
    let y = y - (a <= 2) as i64;
    let cag = y.div_euclid(400);
    let yc = y.rem_euclid(400);
    let yg = (153 * ((a + 9) % 12) + 2) / 5 + g - 1;
    cag * 146_097 + yc * 365 + yc / 4 - yc / 100 + yg - 719_468
}

pub const AYLAR: [&str; 12] = ["Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık"];

/// "29 Aralık Salı"
pub fn gun_yaz(gun: i64) -> String {
    const GUN: [&str; 7] = ["Perşembe", "Cuma", "Cumartesi", "Pazar", "Pazartesi", "Salı", "Çarşamba"];
    let (_, ay, g) = tarih(gun);
    format!("{g} {} {}", AYLAR[ay as usize - 1], GUN[gun.rem_euclid(7) as usize])
}

/// "1 sa 12 dk" ya da "38 dk"
pub fn sure_yaz(sn: i64) -> String {
    let (s, d) = (sn / 3600, sn / 60 % 60);
    if s > 0 { format!("{s} sa {d} dk") } else { format!("{d} dk") }
}

/// Kalan süreyi parçalar: 1 saatten azsa saat yazılmaz.
pub fn kalan_parcalar(kalan: i64, saniye: bool) -> Vec<String> {
    let (s, d, sn) = (kalan / 3600, kalan / 60 % 60, kalan % 60);
    let mut p = if s > 0 { vec![s.to_string(), format!("{d:02}")] } else { vec![d.to_string()] };
    if saniye {
        p.push(format!("{sn:02}"));
    }
    p
}

/// Gün numarasından (yıl, ay, gün).
pub fn tarih(gun: i64) -> (i64, u32, u32) {
    let z = gun + 719_468;
    let cag = z.div_euclid(146_097);
    let g = z.rem_euclid(146_097);
    let y = (g - g / 1460 + g / 36_524 - g / 146_096) / 365;
    let yg = g - (365 * y + y / 4 - y / 100);
    let a = (5 * yg + 2) / 153;
    let ay = if a < 10 { a + 3 } else { a - 9 };
    (y + cag * 400 + (ay <= 2) as i64, ay as u32, (yg - (153 * a + 2) / 5 + 1) as u32)
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::yer;

    fn dk(s: &str) -> i64 {
        s[..2].parse::<i64>().unwrap() * 60 + s[3..].parse::<i64>().unwrap()
    }
    /// DİB'in ayrı vakit yayımladığı yerler (Arsuz dışında hepsi), yılın dört günü.
    #[test]
    fn dib_butun_ilceler() {
        let gunler = [(3, 21), (6, 21), (9, 23), (12, 21)].map(|(a, g)| gun_no(2026, a, g));
        let yerler: std::collections::HashMap<u32, (f64, f64)> =
            yer::iller().iter().flat_map(|il| &il.ilceler).map(|i| (i.id, (i.enlem, i.boylam))).collect();
        let (mut yer_sayisi, mut say) = (0, [0u32; 3]);
        for s in include_str!("../tests/dib_vakitler.txt").lines().filter(|s| !s.starts_with('#')) {
            let mut p = s.split(';');
            let k = yerler[&p.next().unwrap().parse().unwrap()];
            yer_sayisi += 1;
            for (gun, beklenen) in gunler.iter().zip(p) {
                let v = gun_vakitleri(*gun, k.0, k.1);
                for (t, b) in v.iter().zip(beklenen.split(' ')) {
                    let fark = (dk(&saat_yaz(*t)) - dk(b)).unsigned_abs() as usize;
                    say[fark.min(2)] += 1;
                }
            }
        }
        println!("{yer_sayisi} yer: aynı {} · 1 dk {} · 2+ dk {}", say[0], say[1], say[2]);
        assert_eq!((yer_sayisi, yerler.len()), (868, 869));
        assert!(say[0] * 100 >= say.iter().sum::<u32>() * 98 && say[2] == 0, "{say:?}");
    }

    #[test]
    fn aralik_gun_donumunu_asar() {
        let (e, b) = (41.02, 28.98);
        let gun = gun_no(2026, 12, 28);
        let (v, yarin) = (gun_vakitleri(gun, e, b), gun_vakitleri(gun + 1, e, b));
        // Vaktin tam girdiği saniyede sayaç bir sonrakine geçer.
        assert_eq!(aralik(v[4] - 1, e, b), (v[3], (4, v[4])));
        assert_eq!(aralik(v[4], e, b), (v[4], (5, v[5])));
        assert_eq!(aralik(v[5], e, b), (v[5], (0, yarin[0])));
        assert_eq!(aralik(yarin[0] - 60, e, b), (v[5], (0, yarin[0])));
        // Yılbaşı gecesi.
        let son = gun_no(2026, 12, 31);
        let (_, (i, t)) = aralik(son * GUN_SN - DILIM_SN + GUN_SN - 1, e, b);
        assert!(i == 0 && yerel_gun(t) == son + 1);
    }

    #[test]
    fn tarih_gidis_donus() {
        for n in -1000..60_000 {
            let (y, a, g) = tarih(n);
            assert_eq!(gun_no(y, a as i64, g as i64), n);
        }
    }

    #[test]
    fn yazim() {
        assert_eq!(kalan_parcalar(3_723, true), ["1", "02", "03"]);
        assert_eq!(kalan_parcalar(2_705, true), ["45", "05"]);
        assert_eq!(kalan_parcalar(2_705, false), ["45"]);
        assert_eq!(gun_yaz(gun_no(2026, 12, 29)), "29 Aralık Salı");
        assert_eq!((sure_yaz(4_350), sure_yaz(2_292)), ("1 sa 12 dk".into(), "38 dk".into()));
    }
}

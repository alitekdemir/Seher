<img src="docs/simge.svg" width="96" alt="">

# Seher

Ekrana dalıp namaz vaktini kaçıranlar için küçük bir hatırlatıcı. Sıradaki vakte kalan süreyi ekranın bir kenarında gösterir. Vakitleri kendisi hesaplar; internete yalnız ezan indirirken ve günde bir kez yeni sürüme bakarken bağlanır.

![Seher ekranın kenarlarında ve görev çubuğunda](docs/ekran.png)

## Ne yapar?

- **Kalan süreyi gösterir.** Yalnız süre, küçük bir halka ya da ince bir çizgi görünür; vakit adı üzerine gelince çıkar.
- **Vakit yaklaşınca renk değiştirir.** Son 45 dakikada bakır, son 15 dakikada kızıl olur. Süreler ayarlanır; altı hazır renk planı vardır, istersen kendi rengini seçersin.
- **Vakit girince haber verir.** Widget beyaza döner, ses çalar ve sen tıklayana kadar öyle kalır. Onaylamazsan 10 dakika sonra bir kez daha uyarır.
- **Kısa ses ya da ezan çalar.** Bütün vakitlere aynı sesi ya da her vakte ayrı ses seçebilirsin. Widget'a tıklayınca susar. Sesler aynı düzeyde çalar; Windows'un sesi kısıksa Seher kendi sesini açar.
- **İmsakiye ve dini günler.** Aylık vakit tablosu, Ramazan imsakiyesi, 2035'e kadar kandil ve bayram tarihleri vardır.

| Görünüm | İmsakiye |
|---|---|
| ![Görünüm ayarları](docs/gorunum.png) | ![Aylık imsakiye](docs/imsakiye.png) |

| Renkler | Sesler |
|---|---|
| ![Renk planları ve kendi rengini seçme](docs/renkler.png) | ![Ses ve ezan seçimi](docs/sesler.png) |

| Güncelleme ve geri bildirim |
|---|
| ![Genel ayarlar](docs/genel.png) |

## Kullanım

[Son sürüm](https://github.com/alitekdemir/Seher/releases/latest) sayfasından birini indir:

| Dosya | Kime? |
|---|---|
| `Seher-Setup-x64-….exe` | Windows'a kurmak isteyen (önerilen). Yönetici izni istemez |
| `Seher-Portable-x64.exe` | Windows'ta kurmadan çalıştırmak isteyen |
| `Seher-Linux-x64.tar.gz`, `Seher-macOS-universal.tar.gz` | Linux ve macOS |

Windows uyarırsa **Ek bilgi › Yine de çalıştır**'ı seç; program imzalı değil.

- **Yerini seç:** Ayarlar › Görünüm'deki küçük ekranda bir yere tıkla ya da widget'ı sürükle. Görev çubuğunun içine de konabilir.
- **Günün vakitleri:** Fareyi widget'ın üzerinde beklet. Kenar çizgisi Windows'ta tıklamayı altındaki pencereye geçirir; üzerinde yarım saniye durunca tıklanabilir olur.
- **Ayarlar:** Çift tıkla ya da sağ tık › Ayarlar.
- **Gizle, göster, kapat:** Widget'a ya da saatin yanındaki simgeye sağ tıkla.
- **Güncelle:** Yeni sürüm çıkınca simgede küçük bir nokta görünür. Ayarlar › Genel › Güncelle.
- **Geri bildirim:** Ayarlar › Genel › Geri bildirim yaz. Hesap gerekmez. Mesajın, istersen e-postan ve kaydın son satırları, bir de Seher'in sürümü proje sahibinin Google tablosuna gider; konumun ve ayarların gitmez. Gönder'e basmadıkça hiçbir şey gitmez. GitHub hesabın varsa "GitHub'da yaz" da olur, orada yazılanlar herkese açıktır.

Ayarlar programın yanındaki `seher.json`, olan bitenin kısa kaydı `seher.log` dosyasındadır. Kayıt konumunu içermez ve kendiliğinden gönderilmez. Klasöre yazılamıyorsa kullanıcının ayar klasörü kullanılır.

**Kendi sesin:** Sesler sayfasında **Ses ekle**'ye bas ya da WAV, OGG, MP3 dosyasını programın yanındaki `sesler` klasörüne koy. Liste kendiliğinden yenilenir.

**Ezan:** Kayıtlar programa gömülü değildir. Sesler › Ezanlar'dan seçtiğin kayıt `sesler/ezan` klasörüne iner ve orada kalır; o klasöre kendi koyduğun ezanlar da listede görünür. Son 15 dakikada ve yeniden hatırlatırken ezan yerine kısa ses çalar.

## Vakitler nasıl hesaplanıyor?

Program güneşin konumundan hesaplar, sonra DİB'in kullandığı temkin sürelerini ekler: güneş −7, öğle +5, ikindi +4, akşam +7 dakika. Bu süreler her yerde aynıdır; ilçeye göre değişen tek şey koordinattır. DİB'in 2026-2027 vakitleriyle karşılaştırma:

| | Sonuç |
|---|---|
| Karşılaştırılan | 869 yer, 730 gün, 3.806.220 vakit |
| Dakikası dakikasına aynı | %99,08 |

Bu karşılaştırma Eylül 2026 verisiyle yapıldı. 28 Aralık 2026'da DİB sayfasından alınan 60 günlük veriyle yeniden bakıldı: 312.840 vaktin %99,7'si aynı, en büyük fark 1 dakika. Arada yalnız Hatay/Arsuz değişmişti; koordinatı yeni veriye göre düzeltildi.

- `cargo test` bunun bir örneğini (868 yer, yılın 4 günü) her seferinde sınar.
- DİB'in ayrı vakit yayımlamadığı 134 ilçe (Güngören, Çankaya, Konak gibi) il merkezinin vaktini kullanır.
- Yalnız Türkiye var. Saat her zaman UTC+3 alınır.

## Veriler

- `veri/konumlar.json`: 81 il, 922 ilçe. Koordinatlar haritadan alınmadı; DİB'in vakit tablolarına en iyi uyan nokta hesaplandı. Harita için kullanılmamalı. DİB bir yerin vakitlerini değiştirirse `araclar/konum_uret.py` ile yeniden üretilir.
- `veri/dini_gunler.json`: DİB'in [dini günler listelerindeki](https://vakithesaplama.diyanet.gov.tr/) hicrî ay başları, 2022-2035. Kandil ve bayramlar bunlardan hesaplanır. Ay başları hesaplanmaz: hilalin görülme ölçütü (güneşten 8°, ufuktan 5°) listedeki 174 ayın 157'sini veriyor, kalanında tarih bir gün kayıyor.

- `veri/ezanlar.json`: ezan listesi ve indirme adresleri. Bir kaydı kaldırmak için satırı silinir ve `src/ezan.rs` içindeki testin beklediği sayı güncellenir.

## Kod

| Dosya | Görevi |
|---|---|
| `ui/ortak.slint` | **Widget tarzları.** Yeni tarz buraya eklenir |
| `ui/widget.slint` | Widget, üzerine gelince açılan balon ve menü |
| `ui/ayarlar.slint` | Ayarlar penceresi |
| `src/uygulama.rs` | Akış: sayaç, konum, hatırlatma, ayarları bağlama |
| `src/yerlesim.rs` | Widget'ın ekrandaki yeri |
| `src/vakit.rs` | Vakit hesabı |
| `src/yer.rs`, `src/dini.rs` | İlçeler ve arama; hicrî tarih ve dini günler |
| `src/ses.rs`, `src/ezan.rs` | Ses çalma ve kendi seslerin; ezan indirme |
| `src/ayar.rs`, `src/renk.rs`, `src/sistem.rs` | Ayar dosyası; renk planları ve hesabı; işletim sistemine özel işler |

## Derleme

[rustup.rs](https://rustup.rs) ile Rust kur, sonra bu klasörde:

```
cargo test
cargo build --release
```

Linux'ta önce ALSA başlıkları gerekir: `sudo apt install libasound2-dev libfontconfig1-dev pkg-config`. Çalışırken ezan indirmek için `curl`, Ses ekle penceresi için `zenity` ya da `kdialog` kullanılır; Windows ve macOS'ta ek bir şey gerekmez.

Windows kurulum dosyası [Inno Setup](https://jrsoftware.org/isinfo.php) ile üretilir: `ISCC /DSurum=2.4.0 kurulum\seher.iss`

Geri bildirimin gideceği adres derlerken `WEB_APP_URL` ortam değişkeninden ya da `.env` dosyasından okunur; yoksa geri bildirim yalnız GitHub'da yazılır. Kendi betiğin için: `araclar/geri_bildirim.gs`.

`yayimla.ps1` değişiklikleri GitHub'a gönderir. `Cargo.toml` içindeki sürüm değiştiyse GitHub programı derler ve `DEGISIKLIKLER.md` içindeki notlarla yayımlar.

Windows dışında eksik olanlar: tam ekranda gizlenme, görev çubuğunu tanıma ve üstünde kalma, bildirim alanı simgesi, tek tıkla güncelleme, çizginin tıklamayı geçirmesi, sistem sesine uyum ve yuvarlak balon köşeleri. macOS'ta henüz denenmedi.

## Lisans ve kaynaklar

- Kod: MIT (`LICENSE`).
- Arayüz: [Slint](https://slint.dev), ücretsiz masaüstü lisansıyla. Bu lisans, Genel sayfasındaki Slint logosunun kalmasını ister.
- Yazı tipi: [Inter](https://github.com/rsms/inter), SIL OFL 1.1 (`yazi/OFL.txt`).
- Vakitler ve dini günler: T.C. Diyanet İşleri Başkanlığı. Tablolar [codexpertbuild/namazvakti-data](https://github.com/codexpertbuild/namazvakti-data), denetim verisi [mtunahanyollar/zikrflow-vakitler](https://github.com/mtunahanyollar/zikrflow-vakitler) deposundan alındı.
- Özellik fikri: [adhanclock/pwa](https://github.com/adhanclock/pwa). Kodu kullanılmadı.
- Ezanlar: kayıtlar okuyanlara aittir, bu depoda yer almaz; istenince [adhanclock/pwa](https://github.com/adhanclock/pwa) deposundan iner. Bir kaydın sahibiysen ve kaldırılmasını istiyorsan bildirim (issue) aç.
- Seher kuşu: [Freesound 346853](https://freesound.org/s/346853/) (Kinoton, CC0) kaydından kesit.
- Sofyan: proje sahibi hazırladı. Su damlası: ücretsiz ses sitesinden. Tahta vuruş: programda üretilir.

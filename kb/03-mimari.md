# Mimari

Kod ve arayüz dili Türkçedir: değişken, dosya ve ayar adları da Türkçe yazılır.

## Teknoloji

| Parça | Seçim | Not |
|---|---|---|
| Dil | Rust, 2021 sürümü, en az 1.89 | |
| Arayüz | Slint 1.19, winit, yazılımsal çizim | `unstable-winit-030` ile winit penceresine doğrudan ulaşılır |
| Ses | rodio 0.23 | WAV, OGG, MP3 |
| JSON | tinyjson | serde yerine; küçük kalsın diye |
| macOS işleri | objc2 0.6, objc2-app-kit 0.3 | Menü çubuğu; winit zaten getiriyor |
| Windows işleri | windows-sys 0.59 | Ana ses düzeyi için `windows` 0.62; cpal zaten getiriyor |

## Dosyalar

| Dosya | Görevi |
|---|---|
| `src/main.rs` | Başlatır; açılış hatasını kayda yazar ve gösterir |
| `src/uygulama.rs` | Akış: sayaç, konum, hatırlatma, kutu ve menü, ayarlar penceresini bağlama |
| `src/yerlesim.rs` | `Yer`: kenara, ortaya, görev çubuğuna yaslanma; pencereden bağımsız hesap |
| `src/vakit.rs` | Vakit hesabı, tarih ve saat yazımı |
| `src/yer.rs` | İl ve ilçeler, arama |
| `src/dini.rs` | Hicrî tarih, kandil ve bayramlar |
| `src/ayar.rs` | `seher.json` okuma, yazma, eski sürümden taşıma |
| `src/renk.rs` | Renk planları, renk hesabı, okunurluk |
| `src/bilgi.rs` | Tam ekranda çıkan kısa bilgi: ne zaman, ne yazar, nasıl solar |
| `src/ses.rs` | Ses çalma, düzey ölçme ve eşitleme, kısa sesler, klasöre ses ekleme |
| `src/ezan.rs` | Ezan listesi ve indirme |
| `src/ag.rs` | `curl` ile dosya indirme ve form gönderme |
| `src/bildirim.rs` | Geri bildirimin gönderilmesi, GitHub adresi |
| `src/guncelle.rs` | Yeni sürüm denetimi, indirme, doğrulama, exe'yi değiştirme ve geri alma |
| `src/kayit.rs` | `seher.log`, çökme kaydı |
| `src/sistem.rs` | İşletim sistemine özel işler; Windows ve ötekiler ayrı modül |
| `src/mac.rs` | Menü çubuğu, Dock'ta görünmeme, Seher.app'in yeri ve oturumla başlama |
| `ui/ortak.slint` | `Cizim`: widget tarzlarının çizimi. Ekranda da önizlemede de bu kullanılır |
| `ui/widget.slint` | Widget penceresi ve `Balon` (vakitler, vakit girdi, menü) |
| `ui/ayarlar.slint` | Ayarlar penceresi, `Tema` renkleri, ortak düğme ve sürgüler |
| `ui/ilk.slint` | İlk açılıştaki "Neredesin?" penceresi |
| `ui/uygulama.slint` | Arayüzün Rust'a açılan parçaları |
| `veri/konumlar.json` | 81 il, 922 ilçe; DİB numarası ve koordinat |
| `veri/dini_gunler.json` | DİB'in ilan ettiği hicrî ay başları, 2022-2035 |
| `veri/ezanlar.json` | Ezan adı, okuyanı, süresi, boyutu, adresi |
| `veri/ses/` | Programa gömülen kısa sesler |
| `kurulum/seher.iss` | Windows kurulumu (Inno Setup) |
| `kurulum/mac/` | `paketle.sh` Seher.app ve DMG üretir, `dene.sh` paketi GitHub'ın Mac'inde açıp dener |
| `araclar/mac_simge_uret.py` | `Seher.icns` ve menü çubuğu simgesini üretir |
| `araclar/konum_uret.py` | Koordinatları DİB vakitlerinden yeniden üretir |
| `araclar/simge_uret.py` | `seher.ico` ve `seher-nokta.ico` dosyalarını paketler |
| `tests/dib_vakitler.txt` | Vakit testinin DİB verisi |
| `yayimla.ps1` | Değişiklikleri GitHub'a gönderir |
| `.github/workflows/yayin.yml` | Sınama, üç platformda derleme, yayın |
| `DEGISIKLIKLER.md` | Sürüm notları; yayın sayfasına buradan gider |

`veri` ve `yazi` klasöründekiler derlemede exe'nin içine girer.

## Akış

1. `calistir`: kilit dosyasını (`seher.lock`) alır. Alamazsa `seher.goster` dosyasını bırakıp çıkar; çalışan kopya bunu görünce ayarlarını açar.
2. `seher.json` yoksa `ilk_acilis` yeri sorar; `basla` "Başla"ya basılınca çağrılır. O ana kadar `ilki_izle` çalışır.
3. `basla`: pencere gerçekten oluşana kadar 5 ms arayla dener, sonra Windows'a özel biçimi verir.
4. `saat_vurdu`: her tam saniyede çalışır. `guncelle` çağırır, gizlenmeyi, temayı ve Sesler sayfasını tazeler, kendini sonraki saniyeye kurar.
5. `guncelle`: sıradaki vakti hesaplar, vakit girişini ve renk kademesini işler, widget'a yazar, gerekiyorsa `cal` ve `balon_goster` çağırır.

**Ayar değişince:** arayüz `degisti` der → `ayarlari_oku` değerleri `Ayar` yapısına alır → `uygula` widget'ı tazeler → `kaydet_yakinda` 300 ms sonra dosyaya yazar.

**Yer:** `yerlestir` her saniye `Yer::kose` ile konumu hesaplar, değişmediyse pencereye dokunmaz. Böylece çözünürlük ya da görev çubuğu değişince widget yerini bulur. Sürüklerken `Yer::yapistir` çalışır.

**Kenar çizgisi:** `cizgiyi_izle` farenin yerini 100 ms arayla sorar; tıklamayı geçiren pencereye fare olayı gelmediği için gereklidir.

**Kopyalar arası işaret dosyaları** (ayar klasöründe, okununca silinir):

| Dosya | Kim bırakır? | Ne olur? |
|---|---|---|
| `seher.goster` | İkinci kez açılan Seher | Çalışan kopya kendini ve ayarlarını gösterir |
| `seher.kapat` | `Seher.exe --kapat` (kurulum programı) | Çalışan kopya kapanır |
| `seher.acildi` | `Seher.exe --guncellendi` (yeni sürüm) | Eski sürüm kapanır |

**Tam ekranda bilgi:** `guncelle` → `bilgi::tepki` (ses, kutu, bilgi olur mu?) → `bilgi::kaldi` / `girdi` → `bilgi_goster`. Kutu `BilgiResmi` penceresinde çizilir ama o pencere gösterilmez; resmi `take_snapshot` ile alınıp `sistem::Kat` katmanına verilir. `Kat`, `UpdateLayeredWindow` kullanan ayrı bir Win32 penceresidir. Her karede yalnız yeri ve görünürlüğü değişir; geri sayımda saniyede bir yeniden çizilir.

**Güncelleme:** `surumu_izle` (saniyede bir) → `Guncelleme::denetle` / `indir` → `surume_gec` kilidi bırakır, `Gecis::basla` exe'yi değiştirip yenisini açar → `gecisi_bekle`. `surum.json` dosyasını `yayin.yml` üretir; alanlarını değiştirirsen eski sürümler yenisini göremez.

**Durum nerede?** `Ayar` dosyaya yazılır. `Durum` (sıradaki vakit, kademe, onay bekleyen vakit) ve `SesRafi` (indirmeler, dosya süreleri) yalnız bellektedir.

**İş parçacıkları:** arayüz tek iş parçacığındadır. Ses çalma, ezan indirme ve Windows dosya seçme penceresi ayrı iş parçacığında çalışır; sonuçları saniyede bir okunur.

## Vakit hesabı

- Güneşin konumu Meeus formülleriyle, gün için bir kez 00:00 UT anında bulunur.
- İmsak −18°, yatsı −17°, güneş ve akşam −0,833°, ikindi asr-ı evvel.
- Temkin her yerde aynıdır: güneş −7, öğle +5, ikindi +4, akşam +7 dakika.
- Saat dilimi bilgisayardan bağımsız olarak UTC+3 alınır.
- İlçeler arasında değişen tek şey koordinattır. Koordinatlar haritadan alınmadı, DİB tablolarına en iyi uyan nokta bulundu. Harita için kullanılamaz.

Doğruluk: 869 yer ve 730 günde %99,08 aynı dakika (Eylül 2026 verisi). 28 Aralık 2026'da alınan 60 günlük veride %99,7 aynı, en büyük fark 1 dakika.

## Ayar dosyası (`seher.json`)

| Alan | Değer |
|---|---|
| `il`, `ilce` | Ad; ilçe bulunamazsa il merkezi |
| `tarz` | 0-7 |
| `dikey`, `saniye`, `dolsun` | doğru / yanlış |
| `boy` | 0,8-2,5 |
| `cizgi_tam`, `cubuk_uzunluk`, `cubuk_kalinlik` | Kenar çizgisi: boydan boya mı, ölçüleri |
| `halka_icerik`, `halka_zemin` | 0 süre, 1 dakika, 2 yalnız halka; 0 koyu, 1 açık, 2 sistem |
| `tema` | 0 açık, 1 koyu, 2 sistem |
| `renkler` | Üç renk kodu: normal, yaklaşıyor, az kaldı |
| `esik` | `[yaklaşıyor, az kaldı]`, dakika |
| `onay`, `ustte` | doğru / yanlış |
| `vakitte_gorun`, `bilgi_kapsul`, `bilgi_sayac`, `bilgi_renkli` | Tam ekranda bilgi ve görünüşü: doğru / yanlış |
| `ses` | Bütün vakitlerin sesi |
| `vakte_gore`, `vakit_sesleri` | Vakte göre düzeni ve beş vaktin sesi |
| `ses_kapali`, `duzey`, `az_kalinca` | Ses ayarları |
| `sesli_vakitler` | İmsaktan yatsıya altı vakit için ses açık mı |
| `tepsi`, `surum_denetle` | Bildirim alanı simgesi; yeni sürüm denetimi |
| `menu_suresi` | macOS menü çubuğunda süre yazsın mı |
| `yerler` | Her tarz için `[yatay yaslanma, dikey yaslanma, x, y, dikey mi]` ya da boş. Yatay: 0 serbest, 1 sol, 2 orta, 3 sağ. Dikey: 0 serbest, 1 üst, 2 orta, 3 görev çubuğunun üstü, 4 ekranın altı, 5 görev çubuğu. `x, y` fiziksel pikseldir; hangi ekranda olduğunu da söyler |

- **Ses anahtarı:** boşsa sessiz; `kus`, `sofyan`, `damla`, `tahta` hazır sesler; ötekiler `sesler` klasörüne göre dosya yolu (`zil.mp3`, `ezan/Türk üslubu, Remzi Er.mp3`).
- Eksik ya da geçersiz alan varsayılanla dolar, sınır dışı sayı aralığa çekilir.
- Bir alanın adı ya da anlamı değişirse eski dosya için taşıma kodu yazılır (`Ayar::oku` ve `duzelt`). Örnek: 2.1'in `renk` sıra numaraları 2.2'de `renkler` kodlarına çevrilir; 2.2'nin `konum`, `sag`, `alt`, `orta_x`, `orta_y` alanları 2.3'te `yerler` olur (`eski_yeri_al`). 2.4'ün `tekrar`, `tam_ekran_gizle` ve `gece_sessiz` alanları 2.5'te kalktı; imsakına ayrı ses seçen ya da gece sessizliğini kapatan kişide `sesli_vakitler` imsak için açık başlar.

## Sık yapılan eklemeler

**Yeni widget tarzı**
1. `ui/ortak.slint` › `Cizim` içine `if root.tarz == 8` bloğu ekle.
2. `ui/ayarlar.slint` › `tarzlar` listesine adını yaz.
3. `src/ayar.rs` › `TARZ_SAYISI` değerini artır.
4. Yatay ve dikey, saniyeli ve saniyesiz hâline ayrı ayrı bak.

**Yeni kısa ses**
1. Dosyayı `veri/ses/` içine koy.
2. `src/ses.rs` › `KISA` listesine ekle, dizinin boyunu artır. İlk sıradaki ses varsayılandır ve bozuk dosyanın yerine çalar.
3. Kaynağını ve lisansını `README.md` dosyasına yaz.

**Ezan ekleme ya da çıkarma**
1. `veri/ezanlar.json` içinde bir satır ekle ya da sil. `boyut` bayt olarak tam doğru olmalı; tutmazsa indirme başarısız sayılır.
2. `src/ezan.rs` içindeki `liste_tam` testi 14 kayıt bekler; sayıyı güncelle.

**Yeni renk planı**
1. `src/renk.rs` › `PLANLAR` listesine ekle, dizinin boyunu artır. Test, beyaz yazının okunduğunu denetler.
2. `ui/ayarlar.slint` planları 2 satır × 3 sütun çizer; altıdan fazlası için bu düzeni değiştir.

**Yeni ayar**
1. `src/ayar.rs`: `Ayar` yapısı, `Default` ve `alanlar!` listesi.
2. `ui/ayarlar.slint`: özellik ve sayfadaki satır.
3. `src/uygulama.rs`: `ayarlari_doldur` (yaz) ve `ayarlari_oku` (al).
4. `yazilan_aynen_okunur` testine ekle.

**Yeni ayar sayfası**
1. `sayfalar` listesine adını ekle, `if root.sayfa == N` bloğunu yaz.
2. Araya eklenirse sonraki sayfaların numaraları kayar: `.slint` içindeki sayfa numaralarını ve `src/uygulama.rs` içindeki `SESLER`, `GENEL` ve `GERI_BILDIRIM` değerlerini de güncelle.

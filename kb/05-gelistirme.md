# Geliştirme

## Kurulum ve derleme

[rustup.rs](https://rustup.rs) ile Rust kur, sonra proje klasöründe:

```
cargo test
cargo build --release
```

Windows'ta Rust kurulumunun istediği Visual Studio C++ araçları da gerekir. Çıkan dosya `target/release/Seher.exe` olur.

Linux'ta önce `sudo apt install libasound2-dev libfontconfig1-dev pkg-config` gerekir. Çalışırken ezan için `curl`, "Ses ekle" için `zenity` ya da `kdialog` kullanılır.

**Windows exe'sini Linux'ta derlemek** (yapay zekâ ortamında böyle yapıldı; Rust 1.97.1, standart kütüphane de küçültülerek):

```
RUSTC_BOOTSTRAP=1 cargo build --release -Z build-std=std,panic_abort --target x86_64-pc-windows-gnu
```

Bu yol `rust-src` bileşenini ve mingw-w64'ü ister. Düz `cargo build --release` de çalışan bir program üretir, ama dosya boyutu farklı olabilir. Yayımlanan dosyaları GitHub kendi Windows, Linux ve macOS makinelerinde derler.

## Testler

`cargo test` 39 test (Windows'ta 40) çalıştırır. En önemlisi `dib_butun_ilceler`: 868 yerin yılın dört günündeki vakitlerini DİB verisiyle karşılaştırır.

İsteğe bağlı iki test ortam değişkeniyle açılır, yoksa hemen geçer:

| Değişken | Ne yapar? |
|---|---|
| `SEHER_AG=1` | Bir ezanı gerçekten indirir ve tabloya gerçek bir deneme mesajı gönderir (internet ister) |
| `SEHER_EZAN=klasör` | O klasördeki kayıtların açıldığına bakar |

## Windows'suz deneme

Windows sürümü Linux'ta Wine ile denenebilir. Bugüne kadar şöyle yapıldı:

- `Xvfb` ile 1920x1080 sanal ekran, `xdotool` ile tıklama ve yazma, `import` ile ekran görüntüsü.
- Wine'ın `system32\curl.exe` dosyası yerine küçük bir sahte program konur. Seher'in bütün ağ işleri `curl` üzerinden geçtiği için güncelleme, ezan ve geri bildirim böylece internetsiz sınanır. Sahte program `surum.json`, exe ve mp3 isteklerine hazır dosyayı standart çıktıya yazar; `--data-binary` gelirse gövdeyi saklayıp `TAMAM` döndürür. İstenen hata koduyla çıkarak internetsizlik (6) ve bulunamadı (22) denenir.
- Güncelleme için `Cargo.toml` sürümü geçici olarak artırılıp ikinci bir exe derlenir.
- Kurulum dosyası Wine'da Inno Setup 6.4 ile üretilir: `ISCC /DSurum=2.4.0 /DExe=...\Seher.exe kurulum\seher.iss`.

Wine her şeyi göstermez: gerçek ses düzeyi, görev çubuğu ve tıklama geçirme yalnız gerçek Windows'ta anlaşılır.

## Elle bakılacaklar

Arayüzün otomatik testi yoktur. Arayüze dokunan bir değişiklikten sonra:

- [ ] Widget sürükleniyor; kenara, ortaya ve görev çubuğuna yapışıyor
- [ ] Küçük ekranda seçilen her yere gidiyor; ikinci ekran varsa orada da
- [ ] Kenar çizgisinin üstünden alttaki pencereye tıklanıyor, fare durunca kutu açılıyor
- [ ] Üzerine gelince vakitler açılıyor, sağ tık menüsü dışarı tıklanınca kapanıyor
- [ ] Ayarlar açık ve koyu temada okunuyor
- [ ] Vakit girince beyaza dönüyor, ses çalıyor, tıklayınca susuyor
- [ ] Tam ekran videoda ve sunumda bilgi iniyor, altı görünüyor, tıklama alta geçiyor, ses çalmıyor (bant, kapsül, geri sayım; %100 ve %150 ölçek, ikinci ekran)
- [ ] Yatay, dikey ve Kenar çizgisi doğru görünüyor
- [ ] Bildirim alanı simgesi: ipucu, tıklama, sağ tık, gizle ve göster
- [ ] Kurulum, üstüne kurma, kaldırma
- [ ] Eski `seher.json` ile açılınca ayarlar korunuyor

Vakit girişini beklemeden denemek için bilgisayar saatini vakitten birkaç saniye öncesine al. Deneme bitince saati geri düzeltmeyi unutma.

## Bilinen tuzaklar

Çoğu geliştirme sırasında yaşandı ve çözüldü; aynı yere dokunurken dikkat et.

**Slint**
- `FocusScope` tıklamaları yutar. Düğme gibi davranan bileşenlerde `focus-on-click: false` gerekir.
- `PopupWindow` içinde önce seçimi bildir, sonra `close()` çağır. Tersinde seçim kaybolur.
- Her saniye tazelenen listeyi yalnız değiştiyse yaz. Yoksa kaydırılan yer başa döner.
- Sürgü oynarken sürgünün değerini Rust'tan geri yazma. Yuvarlama yüzünden sürgü elden kaçar.
- Pencere, olay döngüsü başladıktan sonra oluşur. `with_winit_window` o ana kadar hiçbir şey yapmaz; bu yüzden `basla` yeniden dener ve tema her saniye denetlenir.

**Windows**
- Küçük pencereye en az boyut dayatılır, tıklanınca odak verilir. `sistem.rs` içindeki `alt_islem` ikisini de önler.
- winit pencere stilini baştan yazar ve widget görev çubuğunda düğme kazanır. Aynı işlev `WM_STYLECHANGING` ile bunu düzeltir.
- Masaüstü ve Alt+Tab ekranı da ekranı kaplar. Tam ekran uygulama sanılmasınlar diye `KABUK` listesinde elenirler.
- Menü odak almaz, bu yüzden "odak gitti" olayı gelmez. Dışarı tıklama 40 ms arayla sorulur.
- Windows gösterilmeyen küçük pencereyi de büyütür. `BilgiResmi` bu yüzden her çizimde yeniden boyutlanır, fazlası kesilir.
- Tıklamayı geçiren pencere `WS_EX_LAYERED` ister ve `SetLayeredWindowAttributes` çağrılmazsa hiç görünmez.
- Wine'da Başlat menüsü açıldıktan sonra görev çubuğu widget'ın üstünde çizilir, pencere sırası doğru olsa bile. Programın hatası değildir.
- Çalışan exe silinemez ve üstüne yazılamaz ama adı değiştirilebilir; güncelleme buna dayanır.
- Çalışan exe'nin üstüne yazılamaz. Yeni sürümü koymadan önce programı kapat.

**Rust tarafı**
- Kaynak dosya yolu Windows'ta `src\kayit.rs`, Linux'tan derlenince `src/kayit.rs` olur. Yola bakan test yalnız GitHub'ın Windows makinesinde düşer (2.4.0'da yaşandı).
- Testler aynı anda koşar ve kayıt dosyasını paylaşır; son satıra değil, aranan satıra bakılmalıdır.
- `.env` değişince cargo dosyanın tarihine bakar. Eski tarihli bir `.env` konursa adres yenilenmez; dosyayı yeniden kaydet.
- `RefCell` ödünç almalarını kısa tut. `ayar` ya da `raf` ödünçteyken onu yeniden isteyen bir işlev çağrılırsa program kapanır.

**Veri**
- DİB bir ilçenin ölçüm noktasını değiştirebilir (örnek: Hatay/Arsuz, 2026). O zaman `araclar/konum_uret.py` ile koordinat yenilenir.
- `konum_uret.py` içindeki temkin ve güneş hesabı `src/vakit.rs` ile aynı kalmalıdır.

## Yayımlama

`yayimla.ps1` kişinin kendi Git oturumuyla çalışır. İlk çalıştırmada depoda yeni Seher yoksa eski içeriğin yerine geçer; önce ne silineceğini yazar ve `EVET` ister. Sonraki çalıştırmalarda yalnız değişiklikleri gönderir.

GitHub her gönderimde testleri çalıştırır. `Cargo.toml` içindeki sürüm henüz yayımlanmadıysa üç platformda derler, Windows kurulumunu üretip kurma ve kaldırmayı dener, sürümü doğrudan yayımlar. Bir derleme başarısızsa hiçbir şey yayımlanmaz; düzeltip yeniden göndermek yeter.

Geri bildirim adresi depoda durmaz. Bilgisayarda klasördeki `.env` dosyasında, GitHub'da Settings › Secrets and variables › Actions altındaki `WEB_APP_URL` gizli değişkenindedir; `build.rs` programa yazar. Gizli değişken yoksa yeni sürüm yayımlanmaz, `.env` yoksa program derlenir ama geri bildirim gönderemez. Betik değişince Apps Script'te aynı dağıtım güncellenir (Dağıtımları yönet › Düzenle › Yeni sürüm); adres böylece aynı kalır.

Sürüm yeniyse `yayimla.ps1` sorar. Enter: kod `deneme` dalına gider ve GitHub sayfası açılır; orada Run workflow ile `deneme` dalı seçilir. `mac-deneme` işi DMG'yi üretir, GitHub'ın Mac'inde açar, DMG'yi ve ekran görüntülerini `Seher-macOS-deneme` adıyla bırakır, hiçbir şey yayımlanmaz. `YAYIMLA`: `main` dalına gider ve yayımlanır. Mac paketi orada da açılıp denenir; açılmazsa yayın durur.

Yapay zekâ aracı `yayin.yml` dosyasını GitHub'a kendisi gönderemez; `yayimla.ps1` ötekilerle birlikte gönderir ve dosya yoksa ya da eskiyse durur.

## Yeni sürüm çıkarırken

1. `Cargo.toml` içindeki sürümü artır.
2. `cargo test` çalıştır, elle bakılacaklar listesini geç.
3. `README.md`, `docs/` içindeki ekran görüntüleri ve `kb/` belgelerini güncelle.
4. `kb/06-yol-haritasi.md` içindeki sürüm geçmişine satır, `DEGISIKLIKLER.md` dosyasına bölüm ekle.
5. `yayimla.ps1` dosyasını çalıştır.

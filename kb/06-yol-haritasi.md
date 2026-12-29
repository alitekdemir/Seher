# Durum ve yol haritası

**29 Aralık 2026:** 2.5.0 yazıldı, yayımlanmadı. 39 test geçti. Tam ekran bilgisi Wine'da, ilk açılış, Genel ve Geri bildirim sayfaları Linux'ta denendi; 2.5.0 gerçek Windows'ta henüz denenmedi. Mac paketi hiç çalıştırılmadı, yalnız kodu Mac için derleme denetiminden geçti. Yayındaki sürüm 2.4.0.

**İşlerin güncel listesi ve öncelik sırası:** [Seher Product Backlog](https://claude.ai/artifact/NcD3NrW1XEJYkboyqKTQTd) (proje sahibine özel bağlantı). Buradaki listeyle çelişirse o esastır.

## Buradan devam et

Sıradaki iş 2.5.0'ı yayımlamak. Sonra backlog'daki ilk işler:

1. **Gerçek Windows denemesi.** Kısık seste duyulma, görev çubuğundaki yerler, çizginin tıklamayı geçirmesi, ezan indirip çalma, kurulum dosyası, bildirim alanı simgesi, tam ekranda kısa bilgi, ilk açılış penceresi. Tek tıkla güncelleme 2.5.0 yayımlanınca 2.4.0'dan denenebilir.
2. **Hazır ses listesi.** Proje sahibi yeni sesler deniyor (`sesler` klasörü).

## Yayından kalan küçük işler

- [ ] `LICENSE`: telif sahibi olarak "Seher" yazıyor. Proje sahibinin adı yazılabilir.
- [ ] `veri/ses/su-damlasi.mp3`: alındığı sayfanın bağlantısı `README.md` dosyasına yazılsın.
- [ ] Ezan kayıtları: kaynak deponun lisansı kodu kapsıyor, okuyanların izni belirtilmemiş. İtiraz gelen kayıt listeden çıkarılacak.
- [ ] `yayimla.ps1` ile önce deneme gönderilsin, GitHub'ın Mac'inden çıkan ekran görüntülerine bakılsın.
- [ ] Seher.app gerçek bir Mac'te denensin: ilk izin, menü çubuğu, yer sürükleme, oturumla başlama, ses.
- [ ] Seher kuşu için üç kesitten biri seçilsin. Şimdilik 1 numaralı kullanılıyor.

## Sonraki fikirler

- DİB vakitleriyle haftalık otomatik karşılaştırma
- Ayarlarda "konum listesini güncelle" düğmesi
- Portable sürümün ayarlarını kuruluma taşıma
- Yeni widget tarzları
- Linux'ta bildirim alanı; Linux ve macOS'ta tek tıkla güncelleme, tam ekranda gizlenme
- İmzalı exe
- `veri/dini_gunler.json` listesinin 2036 ve sonrası için uzatılması (DİB yayımlayınca)

## Bilinen kusurlar ve sınırlar

- Görev çubuğundaki yerler yalnız ekranın altındaki yatay görev çubuğunda çalışır.
- Seher en çok kendi sesini sonuna kadar açabilir. Windows'un sesi çok kısıksa ses yine hafif kalır.
- Program taşınır ya da dosya adı değişirse "Bilgisayarla birlikte başlat" kapatılıp yeniden açılmalıdır.
- Yalnız Türkiye'deki yerler var.
- Exe imzalı değildir; Windows ilk açılışta uyarı gösterebilir. İmzasız macOS sürümü elle izin ister.

## Sürüm geçmişi

| Sürüm | Tarih | Değişenler |
|---|---|---|
| Python sürümü | | İlk deneme. Bırakıldı, hiçbir parçası kullanılmıyor |
| 2.0 | 28 Aralık 2026 | Rust ve Slint ile yeniden yazıldı: widget tarzları, ayarlar penceresi, hatırlatma, sesler, imsakiye, dini günler |
| 2.1 | 29 Aralık 2026 | Seher adı ve Ufuk çizgisi simgesi, dışarı tıklanınca kapanan menü, canlı tema, kaydırılan ilçe listesi, hicrî yıl, DİB listesinden dini günler |
| 2.2 | 29 Aralık 2026 | Renkler sayfası, Sesler sayfası, ezanlar, klasörden kendi sesin, gerçek kayıtlı kısa sesler, kutuda dolu satır |
| 2.3 | 29 Aralık 2026 | Halka tarzı, küçük ekranda yer seçme, 1 px ve tıklamayı geçiren çizgi, ses eşitleme ve dengeleme, gruplu menü, yayımlama betiği |
| 2.4 | 29 Aralık 2026 | Kurulum dosyası ve portable sürüm, tek tıkla güncelleme, bildirim alanı simgesi, kayıt ve geri bildirim |
| 2.5 | | Tam ekranda kısa bilgi, tek sürgüyle kademe süreleri, ses çalan vakitler, menü simgeleri, Mac paketi, ilk açılış penceresi, ayrı Geri bildirim sayfası |

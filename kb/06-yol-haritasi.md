# Durum ve yol haritası

**29 Aralık 2026:** 2.4.0 yazıldı. 33 test geçti. Güncelleme, geri alma, kurulum ve kaldırma Wine'da denendi; gerçek Windows'ta henüz denenmedi. Yayındaki sürüm 2.3.0.

**İşlerin güncel listesi ve öncelik sırası:** [Seher Product Backlog](https://claude.ai/artifact/NcD3NrW1XEJYkboyqKTQTd) (proje sahibine özel bağlantı). Buradaki listeyle çelişirse o esastır.

## Yayından kalan işler

- [ ] `LICENSE`: telif sahibi olarak "Seher" yazıyor. Proje sahibinin adı yazılabilir.
- [ ] `veri/ses/su-damlasi.mp3`: alındığı sayfanın bağlantısı `README.md` dosyasına yazılsın.
- [ ] Ezan kayıtları: kaynak deponun lisansı kodu kapsıyor, okuyanların izni belirtilmemiş. İtiraz gelen kayıt listeden çıkarılacak.
- [ ] Windows'ta denensin: ses dengeleme, görev çubuğundaki yerler, çizginin tıklamayı geçirmesi.
- [ ] Seher kuşu için üç kesitten biri seçilsin. Şimdilik 1 numaralı kullanılıyor.
- [ ] Gerçek Windows'ta bir ezan indirilip çalınsın.
- [ ] Kullanılmayan dosyalar silinsin (`.gitignore` sonundaki liste ve eski exe'ler). GitHub'a zaten gönderilmezler.

## Sıradaki iş: Yayın (6. faz)

- Hazır seslerin son listesi (proje sahibi yeni sesler deniyor)
- DİB vakitleriyle haftalık otomatik karşılaştırma
- Ayarlarda "konum listesini güncelle" düğmesi

## Sonraki fikirler

- Yeni widget tarzları
- macOS'ta deneme ve eksiklerin giderilmesi
- Linux ve macOS'ta tam ekranda gizlenme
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

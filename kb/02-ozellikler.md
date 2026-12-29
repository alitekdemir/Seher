# Özellikler ve davranışları

Sürüm 2.3.0'da olanlar. Buradaki değerler koddan alındı.

## Widget

- Sıradaki vakte kalan süreyi gösterir. Bir saatten az kalınca saat hanesi yazılmaz. Saniye kapatılabilir.
- Genişliği sabittir: `00:00:00` ya da `00:00` kalıbına göre ölçülür. Süre kısalınca widget oynamaz.
- Yatay ya da dikey olabilir.
- Boyut çarpanı 0,8 ile 2,5 arasındadır.
- Zemin ya da çizgi, iki vakit arasında kalan payı gösterir. "Azalsın" seçilirse vakit yaklaştıkça azalır, "Dolsun" seçilirse dolar.

**Tarzlar** (`seher.json` içindeki sıra numarasıyla):

| No | Ad | Not |
|---|---|---|
| 0 | Dolgu | Varsayılan |
| 1 | Çerçeve | |
| 2 | Alt çizgi | |
| 3 | Su seviyesi | |
| 4 | Kum saati | |
| 5 | Rakam | |
| 6 | Kenar çizgisi | Süre yazmaz. Ayrıntısı aşağıda |
| 7 | Halka | Süre, dakika ("38 dk", "1 sa 12 dk") ya da yalnız halka. Zemini koyu, açık ya da sistem. Az kalınca ve vakit girince sağ üstünde nokta çıkar |

**Kenar çizgisi:**

- "Boydan boya" (varsayılan) ekranın bir kenarını baştan başa kaplar. Kapatılınca uzunluk 60 px ile kenar boyu arasında seçilir (varsayılan 640). Kalınlık 1-16 px (varsayılan 3).
- Boydan boya çizgi yatayda soldan, dikeyde alttan dolar. Kısa çizgi ekranın içine doğru dolar: soldaki sağa, sağdaki sola, ortadaki iki yana. Kısa çizginin boş bölümü daha açık renktir; koyu zeminde nerede bittiği görünür.
- Windows'ta tıklama çizginin altındaki pencereye geçer. Fare üzerinde yarım saniye durunca vakit kutusu farenin yanında açılır ve çizgi, fare ayrılana kadar tıklanabilir olur. Kutunun üzerinde de sağ tık menüyü, çift tık ayarları açar.
- Vakit girince çizgi beyaza döner, en az 6 px olur ve doğrudan tıklanabilir.

**Yer:**

- Görünüm sayfasındaki küçük ekranda seçilir. Kenar çizgisinde kenarlara (en üst, görev çubuğunun üstü, en alt, sol, sağ; kısa çizgide her kenar üç bölüm), öteki tarzlarda 8 noktaya ya da görev çubuğunun soluna ve saatin yanına tıklanır.
- Sürüklenen widget kenara, ortaya ya da görev çubuğuna yapışırsa o nokta seçilir. Boş bir yere bırakılırsa "Kendi yerim" olur.
- Yan kenar seçilince widget dikey, ötekilerde yatay olur; çizgi dışındaki tarzlarda bu sonradan değiştirilebilir.
- Her tarz son yerini hatırlar. İlk kez seçilen tarz önceki tarzın yerinde açılır; Kenar çizgisi ise ekranın en üstünde.
- Birden çok ekran varsa "Ekran" seçimi çıkar.

**Fare ile:**

| Hareket | Sonuç |
|---|---|
| Sürükleme | Taşınır; ekranın kenarlarına, ortasına ve görev çubuğuna yapışır |
| Üzerinde bekleme (0,45 sn) | Günün vakitleri açılır; sıradaki vaktin satırı widget'ın o anki rengiyle doludur |
| Tıklama | Giren vakti onaylar, çalan sesi susturur |
| Çift tıklama | Ayarlar |
| Sağ tıklama | Menü: Ayarlar, Sesi kapat / aç, 1 saat gizle, Kapat |

Menü, dışarı tıklanınca ya da Esc ile kapanır.

## Renk kademeleri

| Kademe | Ne zaman? | Ayar aralığı |
|---|---|---|
| Normal | Diğer zamanlar | |
| Yaklaşıyor | Son 45 dakika | 20-90 |
| Az kaldı | Son 15 dakika | 5-15 |

Yeni kademeye geçince widget bir kez parlar.

- Altı hazır plan vardır: Seher (varsayılan), Deniz, Orman, Gece, Sade, Belirgin.
- Her kademenin rengi ton, canlılık ve koyuluk sürgüleriyle, renk koduyla ya da sekiz hazır renkten seçilebilir.
- Beyaz yazının okunmadığı açık renkler kendiliğinden koyultulur (kontrast en az 4,5).

## Vakit girince

1. Widget beyaza döner, süre sıfırda durur, ses çalar ve "... vakti girdi" kutusu açılır. Kutu 30 saniye sonra kapanır, widget beyaz kalır.
2. Kişi widget'a ya da "Tamam"a tıklayınca ses susar ve sayaç sıradaki vakte geçer.
3. Onaylanmazsa 10 dakika sonra bir kez daha uyarır. Kutudaki "10 dakika sonra hatırlat" sesi susturur ve bu süreyi yeniden başlatır.
4. Sıradaki vakte az kaldı süresi (varsayılan 15 dakika) kalınca onay beklemeyi bırakır.

Ek kurallar:

- Güneş namaz vakti olmadığı için güneş doğunca onay istenmez ve ses çalmaz. "Az kalınca da çal" açıksa güneşin doğmasına az kaldığında ses çalar; "Vakte göre" düzeninde bu, imsak için seçilen sestir.
- "Vakit girince onay bekle" kapatılırsa widget hemen sıradaki vakti saymaya başlar.
- Bilgisayar uykudan vakitten iki dakika ya da daha geç uyanırsa vakit girişi sesi çalmaz.

## Sesler

- **Kısa sesler (programın içinde):** Seher kuşu (varsayılan), Sofyan, Su damlası, Tahta vuruş.
- **Ezanlar:** 14 kayıt listelenir. "İndir" seçilen kaydı `sesler/ezan` klasörüne indirir. Bu klasöre elle konan ezanlar da listede çıkar.
- **Kendi seslerin:** `sesler` klasöründeki WAV, OGG ve MP3 dosyaları. Sesler sayfası açıkken liste her saniye yenilenir. "Ses ekle" seçilen dosyaları bu klasöre kopyalar. Çalınamayan dosya "çalınamıyor" diye işaretlenir ve ses seçiminde çıkmaz.
- Ses "Hepsi aynı" ya da "Vakte göre" (İmsak, Öğle, İkindi, Akşam, Yatsı) seçilir.

| Durum | Ne çalar? |
|---|---|
| Vakit girince | Seçilen ses ya da ezan |
| 10 dakika sonraki hatırlatma | Seçilen ses; 15 saniyeden uzunsa yerine Seher kuşu |
| Az kalınca (ayrıca açılır, başta kapalı) | Seçilen ses; 15 saniyeden uzunsa yerine Seher kuşu |
| Gece sessiz açıkken 23:00-06:00 | Hiçbir şey. Tek ayrıcalık: "Vakte göre" düzeninde imsak için seçilen ses |
| Seçilen dosya silinmişse | Seher kuşu |

- Her ses çalmadan önce ölçülür ve aynı duyulan düzeye (−16 LUFS) getirilir. Kısık kayıt yükselir, yüksek kayıt kısılır. Uzun seslerde ilk 60 saniyeye bakılır.
- Windows'un ana sesi yarıdan kısıksa Seher'in sesi, kendi sonuna kadar açılır; Windows'un sesi değiştirilmez. Windows tamamen sessizse ses duyulmaz.
- Menüdeki "Sesi kapat" bütün sesleri susturur, seçili sesleri değiştirmez.
- Sayfadan dinlenen ses, ayarlar penceresi kapanınca susar.
- Kendi sesini silmek ikinci bir tıklama ister. İndirilen ezan yeniden indirilebildiği için hemen silinir.

## Ayarlar penceresi

| Sayfa | İçinde ne var? |
|---|---|
| Konum | İl ya da ilçe arama (81 il, 922 ilçe), günün vakitleri |
| İmsakiye | Aylık vakit tablosu ve Ramazan tabloları, hicrî tarihle |
| Dini günler | 2022-2035 kandil ve bayramları, yıl seçimiyle |
| Görünüm | Yer, tarz, yön, saniye, boyut, ilerleme yönü, pencere teması |
| Renkler | Hazır planlar ve kendi rengini seçme |
| Hatırlatma | Kademe süreleri, onay, yeniden hatırlatma, tam ekranda gizlenme |
| Sesler | Yukarıda anlatılanlar |
| Genel | Bilgisayarla başlatma, her zaman üstte, sürüm ve Slint logosu |

- Sol menü üç gruptur: Vakitler (Konum, İmsakiye, Dini günler), Widget (Görünüm, Renkler), Uyarılar (Hatırlatma, Sesler). Genel, çizginin altındadır.
- Pencere teması açık, koyu ya da sistemle aynı olabilir. Widget'ın rengini etkilemez.
- Değişiklikler hemen uygulanır ve kaydedilir; "Kaydet" düğmesi yoktur.

## Program davranışı

- Tek kopya çalışır. İkinci kez açılırsa çalışan kopya kendini ve ayarlarını gösterir.
- İlk açılışta Konum sayfası gelir.
- Ayarlar programın yanındaki `seher.json` dosyasındadır. Oraya yazılamıyorsa kullanıcının ayar klasörü kullanılır.
- Bozuk ayar dosyası silinmez, `seher.bozuk.json` adıyla kenara alınır.
- Bir uygulama tam ekrandayken gizlenir (yalnız Windows).

## Platform farkları

| Özellik | Windows | Linux | macOS |
|---|---|---|---|
| Widget, ayarlar, sesler | Var | Var | Denenmedi |
| Tam ekranda gizlenme | Var | Yok | Yok |
| Görev çubuğunun üstünde kalma | Var | Yok | Yok |
| Görev çubuğunu tanıma | Var | Yok | Yok |
| Çizginin tıklamayı geçirmesi | Var | Yok | Yok |
| Sistem sesine uyum | Var | Yok | Yok |
| Yuvarlak kutu köşeleri | Windows 11'de | Yok | Yok |

Wayland kullanan Linux masaüstlerinde program yerini seçemez ve kendini üstte tutamaz.

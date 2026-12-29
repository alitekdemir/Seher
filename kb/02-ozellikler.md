# Özellikler ve davranışları

Sürüm 2.4.0'da olanlar. Buradaki değerler koddan alındı.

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
| Sağ tıklama | Menü: varsa Yeni sürüm, Ayarlar, Sesi kapat / aç, 1 saat gizle / Göster, Kapat |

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
4. Sıradaki vakte az kaldı süresi (en çok 15 dakika) kalınca onay beklemeyi bırakır.

Ek kurallar:

- Ses yalnız Hatırlatma sayfasında seçilen vakitlerde çalar. İmsak ve Güneş kapalı başlar. Güneş namaz vakti olmadığı için doğunca onay istenmez ve hep kısa ses çalar. "Az kalınca ses çal" açıksa güneşin doğmasına az kaldığında imsakın ses seçimi geçerlidir.
- "Vakit girince bekle" kapatılırsa widget hemen sıradaki vakti saymaya başlar; 10 dakika sonraki hatırlatma da olmaz.
- Bilgisayar uykudan vakitten iki dakika ya da daha geç uyanırsa vakit girişi sesi çalmaz.

## Tam ekranda (yalnız Windows)

Widget'ın bulunduğu ekranda bir uygulama tam ekrandayken widget gizlenir, ses çalmaz ve "vakti girdi" kutusu açılmaz. İki seçenek vardır:

- **Gizlen:** Hiçbir şey görünmez.
- **Vakitte Görün** (varsayılan): Vaktin çıkmasına 45 ve 15 dakika kala (Hatırlatma sayfasındaki iki süre) ve vakit girince üstten kısa bir bilgi iner. 4 saniyede solup kaybolur, tıklamayı alttaki pencereye geçirir.

| Seçenek | Değerler |
|---|---|
| Biçim | Bant (ekran boyunca) ya da Kapsül |
| Yazı | "Öğlenin çıkmasına 45 dk" ya da geri sayım (00:44:59). Vakit girince hep vaktin adı yazar |
| Renk | Siyah ya da Renkli: 45'te yaklaşıyor, 15'te az kaldı, vakit girince normal renk |

- Güneş doğunca "Güneş doğdu" yazar. Güneş ile öğle arasında çıkacak bir vakit olmadığı için kalan süre bilgisi verilmez.
- Tam ekrandan çıkınca widget, onaylanmamış vakit için beyaz bekler; ses çalmaz. O sırada 10 dakika hatırlatmasının zamanı geldiyse atlanır.
- "Ekranda göster" bilgiyi tam ekran beklemeden gerçek boyunda oynatır.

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
| Vaktin sesi Hatırlatma sayfasında kapalıysa | Hiçbir şey |
| Tam ekranda bir uygulama varken | Hiçbir şey |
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
| Hatırlatma | Kademe süreleri, ses çalan vakitler, az kalınca ses, onay, tam ekranda bilgi |
| Sesler | Yukarıda anlatılanlar |
| Genel | Bilgisayarla başlatma, her zaman üstte, bildirim alanı (Mac'te menü çubuğunda süre), yeni sürüm, Hakkında bağlantıları |
| Geri bildirim | Tür, mesaj, e-posta, teknik kayıt |

- Sol menü üç gruptur: Vakitler (Konum, İmsakiye, Dini günler), Widget (Görünüm, Renkler), Uyarılar (Hatırlatma, Sesler). Genel ve Geri bildirim, çizginin altındadır.
- Slint logosu, Genel sayfasındaki "Slint ile yapıldı" bağlantısına basınca açılır. Lisans logonun kalmasını ister.
- Pencere teması açık, koyu ya da sistemle aynı olabilir. Widget'ın rengini etkilemez.
- Değişiklikler hemen uygulanır ve kaydedilir; "Kaydet" düğmesi yoktur.

## Bildirim alanı (yalnız Windows)

- Üzerine gelince sıradaki vakit ve kalan süre ("Öğle · 1 sa 12 dk"), onay beklenirken "Öğle vakti girdi" yazar.
- Tıklayınca ayarlar, sağ tıklayınca widget'taki menü açılır. Balon bildirimi göstermez.
- Yeni sürüm varken simgede nokta olur. Genel sayfasından kapatılabilir.

## Menü çubuğu (yalnız macOS)

- Simge hep durur. Yanında sıradaki vakte kalan süre yazar ("1:24"); süre Genel sayfasından kapatılabilir.
- Tıklayınca menü açılır: üstte sıradaki vakit ve kalan süre, altında sağ tık menüsündeki işler.
- Seher Dock'ta ve Cmd+Tab listesinde görünmez. Uygulamalar'dan yeniden açılırsa ayarları gösterir.

## Güncelleme

1. Açılıştan 3 dakika sonra, ardından günde bir kez GitHub'daki `surum.json` okunur. Yanıt gelmezse her saat yeniden denenir. "Yeni sürüm" düğmesi kapalıysa bakılmaz; "Şimdi bak" her zaman çalışır.
2. Yeni sürüm varsa menüde satır, sol menüde ve simgede nokta çıkar. Widget değişmez, ses çalmaz.
3. "Güncelle" (Windows) yeni exe'yi indirir; boyutunu ve SHA-256 özetini denetler. Eski exe `Seher.eski` olur, yenisi yerine geçip açılır. Yenisi açıldığını bildirince eskisi kapanır.
4. Yeni sürüm hemen kapanırsa ya da 20 saniyede açılmazsa eski exe geri konur, neden Genel sayfasında yazar.
5. Exe'nin adı değişmez. Kurulmuş Seher, Yüklü uygulamalar listesindeki sürüm numarasını da yeniler.
6. Linux ve macOS'ta indirme sayfası açılır.

## Kurulum ve kaldırma (Windows)

- Tek ekran: "Masaüstüne kısayol koy" ve "Bilgisayar açılınca başlat" (ikisi de işaretli), "Kur". Yönetici izni istemez; yer `%LocalAppData%\Programs\Seher`.
- Üstüne kurarken çalışan Seher kapatılır, sonra yeniden açılır. Ayarlar korunur.
- Kaldırırken ayarların ve seslerin silinip silinmeyeceği sorulur; varsayılan saklamaktır.
- Portable bir kopyanın ayarları kuruluma kendiliğinden taşınmaz.

## Kayıt ve geri bildirim

- `seher.log`: açılış, kapanış, vakit girişi, çalan ya da çalmayan ses, indirmeler, güncelleme, çökme. 256 KB'ı geçince eski yarısı silinir. Konum yazılmaz.
- Son sorun Genel sayfasında yazar; çökme bir sonraki açılışta görünür.
- Geri bildirim sayfası: tür (Hata, Öneri, Soru), mesaj, isteğe bağlı e-posta, isteğe bağlı teknik kaydın son satırları (en çok 20; "Ne gittiğine bak" giden satırları gösterir).
- Gönder, mesajı sürüm bilgisiyle proje sahibinin Google tablosuna yazar (`araclar/geri_bildirim.gs`). Konum ve ayarlar gitmez.
- Gitmezse nedeni yazılır, mesaj silinmez. "GitHub'da yaz" aynı mesajı tarayıcıda GitHub issue sayfasında açar; e-posta oraya eklenmez.
- Betik günde en çok 200 mesaj yazar, 30 e-posta atar; mesaj en çok 4000 harftir.

## Program davranışı

- Tek kopya çalışır. İkinci kez açılırsa çalışan kopya kendini ve ayarlarını gösterir.
- İlk açılışta yalnız "Neredesin?" penceresi gelir: arama, seçilen yerin vakitleri, "Bilgisayar açılınca başlasın", "Başla". Widget ve sesler yer seçilince başlar.
- Yer seçmeden kapatılırsa program da kapanır, hiçbir şey kaydedilmez, sonraki açılışta yeniden sorar.
- "Bilgisayar açılınca başlasın" kurulan sürümde kurulumdaki seçimle, ötekilerde açık gelir.
- Ayarlar programın yanındaki `seher.json` dosyasındadır. Oraya yazılamıyorsa kullanıcının ayar klasörü kullanılır. Seher.app ayarlarını hep `~/Library/Application Support/Seher` içinde tutar.
- Bozuk ayar dosyası silinmez, `seher.bozuk.json` adıyla kenara alınır.
- Bir uygulama tam ekrandayken gizlenir (yalnız Windows). Ayrıntısı "Tam ekranda" bölümündedir.

## Platform farkları

| Özellik | Windows | Linux | macOS |
|---|---|---|---|
| Widget, ayarlar, sesler | Var | Var | Yazıldı, gerçek Mac'te denenmedi |
| Tam ekranda gizlenme ve kısa bilgi | Var | Yok | Yok |
| Görev çubuğunun üstünde kalma | Var | Yok | Yok |
| Görev çubuğunu tanıma | Var | Yok | Yok |
| Bildirim alanı simgesi | Var | Yok | Menü çubuğunda |
| Kurulum | Kurulum dosyası | Yok | DMG |
| Tek tıkla güncelleme | Var | Yok | Yok |
| Çizginin tıklamayı geçirmesi | Var | Yok | Yok |
| Sistem sesine uyum | Var | Yok | Yok |
| Yuvarlak kutu köşeleri | Windows 11'de | Yok | Yok |

Wayland kullanan Linux masaüstlerinde program yerini seçemez ve kendini üstte tutamaz.

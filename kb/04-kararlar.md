# Kararlar ve nedenleri

Bir kararı değiştirmeden önce nedenine bak. Yeni karar alınınca buraya bir satır ekle.

## Ürün

| Karar | Neden | Elenen seçenek |
|---|---|---|
| Widget yalnız süreyi gösterir | Küçük kalsın, dikkat dağıtmasın | Vakit adını yazmak |
| Yeri görev çubuğunun boş alanı ya da ekran kenarı | Kullanılmayan alan; göz önünde ama iş alanında değil | Masaüstünün ortası |
| Genişlik sabit | Süre kısaldıkça widget oynamasın | İçeriğe göre genişlik |
| Varsayılan tarz Dolgu | Proje sahibinin seçimi | |
| Vakit girince onay bekler | Bir kez çalıp geçen uyarı işe dalmış kişide kaçabilir | Yalnız ses |
| Yer, küçük ekranda tıklanarak seçilir | Nereye gideceği görülür | Açılır liste, X/Y sayıları |
| Kenar çizgisi varsayılan olarak boydan boya | Proje sahibinin seçimi | Kısa çizgi |
| Kısa çizgi ekranın içine doğru dolar, boş bölümü daha açıktır | Koyu zeminde kısa çizgi tam boy sanılıyordu | Hep soldan dolmak |
| Vakit girince çizgi en az 6 px | 1 px beyaz çizgi fark edilmiyor ve tıklanamıyordu | Kalınlığı hiç değiştirmemek |
| Sol menü gruplu, gruplar hep açık | Sekiz sayfa düz listede uzundu | Açılır kapanır gruplar |
| Yatay / Dikey ve "Saniyeyi göster" bütün tarzlar için tek yerde | Her tarzda ayrı seçim karışıktı | Tarz başına ayar |
| Ad: Seher. Simge: Ufuk çizgisi | Proje sahibinin seçimi | Adlar: Vakte, Mîkat, Muvakkit. Simgeler: Kemer, Hilal, Kum saati |
| Ayarlar sol menülü pencere (A tasarımı) | Sayfalar rahat sığıyor | B: küçük panel. Tasarımı duruyor, yazılmadı |
| İlçe listesi kısaltılmaz, kaydırılır | Aranan ilçe listede görünmeyince yok sanılıyordu | İlk birkaç sonucu göstermek |
| "Azalsın" / "Dolsun" | Daha anlaşılır | "Boşalsın" |

## Ses

| Karar | Neden |
|---|---|
| Çan sesi yok | İslami açıdan uygun bulunmadı |
| Yapay Ney ve Velveleli sofyan kaldırıldı | Program içinde üretilen sesler gerçekçi değildi |
| Sofyan, Su damlası ve Seher kuşu gerçek kayıt | Aynı neden. Yalnız Tahta vuruş programda üretilir |
| Ezanlar programa gömülmez, istenince iner | 14 kayıt yaklaşık 39 MB; kayıtlar okuyanlara ait |
| Varsayılan ses Seher kuşu | Proje sahibinin seçimi. Önceden seçilmiş ses değişmez |
| Sesler çalarken eşitlenir, dosyalar düzenlenmez | Sonradan eklenen seslerde de çalışır |
| Windows'un sesi kısıksa yalnız Seher'in sesi açılır | Windows'un sesini geçici yükseltmek kabul edilmedi |
| Hatırlatmalarda uzun ses yerine Seher kuşu | On dakika içinde ikinci kez uzun ezan çalmasın |
| Gece sessizliği yok; ses hangi vakitlerde çalsın kişi seçer | Ses zaten yalnız vakitlerde çalar. İmsak ve Güneş kapalı başlar |
| Tam ekranda ses ve kutu yok, kısa bilgi var | Sunumda ve filmde rahatsız etmesin ama namazını geciktirene vaktin çıkacağını hatırlatsın |
| Dosya silinmişse Seher kuşu çalar | Hatırlatma sessiz geçmesin |

## Teknik

| Karar | Neden | Elenen seçenek |
|---|---|---|
| Rust ve Slint | Küçük tek dosya, hızlı açılış, üç platform | Electron: çok büyük. Python: ilk sürüm böyleydi, korunmadı |
| Vakitler hesaplanır | İnternete ve bir sitenin ayakta kalmasına bağlı olmasın | Siteden vakit çekmek |
| Koordinatlar DİB tablolarından bulundu | Haritadaki ilçe merkeziyle DİB'in kullandığı nokta aynı değil | Harita koordinatı |
| Hicrî ay başları DİB listesinden | Hilal hesabı 174 ayın 157'sini, ince ayarlı kural 170'ini tutturdu; kalanında bayram bir gün kayardı | Ay başlarını hesaplamak |
| Yazılımsal çizim | Boyut küçük kalıyor | Ekran kartıyla çizim |
| Ezan indirme işletim sistemindeki `curl` ile | Programa ağ kütüphanesi eklenmiyor | Rust ağ kütüphanesi |
| Ezan adresleri belirli bir sürüme (commit) sabit | Kaynak depo değişse de dosya aynı kalır | Dalın son hâli |
| Ayarlar programın yanında | Taşınabilir; klasörü kopyalamak yeter | Yalnız kullanıcı klasörü |
| Windows'ta tek tıkla güncelleme, yalnız kullanıcı isteyince | Dosya değiştirmek çoğu kişiye zor gelir | Yalnız indirme sayfasını açmak |
| Yeni sürüm sessizce haber verilir | Vakit uyarısıyla karışmasın | Bildirim balonu, ses |
| Kurulum Inno Setup ile, kullanıcı klasörüne | Türkçesi hazır, betiği kısa; yönetici izni gerekmez | Program Files |
| Dosya adları İngilizce ve standart; kurulumda sürüm var, portable'da yok | Proje sahibinin seçimi. Portable yerinde güncellenince addaki sürüm eskirdi | |
| Geri bildirim Seher'in içinden, Google Apps Script ile proje sahibinin tablosuna | Hesap istemez, ücretsizdir, programa gizli anahtar konmaz | Yalnız GitHub Issues (hesap ister), Google Forms (tarayıcı açılır), Web3Forms (programdan gönderme ücretli) |
| Betiğin adresi depoda durmaz: bilgisayarda `.env`, GitHub'da `WEB_APP_URL` gizli değişkeni | Kaynak kodu tarayanlar bulmasın. Gizli sayılmaz, programın içinden okunabilir; kötüye kullanımı betikteki günlük sınır tutar | Kaynak koda yazmak |
| Adres `surum.json` içinde de yayımlanır | Adres değişirse eski sürümler de yenisini bulur | Yalnız programın içinde |
| Kayıt bilgisayarda kalır | Gizlilik | Otomatik hata raporu |
| Yayın taslaksız, doğrudan | Proje sahibinin seçimi; daha pratik | Önce taslak sürüm |
| Eski Python geçmişi depoda tutulmaz | Proje sahibinin seçimi | `eski-python` dalı |
| Mac'te DMG ve menü çubuğu | Mac kullanıcısının alıştığı yol; Dock'ta yer kaplamaz | Yalnız çalıştırılabilir dosya (Terminal ister) |
| Mac paketi Apple kaydıyla imzalanmaz | Yıllık ücretli. Kullanıcı bir kez elle izin verir | Apple Developer kaydı |
| Vakit çıkmadan "kıldın mı?" diye sorulmaz | Seher bildirim uygulaması değil, zamanı sürekli gösteren widget'tır. Backlog'da çok düşük öncelikle durur | |
| MIT lisansı | Proje sahibinin seçimi | |

Tasarım çizimleri: https://claude.ai/artifact/PB4rNaaBV57wZbgSYVN3mD (proje sahibine özel bağlantı)

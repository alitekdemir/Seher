# Değişiklikler

GitHub'daki sürüm notları bu dosyadan alınır. Yeni sürümün bölümü en üste, `Cargo.toml` içindeki sürüm numarasıyla yazılır.

## 2.5.0

- **Vakitte Görün:** Film ya da sunum tam ekrandayken Seher gizlenir; vaktin çıkmasına 45 ve 15 dakika kala, bir de vakit girince üstten kısa bir bilgi inip kaybolur. Ses çalmaz, tıklamayı engellemez. Bant ya da kapsül, vakit adı ya da geri sayım, siyah ya da renkli olabilir (yalnız Windows).
- **Hatırlatma:** Renklerin ne zaman değişeceği tek çubukta iki işaretle seçilir. Bilginin nasıl görüneceği sayfada durur, "Ekranda göster" onu gerçek boyunda oynatır.
- **Ses çalan vakitler:** Hangi vakitlerde ses çalacağını sen seçersin. İmsak ve Güneş kapalı başlar; imsak için ayrı ses seçtiysen açık kalır. Gece sessizliği ayarı kalktı.
- **Mac:** Seher artık DMG dosyasıyla gelir ve Uygulamalar klasörüne sürüklenerek kurulur. Menü çubuğunda sıradaki vakte kalan süre yazar, sağ tık menüsündeki işler oradan da yapılır. Gerçek bir Mac'te henüz denenmedi; sorun görürsen yaz.
- **İlk açılış:** Seher ilk açılışta yalnız yerini sorar, seçtiğin yerin vakitlerini hemen gösterir. "Bilgisayar açılınca başlasın" aynı pencerededir.
- **Geri bildirim:** Kendi sayfasına taşındı. Teknik kaydı eklersen giden satırları önceden görürsün.
- **Ayarlar:** Sol menüye simgeler geldi, Genel sayfası sadeleşti.

## 2.4.0

- **Kurulum dosyası:** Seher tek tıkla kullanıcı klasörüne kurulur; masaüstü kısayolu ve bilgisayarla başlama seçilebilir. Kurmak istemeyenler için portable sürüm de var.
- **Güncelleme:** Seher günde bir kez yeni sürüme bakar ve sessizce haber verir. Windows'ta Ayarlar › Genel sayfasından tek tıkla güncellenir; ayarların korunur. Yeni sürüm açılmazsa eskisi geri gelir.
- **Bildirim alanı:** Saatin yanındaki simge sıradaki vakti gösterir. Gizlenen widget buradan geri gelir.
- **Geri bildirim:** Hata, öneri ve sorular Genel sayfasından yazılıp gönderilir, hesap gerekmez. Olan bitenin kısa kaydı `seher.log` dosyasında durur, kendiliğinden gönderilmez.

## 2.3.0

- **Halka tarzı:** Süre, dakika ya da yalnız halka. Zemini koyu, açık ya da sistemle aynı olur.
- **Yer seçme:** Görünüm sayfasındaki küçük ekranda bir noktaya ya da kenara tıklanır. Widget görev çubuğunun içine de konabilir. Her tarz son yerini hatırlar.
- **Kenar çizgisi:** 1 piksele kadar incelir, boydan boya uzanır ya da kısalır. Windows'ta tıklama altındaki pencereye geçer; fare üzerinde durunca vakitler açılır. Vakit girince çizgi kalınlaşır.
- **Ses:** Bütün sesler aynı düzeyde çalar. Windows'un sesi yarıdan kısıksa Seher kendi sesini açar. Varsayılan ses artık Seher kuşu; daha önce seçilen ses değişmez.
- **Ayarlar:** Sol menü gruplandı.

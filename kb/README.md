# Seher bilgi klasörü (kb)

Bu klasör, Seher'i bir yapay zekâ aracıyla ya da elle geliştirmeyi sürdürecek kişi içindir. Programın amacını, bugünkü davranışını, kod yapısını ve alınmış kararları anlatır. Kullanıcıya dönük tanıtım üst klasördeki `README.md` dosyasındadır.

**Belgelerin anlattığı sürüm:** 2.4.0 (29 Aralık 2026)

## Kısaca Seher

Ekrana dalıp namaz vaktini kaçıranlar için küçük bir masaüstü widget'ı. Sıradaki vakte kalan süreyi gösterir, vakit yaklaşınca renk değiştirir, vakit girince haber verir. Rust ve Slint ile yazıldı. Yaklaşık 11 MB'lık tek exe'dir; kurulum dosyasıyla ya da portable olarak dağıtılır.

## Hangi belge ne zaman okunur?

| Belge | İçinde ne var? | Ne zaman? |
|---|---|---|
| [01-vizyon.md](01-vizyon.md) | Amaç, hedef kitle, ilkeler, yapılmayacaklar | Yeni özellik düşünürken |
| [02-ozellikler.md](02-ozellikler.md) | Her özelliğin bugünkü tam davranışı | Bir davranışı değiştirmeden önce |
| [03-mimari.md](03-mimari.md) | Dosyalar, akış, ayar dosyası, sık yapılan eklemelerin adımları | Kod yazmadan önce |
| [04-kararlar.md](04-kararlar.md) | Ne seçildi, ne elendi, neden | "Şunu neden böyle yaptık?" derken |
| [05-gelistirme.md](05-gelistirme.md) | Derleme, test, bilinen tuzaklar | Derlerken, hata ararken |
| [06-yol-haritasi.md](06-yol-haritasi.md) | Durum, yayın öncesi liste, sıradaki işler, sürüm geçmişi | Sıradaki işi seçerken |

## Çalışma kuralı

1. Önce tasarım yapılır ve sorular cevaplanır.
2. Sonra plan yazılır.
3. Kodlamaya proje sahibinin onayıyla geçilir.
4. İş bitince testler çalıştırılır, değişen özellik bu klasördeki ilgili belgede de güncellenir.

## Yeni bir sohbete başlarken

Aşağıdaki metin yapay zekâ aracına ilk mesaj olarak verilebilir:

```
Seher projesinde çalışıyoruz. Önce kb/README.md, kb/01-vizyon.md ve kb/04-kararlar.md
dosyalarını oku. Kodla ilgili işlerde kb/03-mimari.md ve kb/05-gelistirme.md dosyalarını da oku.
Kural: önce tasarım ve sorular, sonra plan, kodlamaya benim onayımla geç.
Belge ile kod çelişirse kodu esas al ve bana söyle.
Bugünkü iş: ...
```

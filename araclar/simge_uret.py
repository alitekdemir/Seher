"""seher.ico dosyasını yeniden paketler, seher-nokta.ico dosyasını ondan üretir (Pillow ister).
64 piksele kadar olan boylar klasik biçimde yazılır; PNG yalnız büyük boylarda her yerde açılır."""
import io, pathlib, struct
from PIL import Image, ImageDraw

KOK = pathlib.Path(__file__).resolve().parent.parent

def parca(im):
    n = im.width
    if n > 64:
        b = io.BytesIO(); im.save(b, "PNG"); return b.getvalue()
    p = im.transpose(Image.FLIP_TOP_BOTTOM).tobytes("raw", "BGRA")
    maske = bytes(((n + 31) // 32) * 4 * n)
    return struct.pack("<IiiHHIIiiII", 40, n, n * 2, 1, 32, 0, len(p) + len(maske), 0, 0, 0, 0) + p + maske

def yaz(ad, kareler):
    veri = [parca(k) for k in kareler]
    yer, bas = 6 + 16 * len(veri), struct.pack("<HHH", 0, 1, len(veri))
    for k, v in zip(kareler, veri):
        bas += struct.pack("<BBBBHHII", k.width % 256, k.width % 256, 0, 0, 1, 32, len(v), yer); yer += len(v)
    (KOK / ad).write_bytes(bas + b"".join(veri))

def noktali(im):
    """Sağ üste, yeni sürümü haber veren nokta."""
    n = im.width * 8
    b = im.resize((n, n), Image.LANCZOS); d = ImageDraw.Draw(b)
    r = n * 0.16; x, y = n - r - 2, r + 2
    d.ellipse([x - r * 1.35, y - r * 1.35, x + r * 1.35, y + r * 1.35], fill=(0, 0, 0, 0))
    d.ellipse([x - r, y - r, x + r, y + r], fill=(240, 118, 138, 255))
    return b.resize(im.size, Image.LANCZOS)

asil = Image.open(KOK / "seher.ico")
def boy(n):
    asil.size = (n, n); return asil.copy().convert("RGBA")
if __name__ == "__main__":
    kareler = [boy(n) for n in (16, 20, 24, 32, 48, 64, 128, 256)]
    yaz("seher.ico", kareler)
    yaz("seher-nokta.ico", [noktali(k) for k in kareler[:5]])

"""kurulum/mac içindeki Seher.icns ve menü çubuğu simgesi menu.png dosyalarını çizer (Pillow ister)."""
import io, pathlib, struct
from PIL import Image, ImageDraw

HEDEF = pathlib.Path(__file__).resolve().parent.parent / "kurulum" / "mac"

def ciz(n, bas, kenar, renkli):
    """`seher.png` ile aynı çizim; 128 birimlik kutu, `n` piksellik resimde `bas`tan başlayıp `kenar` kadar yer tutar."""
    k = 4
    im = Image.new("RGBA", (n * k, n * k)); d = ImageDraw.Draw(im)
    b = lambda *p: [(bas + v * kenar / 128) * k for v in p]
    r = lambda v: v * kenar / 128 * k
    gunes, dolu, bos = ("#ffc27a", "#7fd0e0", "#0d2329") if renkli else ("#000000", "#000000", "#00000059")
    if renkli:
        d.rounded_rectangle(b(0, 0, 128, 128), r(29), fill="#163f4b")
    d.pieslice(b(32, 42, 96, 106), 180, 360, fill=gunes)
    d.rounded_rectangle(b(16, 84, 112, 100), r(8), fill=bos)
    yarim = Image.new("RGBA", im.size); y = ImageDraw.Draw(yarim)
    y.rounded_rectangle(b(16, 84, 112, 100), r(8), fill=dolu)
    kes = int(b(64)[0])
    im.paste(yarim.crop((0, 0, kes, n * k)), (0, 0), yarim.crop((0, 0, kes, n * k)))
    return im.resize((n, n), Image.LANCZOS)

def png(im):
    b = io.BytesIO(); im.save(b, "PNG"); return b.getvalue()

if __name__ == "__main__":
    # Apple'ın ölçüsü: 1024 piksellik resimde simge 824 piksel yer tutar.
    turler = {b"icp4": 16, b"icp5": 32, b"ic07": 128, b"ic08": 256, b"ic09": 512, b"ic10": 1024, b"ic11": 32, b"ic12": 64, b"ic13": 256, b"ic14": 512}
    veri = b"".join(t + struct.pack(">I", len(p) + 8) + p for t, p in ((t, png(ciz(n, n * 100 / 1024, n * 824 / 1024, True))) for t, n in turler.items()))
    (HEDEF / "Seher.icns").write_bytes(b"icns" + struct.pack(">I", len(veri) + 8) + veri)
    # 18 noktalık yer, Retina için 36 piksel. Çizim kutunun 16-112 arasında olduğu için taşırılır.
    ciz(36, -5.5, 47, False).save(HEDEF / "menu.png")

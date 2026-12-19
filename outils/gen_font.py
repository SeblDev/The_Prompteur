# Génère une police bitmap anti-aliasée (Latin-1, codes 32..255) pour le prompteur.
import sys, struct
from PIL import Image, ImageDraw, ImageFont
ttf, size, out = sys.argv[1], int(sys.argv[2]), sys.argv[3]
f = ImageFont.truetype(ttf, size, layout_engine=ImageFont.Layout.BASIC)
asc, desc = f.getmetrics()
lh = asc + desc
data = bytearray(b"PFNT") + struct.pack("<HH", lh, asc)
for c in range(32, 256):
    ch = chr(c)
    adv = int(round(f.getlength(ch))) if c >= 32 else 0
    if 127 <= c < 160:
        ch = "?"; adv = int(round(f.getlength(ch)))
    x0, _, x1, _ = f.getbbox(ch)
    x0 = min(x0, 0); w = max(1, x1 - x0)
    img = Image.new("L", (w, lh), 0)
    ImageDraw.Draw(img).text((-x0, 0), ch, font=f, fill=255)
    data += struct.pack("<BbB", min(adv,255), x0, w) + img.tobytes()
open(out, "wb").write(data)
print(out, len(data), "octets, hauteur", lh)

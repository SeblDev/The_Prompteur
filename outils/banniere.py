"""Bannière du dépôt GitHub (1280x640) : sert en tête du README et d'aperçu social.
Usage : python outils/banniere.py docs/images/banniere.png
Reprend la main « rock » et la police pixel de ecran_demarrage.py.
"""
import os, sys
from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ecran_demarrage import MAIN, POLICE, BLANC, GRIS, NOIR, ORANGE, dessiner

POLICE = dict(POLICE, H=["#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#"])


def mot(img, texte, x, y, s, couleur):
    for ch in texte:
        if ch != " ":
            dessiner(img, POLICE[ch], x, y, s, {"#": couleur})
        x += 6 * s


def police(taille):
    for nom in ("DejaVuSans.ttf", "C:/Windows/Fonts/DejaVuSans.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        try:
            return ImageFont.truetype(nom, taille)
        except OSError:
            pass
    return ImageFont.load_default()


def main(sortie):
    W, H = 1280, 640
    img = Image.new("RGB", (W, H), NOIR)
    main_ = MAIN.strip("\n").split("\n")
    t = 15
    hm = len(main_) * t
    dessiner(img, main_, 110, (H - hm) // 2, t, {"#": BLANC, "=": GRIS})
    x0 = 560
    mot(img, "THE", x0, 170, 10, BLANC)
    mot(img, "PROMPTEUR", x0, 270, 12, ORANGE)
    d = ImageDraw.Draw(img)
    f1, f2 = police(34), police(24)
    d.text((x0, 400), "Prompteur de scène pour Raspberry Pi", font=f1, fill=(220, 220, 220))
    d.text((x0, 452), "PDF · pédalier 5 boutons · Rust sans dépendance", font=f2, fill=(150, 150, 150))
    d.text((x0, 495), "Dev with Claude", font=f2, fill=ORANGE)
    os.makedirs(os.path.dirname(sortie) or ".", exist_ok=True)
    img.save(sortie, optimize=True)


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "banniere.png")

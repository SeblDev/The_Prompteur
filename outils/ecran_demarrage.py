"""Écran de démarrage du prompteur : main « cornes du rock » en pixel art.
Usage : python ecran_demarrage.py SORTIE_DOSSIER
Produit demarrage.png (aperçu vertical 720x1280) et demarrage-90.raw / demarrage-270.raw
(prêts pour /dev/fb0 : 1280x720, RGB565, image tournée comme le fait le prompteur).
"""
import sys, os
from PIL import Image

# '#' blanc, '=' gris (plis, contours), 'o' noir (clous du bracelet), '.' fond noir
MAIN = """
...##.....................
..####....................
..####....................
..####..............##....
..####.............####...
..####.............####...
..#==#.............####...
..####.............#==#...
..####.............####...
..####.............####...
..####..###..###...####...
..####.#####.####..####...
..####.#####.#####.####...
..####.##=##.##=##.####...
..####.#####.#####.####...
..######################..
..######################..
.##................#####..
.#################.#####..
.#################.#####..
.##...............######..
.#######################..
..######################..
..#####################...
...###################....
....#################.....
....#################.....
....#################.....
..........................
...###################....
...##.##.##.##.##.##.#....
...##.##.##.##.##.##.#....
...###################....
"""

POLICE = {  # 5x7
    "P": ["####.", "#...#", "#...#", "####.", "#....", "#....", "#...."],
    "R": ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#"],
    "O": [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
    "M": ["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#"],
    "T": ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#.."],
    "E": ["#####", "#....", "#....", "####.", "#....", "#....", "#####"],
    "U": ["#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
}

BLANC, GRIS, NOIR = (235, 235, 235), (110, 110, 110), (0, 0, 0)
ORANGE = (255, 150, 0)


def dessiner(img, grille, x0, y0, t, couleurs):
    px = img.load()
    for j, ligne in enumerate(grille):
        for i, c in enumerate(ligne):
            col = couleurs.get(c)
            if col is None:
                continue
            for y in range(y0 + j * t, y0 + (j + 1) * t):
                for x in range(x0 + i * t, x0 + (i + 1) * t):
                    px[x, y] = col


def main(sortie):
    W, H = 720, 1280
    img = Image.new("RGB", (W, H), NOIR)
    main_ = [l for l in MAIN.strip("\n").split("\n")]
    t = 20
    larg = len(main_[0]) * t
    dessiner(img, main_, (W - larg) // 2, 170, t, {"#": BLANC, "=": GRIS, "o": NOIR})
    mot = "PROMPTEUR"
    s = 8
    lw = (len(mot) * 6 - 1) * s
    x = (W - lw) // 2
    for ch in mot:
        dessiner(img, POLICE[ch], x, 1000, s, {"#": ORANGE})
        x += 6 * s
    os.makedirs(sortie, exist_ok=True)
    img.save(os.path.join(sortie, "demarrage.png"))
    # Une image par rotation possible de l'écran vertical (bouton 5 : 90 <-> 270).
    # 90 : le haut de l'image va à droite de l'écran ; 270 : à gauche.
    for rot, sens in ((90, Image.Transpose.ROTATE_270), (270, Image.Transpose.ROTATE_90)):
        fb = img.transpose(sens)
        assert fb.size == (1280, 720)
        data = bytearray()
        for r, g, b in fb.get_flattened_data():
            v = ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)
            data += v.to_bytes(2, "little")
        with open(os.path.join(sortie, f"demarrage-{rot}.raw"), "wb") as f:
            f.write(data)


if __name__ == "__main__":
    main(sys.argv[1])

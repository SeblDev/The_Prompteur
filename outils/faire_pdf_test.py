"""Génère des PDF de test (chansons traditionnelles, domaine public) pour le prompteur.
Usage : python faire_pdf.py DOSSIER_SORTIE
Notation : [C]Au clair de la [G]lune  -> accord au-dessus de la syllabe.
"""
import sys, os

MM = 72 / 25.4


def esc(s):
    return s.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")


def enc(s):
    return esc(s).encode("cp1252")


def analyser(ligne):
    accords, texte, i = [], "", 0
    while i < len(ligne):
        if ligne[i] == "[":
            j = ligne.index("]", i)
            accords.append((len(texte), ligne[i + 1:j]))
            i = j + 1
        else:
            texte += ligne[i]
            i += 1
    chaine = ""
    for pos, a in accords:
        if len(chaine) < pos:
            chaine += " " * (pos - len(chaine))
        elif chaine:
            chaine += " "
        chaine += a
    return chaine, texte


def pdf(chemin, titre, sous_titre, blocs, largeur_mm, hauteur_mm, taille, marge_mm):
    W, H = largeur_mm * MM, hauteur_mm * MM
    m = marge_mm * MM
    pages, flux = [], []
    y = [H - m]

    def nouvelle_page():
        if flux:
            pages.append(b"".join(flux))
            flux.clear()
        y[0] = H - m

    def texte(x, police, t, s):
        flux.append(b"BT /%s %.1f Tf %.1f %.1f Td (" % (police, s, x, y[0]) + enc(t) + b") Tj ET\n")

    def place(h):
        if y[0] - h < m:
            nouvelle_page()

    # Titre
    texte(m, b"F3", titre, taille * 1.6)
    y[0] -= taille * 1.6 * 1.3
    texte(m, b"F1", sous_titre, taille * 0.8)
    y[0] -= taille * 1.8
    inter = taille * 1.2
    for bloc in blocs:
        etiquette, lignes = bloc
        h_bloc = (len(lignes) * 2 + (1 if etiquette else 0)) * inter
        place(min(h_bloc, H - 2 * m))
        if etiquette:
            texte(m, b"F3", etiquette, taille * 0.9)
            y[0] -= inter
        for l in lignes:
            ch, tx = analyser(l)
            place(2 * inter)
            if ch.strip():
                texte(m, b"F2", ch, taille)
                y[0] -= inter
            texte(m, b"F1", tx, taille)
            y[0] -= inter
        y[0] -= inter * 0.8
    nouvelle_page()

    n = len(pages)
    objs = {}
    objs[1] = b"<< /Type /Catalog /Pages 2 0 R >>"
    kids = " ".join(f"{5 + 2 * i} 0 R" for i in range(n))
    objs[2] = f"<< /Type /Pages /Kids [{kids}] /Count {n} >>".encode()
    objs[3] = (b"<< /F1 << /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>"
               b" /F2 << /Type /Font /Subtype /Type1 /BaseFont /Courier-Bold /Encoding /WinAnsiEncoding >>"
               b" /F3 << /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >> >>")
    objs[4] = b"<< >>"
    for i, contenu in enumerate(pages):
        p, c = 5 + 2 * i, 6 + 2 * i
        objs[p] = (f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {W:.1f} {H:.1f}] "
                   f"/Resources << /Font 3 0 R >> /Contents {c} 0 R >>").encode()
        objs[c] = f"<< /Length {len(contenu)} >>\nstream\n".encode() + contenu + b"endstream"
    out = bytearray(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n")
    pos = {}
    for k in sorted(objs):
        pos[k] = len(out)
        out += f"{k} 0 obj\n".encode() + objs[k] + b"\nendobj\n"
    xref = len(out)
    total = max(objs) + 1
    out += f"xref\n0 {total}\n0000000000 65535 f \n".encode()
    for k in range(1, total):
        out += f"{pos.get(k, 0):010d} 00000 n \n".encode()
    out += f"trailer\n<< /Size {total} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode()
    os.makedirs(os.path.dirname(chemin), exist_ok=True)
    with open(chemin, "wb") as f:
        f.write(out)
    return n


AU_CLAIR = [
    ("Couplet 1", ["[C]Au clair de la [G]lune, mon a[C]mi Pierrot,",
                   "[C]Prête-moi ta [G]plume pour é[C]crire un mot.",
                   "[G]Ma chandelle est morte, je n'ai [D]plus de [G]feu.",
                   "[C]Ouvre-moi ta [G]porte pour l'a[C]mour de Dieu."]),
    ("Couplet 2", ["[C]Au clair de la [G]lune, Pierrot ré[C]pondit :",
                   "[C]Je n'ai pas de [G]plume, je suis [C]dans mon lit.",
                   "[G]Va chez la voisine, je crois [D]qu'elle [G]y est,",
                   "[C]Car dans sa cui[G]sine on bat le [C]briquet."]),
    ("Couplet 3", ["[C]Au clair de la [G]lune, l'aimable [C]Lubin",
                   "[C]Frappe chez la [G]brune, elle ré[C]pond soudain :",
                   "[G]Qui frappe de la sorte ? Il [D]dit à son [G]tour :",
                   "[C]Ouvrez votre [G]porte pour le [C]dieu d'amour."]),
    ("Couplet 4", ["[C]Au clair de la [G]lune, on n'y [C]voit qu'un peu.",
                   "[C]On chercha la [G]plume, on cher[C]cha du feu.",
                   "[G]En cherchant d'la sorte, je n'sais [D]c'qu'on trou[G]va,",
                   "[C]Mais je sais qu'la [G]porte sur eux [C]se ferma."]),
]

FRERE_JACQUES = [
    ("", ["[G]Frère Jacques, frère Jacques,",
          "[G]Dormez-[D]vous ? [G]Dormez-[D]vous ?",
          "[G]Sonnez les matines, sonnez les matines,",
          "[G]Ding, [D]dang, [G]dong. Ding, [D]dang, [G]dong."]),
    ("(en canon, 3 fois)", []),
]

REFRAIN_FONTAINE = ("Refrain", ["Il y a [G]longtemps que je t'[Em]aime,",
                                "Ja[C]mais je ne t'[D]oublie[G]rai."])
CLAIRE_FONTAINE = []
for i, (a, b) in enumerate([
    ("[G]À la claire fon[D]taine, m'en al[G]lant promener,",
     "J'ai trou[C]vé l'eau si [G]belle que je [D]m'y suis bai[G]gné."),
    ("[G]Sous les feuilles d'un [D]chêne, je me [G]suis fait sécher,",
     "Sur la [C]plus haute [G]branche, le ros[D]signol chan[G]tait."),
    ("[G]Chante, rossignol, [D]chante, toi qui [G]as le cœur gai,",
     "Tu as [C]le cœur à [G]rire, moi je [D]l'ai à pleu[G]rer."),
    ("[G]J'ai perdu mon a[D]mie sans l'a[G]voir mérité,",
     "Pour un [C]bouquet de [G]roses que je [D]lui refu[G]sai."),
    ("[G]Je voudrais que la [D]rose fût en[G]core au rosier,",
     "Et que [C]ma douce a[G]mie fût en[D]core à m'ai[G]mer."),
], 1):
    CLAIRE_FONTAINE.append((f"Couplet {i}", [a, b]))
    CLAIRE_FONTAINE.append(REFRAIN_FONTAINE)

REFRAIN_CADET = ("Refrain", ["[D]Ah ! Ah ! Ah ! [A]Oui vraiment,",
                             "[D]Cadet Rousselle est [A]bon en[D]fant."])
CADET = []
for i, l in enumerate([
    ["[D]Cadet Rousselle a [A]trois maisons", "[A]Qui n'ont ni poutres [D]ni chevrons.",
     "[D]C'est pour loger les [G]hiron[D]delles.", "[A]Que direz-vous d'Cadet [D]Rousselle ?"],
    ["[D]Cadet Rousselle a [A]trois habits,", "[A]Deux jaunes, l'autre en [D]papier gris.",
     "[D]Il met celui-là [G]quand il [D]gèle,", "[A]Ou quand il pleut, ou [D]quand il grêle."],
    ["[D]Cadet Rousselle a [A]trois chapeaux,", "[A]Les deux ronds ne sont [D]pas très beaux,",
     "[D]Et le troisième est [G]à deux [D]cornes,", "[A]De sa tête il a [D]pris la forme."],
    ["[D]Cadet Rousselle a [A]trois beaux yeux :", "[A]L'un regarde à Caen, l'autre à [D]Bayeux.",
     "[D]Comme il n'a pas la [G]vue bien [D]nette,", "[A]Le troisième, c'est [D]sa lorgnette."],
], 1):
    CADET.append((f"Couplet {i}", l))
    CADET.append(REFRAIN_CADET)

NAVIRE = []
for i, (a, b) in enumerate([
    ("Il était un petit navire", "Qui n'avait ja-ja-jamais navigué"),
    ("Il entreprit un long voyage", "Sur la mer Mé-Mé-Méditerranée"),
    ("Au bout de cinq à six semaines", "Les vivres vin-vin-vinrent à manquer"),
    ("On tira à la courte paille", "Pour savoir qui-qui-qui serait mangé"),
    ("Le sort tomba sur le plus jeune", "C'est donc lui qui-qui-qui sera mangé"),
    ("Au même instant un grand miracle", "Pour l'enfant fut-fut-fut réalisé"),
    ("Si cette histoire vous amuse", "Nous allons la-la-la recommencer"),
], 1):
    NAVIRE.append((f"Couplet {i}", [f"[C]{a} [G](bis)",
                                    f"[G]{b} [C](bis)",
                                    "[C]Ohé ! [G]Ohé ! [C]Matelot !"]))

PONT = [("Refrain", ["[C]Sur le pont d'Avi[G]gnon, l'on y [C]danse, l'on y [G]danse,",
                     "[C]Sur le pont d'Avi[G]gnon, l'on y [C]danse [G]tous en [C]rond."])]
for qui in ["Les beaux messieurs", "Les belles dames", "Les militaires", "Les musiciens"]:
    PONT.append(("Couplet", [f"[C]{qui} font comme [G]ça,", "Et puis encore comme [C]ça."]))
    PONT.append(PONT[0])

A4 = (210, 297, 16, 20)
PETIT = (90, 160, 11, 6)

CHANSONS = [
    ("Repetition/01 - Au clair de la lune.pdf", "Au clair de la lune", "Trad. - Do majeur - 4/4", AU_CLAIR, A4),
    ("Repetition/02 - Frere Jacques.pdf", "Frère Jacques", "Trad. - Sol majeur - format 90 x 160 mm", FRERE_JACQUES, PETIT),
    ("Repetition/03 - A la claire fontaine.pdf", "À la claire fontaine", "Trad. - Sol majeur - 3/4", CLAIRE_FONTAINE, A4),
    ("Concert/02 - Cadet Rousselle.pdf", "Cadet Rousselle", "Trad. - Ré majeur - 2/4", CADET, A4),
    ("Concert/05 - Il etait un petit navire.pdf", "Il était un petit navire", "Trad. - Do majeur - 6/8", NAVIRE, (210, 297, 20, 20)),
    ("Concert/07 - Au clair de la lune.pdf", "Au clair de la lune", "Trad. - Do majeur - 4/4", AU_CLAIR, A4),
    ("Concert/10 - Sur le pont d'Avignon.pdf", "Sur le pont d'Avignon", "Trad. - Do majeur - format 90 x 160 mm", PONT, PETIT),
]

if __name__ == "__main__":
    racine = os.path.join(sys.argv[1], "PROMPTEUR")
    for nom, titre, st, blocs, fmt in CHANSONS:
        n = pdf(os.path.join(racine, nom), titre, st, blocs, *fmt)
        print(f"{n} page(s)  {nom}")

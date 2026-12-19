<p align="center"><img src="docs/images/banniere.png" alt="The Prompteur" width="100%"></p>

# The Prompteur : prompteur de scène pour Raspberry Pi (dès le Pi 1 B+)

> 🤖 **Dev with Claude** : ce projet a été conçu et développé avec Claude, l'assistant d'Anthropic, du code Rust au câblage du pédalier.

### Proposition : un wedge de scène réversible (écran 23" ou 24")

Un caisson en triangle, posé au sol comme un retour de scène, avec l'écran en portrait sur la face inclinée. Posé sur son grand côté, l'écran est à 35° pour jouer **debout**. Retourné sur son petit côté, il passe à 55° pour jouer **assis**. L'image se retrouve alors à l'envers : le **bouton 5** la remet à l'endroit (rotation de 180°).

<p align="center">
  <img src="docs/images/wedge-debout.png" alt="Wedge position debout : écran à 35°" width="49%">
  <img src="docs/images/wedge-assis.png" alt="Wedge position assise : écran à 55°" width="49%">
</p>

Dimensions : profil 51 × 36 cm, largeur 40 cm, face écran de 62 cm. Vues d'artiste, pas encore un plan de construction.

Version allégée inspirée de LivePrompter : des PDF (paroles et accords) sur un écran vertical 720p, avec un pédalier 5 boutons branché sur le GPIO. Un écran de démarrage (main « rock » en pixel art) s'affiche pendant le démarrage. Le Pi démarre directement sur le prompteur, sans bureau ni souris.

- Écrit en Rust, **sans aucune bibliothèque externe** (le binaire fait environ 1 Mo).
- Affichage direct sur l'écran (framebuffer), sans X11 ni Wayland.
- Lecture des PDF par `pdftoppm` (poppler). Chaque page n'est calculée qu'une fois, puis gardée en cache : le changement de page est instantané.
- Les PDF arrivent par **clé USB**. Ils sont copiés sur la carte SD, on peut donc retirer la clé avant le concert.
- Le dernier morceau ouvert est mémorisé : après une coupure de courant, le prompteur repart au même endroit.

---

## 1. Matériel

- Raspberry Pi 1 B+ ou plus récent (Pi 2, 3, 4, 5, Zero), carte SD de 8 Go ou plus
  - Pi 1 B+ : alimentation 5 V 2 A. Les 40 broches sont les mêmes que sur les modèles récents.
- Écran HDMI 720p (1280×720) tourné à la verticale
- 5 interrupteurs au pied **à contact momentané** (type « normalement ouvert »)
- Une clé USB formatée en FAT32 ou exFAT

### Câblage du pédalier

Chaque bouton se branche entre une broche GPIO et une masse. Il ne faut **aucune résistance** : le Pi active ses résistances de rappel internes.

```
 Bouton            GPIO     Broche du Pi
 1  Reculer        GPIO17   11  ──┐
 2  Précédent      GPIO27   13  ──┤  l'autre patte de chaque
 3  Suivant        GPIO22   15  ──┤  bouton → une masse (GND) :
 4  Avancer        GPIO23   16  ──┤  broche 9, 14, 20 ou 25
 5  Retourner      GPIO24   18  ──┘

        Broches vues de dessus, connecteur en haut à droite :
         1 ● ● 2
         3 ● ● 4
         5 ● ● 6
         7 ● ● 8
   GND   9 ● ● 10
 GPIO17 11 ● ● 12
 GPIO27 13 ● ● 14 GND
 GPIO22 15 ● ● 16 GPIO23
        17 ● ● 18 GPIO24
```

Un câble blindé à 6 conducteurs (5 boutons + masse commune) suffit, sur quelques mètres. Un connecteur DIN 6 broches au dos du pédalier est pratique pour débrancher. Le bouton 5 est facultatif : sans lui, le pédalier 4 boutons fonctionne comme avant.

Un clavier USB ou une pédale « tourne-page » USB ou Bluetooth du commerce fonctionne aussi (touches ci-dessous).

---

### Boîtier imprimé en 3D

Le dossier [`boitier-3d`](boitier-3d) contient un boîtier extra-plat pour le Pi 1 B+ : 91 × 62 × 25 mm, en deux pièces à imprimer sans support (PLA, couches de 0,2 mm).

![Boîtier du Pi](boitier-3d/apercu-arriere.png)

- `pi1bplus-base.stl` et `pi1bplus-couvercle.stl` : les pièces à imprimer.
- Le couvercle a une fente au-dessus du connecteur GPIO, et la paroi arrière une encoche pour faire sortir le câble du pédalier.
- Tous les ports restent accessibles, ainsi que la carte SD.
- La carte se fixe avec 4 vis M2.5 × 6 autotaraudeuses. Le couvercle s'emboîte sans vis.
- `boitier-pi1bplus.scad` est la source [OpenSCAD](https://openscad.org). Si le couvercle est trop serré, augmenter `FIT`.

## 2. Installation

📖 **Mode d'emploi pour le musicien** (4 pages à imprimer, avec un aide-mémoire à découper) : [docs/mode-emploi/The-Prompter-mode-emploi.pdf](docs/mode-emploi/The-Prompter-mode-emploi.pdf).

Guides détaillés : **[installation logicielle](docs/INSTALLATION-LOGICIELLE.md)** (de la carte SD vierge au premier démarrage) et **[câblage du pédalier](docs/INSTALLATION-ELECTRIQUE.md)**.

En bref, sur un Pi en **Raspberry Pi OS Lite (32-bit)** avec SSH activé :

```bash
curl -L https://github.com/SeblDev/The_Prompteur/releases/latest/download/prompteur-armhf.tar.gz | tar xz && cd prompteur && ./installer.sh
sudo reboot
```

Le paquet contient le programme déjà compilé : quelques minutes suffisent, même sur un Pi 1. Sur un autre système, l'installeur compile tout seul à partir des sources (Rust, 4 à 20 minutes sur un Pi 1). Il déclare aussi les 5 boutons GPIO au noyau, règle l'écran en 1280×720 et installe l'écran de démarrage.

Pour fabriquer le paquet d'une nouvelle version, sur un Pi en 32 bits : `./outils/faire_paquet.sh`, puis joindre `dist/prompteur-armhf.tar.gz` à une release GitHub.

**Image à l'envers ?** Appuyer sur le **bouton 5** (ou la touche 5) : l'écran se retourne de 180°, et ce choix est gardé au redémarrage. On peut aussi mettre `rotation = 270` (ou `90`) dans `/etc/prompteur.conf` ; le choix du bouton 5 l'emporte, et `sudo rm /var/lib/prompteur/rotation` l'efface.

---

## 3. Préparer la clé USB

```
CLÉ USB
└── PROMPTEUR
    ├── prompteur.conf            (facultatif)
    ├── 01 - Concert Gimont
    │   ├── 01 - Hotel California.pdf
    │   ├── 02 - Sweet Home Alabama.pdf
    │   └── 10 - Rappel.pdf
    └── 02 - Bal du samedi
        ├── 01 - La valse.pdf
        └── 02 - Le rock.pdf
```

- **Un sous-dossier = une setlist**, **un PDF = un morceau** (plusieurs pages possibles).
- L'ordre suit les numéros, et `2` passe bien avant `10`. Les numéros sont retirés à l'affichage : « 01 - Hotel California » devient « Hotel California ».
- Les PDF posés directement dans `PROMPTEUR` forment une setlist « Tous les morceaux ».

Branche la clé sur le Pi allumé. Il copie tout, prépare les pages, puis affiche « Import terminé ». Tu peux alors retirer la clé. **L'ancienne bibliothèque est entièrement remplacée** par le contenu de la clé.

La première préparation prend environ 1 seconde par page sur un Pi 3, et **plusieurs secondes par page sur un Pi 1**. Une setlist de 20 morceaux peut donc demander quelques minutes à l'import. Ensuite, le changement de page est immédiat, même sur un Pi 1.

Les PDF déjà préparés ne sont pas recalculés quand on réimporte une clé : seuls les morceaux nouveaux ou modifiés le sont.

Pour accélérer l'import sur un Pi 1, ajouter `resolution_rendu = 1200` (le texte est un peu moins net).

---

## 4. Utilisation au pied

### Pendant un morceau

| Bouton | Appui court | Appui long (0,7 s) |
|---|---|---|
| **1** | Page précédente | Retour à la 1re page |
| **2** | Morceau précédent | — |
| **3** | Morceau suivant | — |
| **4** | Page suivante | **Liste des morceaux** |
| **5** | Retourner l'écran de 180° | — |

Les boutons se lisent de gauche à droite : 1 recule, 4 avance.

Ce que montre l'écran :
- **En haut** : le titre et la page (`1/2`). Le numéro de page reste **orange tant qu'il reste une page à venir**, et un petit repère orange s'affiche en bas à droite.
- **En bas** : la position dans la setlist (`3/14`) et le titre du morceau suivant.

### Dans la liste des morceaux

| Bouton | Action |
|---|---|
| **2 / 3** | Monter / descendre (maintenir le bouton fait défiler) |
| **4** | Ouvrir le morceau sélectionné |
| **1** | Revenir au morceau en cours |

En bas de la liste se trouvent deux entrées :
- **[ Changer de setlist ]** : choisir une autre setlist.
- **[ Éteindre le prompteur ]** : à utiliser à la fin du concert, puis valider avec le bouton 4. Attendre que la LED verte s'arrête avant de couper le courant.

### Clavier ou pédale USB

| Bouton | Touches équivalentes |
|---|---|
| 1 | F1, touche 1 (rangée du haut ou pavé numérique), Début, Retour arrière |
| 2 | F2, touche 2, flèche haut |
| 3 | F3, touche 3, flèche bas |
| 4 | F4, touche 4, Espace, Entrée, flèche droite, Page suivante |
| 5 | F5, touche 5 |

Les touches Flèche gauche et Page précédente affichent la page précédente. La touche Échap ouvre la liste des morceaux.

---

## 5. Réglages (`/etc/prompteur.conf`)

| Réglage | Par défaut | Rôle |
|---|---|---|
| `rotation` | `auto` | `0`, `90`, `180`, `270` (le bouton 5 l'emporte s'il a servi) |
| `inversion` | `oui` | Texte clair sur fond noir. Les accords rouges deviennent bleu clair. |
| `recadrage` | `oui` | Supprime les marges blanches du PDF. |
| `ajustement` | `page` | `page` : 1 page PDF = 1 écran. `largeur` : texte nettement plus grand, la page est coupée en 2 ou 3 écrans, toujours dans un blanc entre deux couplets. |
| `appui_long_ms` | `700` | Durée de l'appui long. |
| `derniere_page_vers_suivant` | `non` | Sur la dernière page, le bouton 4 passe au morceau suivant. |
| `afficher_suivant` | `oui` | Affiche « Suivant : … » en bas de l'écran. |
| `resolution_rendu` | `1600` | Netteté du rendu des PDF. `1200` accélère l'import sur un Pi 1. |

Un `prompteur.conf` placé dans le dossier `PROMPTEUR` de la clé est importé avec les PDF. Il permet par exemple de passer en mode `largeur` sans toucher au Pi.

---

## 6. Dépannage

- Journal en direct : `journalctl -u prompteur -f`
- Redémarrer le programme : `sudo systemctl restart prompteur`
- Pour tester les boutons, installer `evtest` (`sudo apt install evtest`), puis lancer `sudo evtest` et choisir « button@11 » ou un nom proche. Chaque appui doit afficher `KEY_F1` à `KEY_F5`.
- **« Fichier endommagé ou pas un vrai PDF »** : ouvrir le fichier sur un ordinateur et le réexporter en PDF.

### Tester sur un PC Linux, sans Pi

```bash
cargo build --release
printf 'import /chemin/vers/la/cle\n4\n4\n3\n4l\n' | ./target/release/prompteur --simulation /tmp/sim
```

Chaque écran est enregistré en image (`/tmp/sim/ecran-001.ppm`…). Les commandes sont `1` à `5` (appui court), `1l` ou `4l` (appui long), `p` (page précédente) et `q` (quitter).

---

L'écran de démarrage se redessine avec `python outils/ecran_demarrage.py systeme/demarrage` (Pillow), puis se réinstalle avec `./installer.sh`.

Licence : **MIT** (voir `LICENSE`). Police : DejaVu Sans Bold (licence libre, voir `assets/LICENCE-police-DejaVu.txt`), intégrée au programme sous forme d'image (`outils/gen_font.py`).

---

**Dev with Claude.** Code, installeur, documentation et écran de démarrage réalisés en binôme avec [Claude](https://claude.ai) (Anthropic).

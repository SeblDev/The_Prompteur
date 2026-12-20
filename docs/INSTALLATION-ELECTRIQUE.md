# Câblage du pad 3 boutons (GPIO)

Le pad au pied a **3 boutons** et **4 fils** : un fil par bouton, plus une masse commune. Un **bouton de rotation**, fixé sur le wedge, s'ajoute avec 2 fils (GPIO24 et une masse) ; il est facultatif.
Chaque bouton se branche entre sa broche GPIO et la masse. **Aucune résistance** n'est nécessaire, car le Pi active ses résistances de rappel internes. L'installeur déclare les boutons au noyau, qui les voit comme les touches F1, F2, F3 (pad) et F5 (rotation).

## 1. Matériel

| Élément | Conseil |
|---|---|
| Interrupteurs au pied | 3 interrupteurs **momentanés, normalement ouverts** (NO), type « footswitch » de pédale d'effet. Les modèles « soft touch » sont silencieux. Même type pour le bouton de rotation (ou un simple bouton poussoir). |
| Câble | Câble blindé **4 conducteurs** (ou plus) pour le pad. Jusqu'à 5 m sans problème. |
| Connecteur | Une prise **GX16-4** (connecteur « aviation » vissé, robuste sur scène), **DIN** ou **XLR** à 4 ou 5 broches au dos du pad, pour pouvoir le débrancher. |
| Côté Pi | Des fils Dupont femelles à enficher sur le connecteur 40 broches, ou un petit bornier à visser pour GPIO. |

## 2. Branchement

| Bouton | Rôle | GPIO | Broche du Pi | Touche équivalente |
|---|---|---|---|---|
| 1 (gauche) | Reculer : page précédente, morceau précédent | GPIO17 | **11** | F1, touche 1 |
| 2 (centre) | Menu : long = liste des morceaux, court = valider | GPIO27 | **13** | F2, touche 2 |
| 3 (droite) | Avancer : page suivante, morceau suivant | GPIO22 | **15** | F3, touche 3 |
| Masse du pad | Commune aux 3 boutons | GND | **9** (ou 14, 25) | |
| Rotation (wedge) | Retourner l'écran de 180° | GPIO24 | **18** | F5, touche 5 |
| Masse du bouton de rotation | | GND | **20** | |

```
   Connecteur 40 broches, vu de dessus, ports USB en bas
   (la broche 1 est dans le coin côté carte SD)

                 Rangée intérieure   Bord de la carte
                         │               │
          3,3 V  ✗  1  ● ● 2   ✗  5 V
                    3  ● ● 4   ✗  5 V
                    5  ● ● 6      GND
                    7  ● ● 8
   MASSE ◄── GND     9  ● ● 10
   Bouton 1  GPIO17 11  ● ● 12
   Bouton 2  GPIO27 13  ● ● 14     GND (masse possible)
   Bouton 3  GPIO22 15  ● ● 16     (libre)
          3,3 V  ✗ 17  ● ● 18     GPIO24  Rotation
                   19  ● ● 20     GND     masse rotation
                   ...
```

Repères pour ne pas se tromper :
- La **broche 1** est dans le coin du connecteur le plus proche de la carte SD. Elle a une **soudure carrée** sous la carte, les autres sont rondes.
- Les broches **impaires** (1, 3, 5…) sont sur la rangée **intérieure**, les **paires** (2, 4, 6…) sur le **bord** de la carte.
- Le pad et sa masse occupent les broches 9 à 15, le bouton de rotation les broches 18 et 20 : deux petits blocs compacts.
- La broche 16 (GPIO23) de l'ancien pédalier 4 boutons n'est plus utilisée.

## 3. Broches interdites

- **Jamais** de bouton sur les broches **2 et 4 (5 V)** ni **1 et 17 (3,3 V)** : un appui ferait un court-circuit sur l'alimentation.
- Éviter les broches **3 et 5** (bus I2C, résistances fixes) et **27 et 28** (réservées à l'identification des cartes d'extension).
- Ne jamais relier une broche GPIO à du 5 V : le Pi n'accepte que 3,3 V et serait détruit.

## 4. Schéma du pad

```
 Prise GX16-4        Pad
 broche 1 ──────────── bouton 1 (gauche) ──┐
 broche 2 ──────────── bouton 2 (centre) ──┼── masse commune
 broche 3 ──────────── bouton 3 (droite) ──┤
 broche 4 ── masse ────────────────────────┘
 (blindage du câble relié à la masse, côté Pi seulement)

 Sur le wedge : bouton de rotation entre GPIO24 (broche 18) et GND (broche 20).
```

Noter l'ordre des couleurs des fils dès le premier branchement, par exemple sur une étiquette collée sous le pad.

## 5. Vérifier les boutons

Après l'installation logicielle et un redémarrage, sur le Pi :

```bash
sudo apt install -y evtest
sudo evtest
```

Choisir un périphérique nommé `button@…`, puis appuyer sur chaque bouton : l'écran doit afficher `KEY_F1`, `KEY_F2` et `KEY_F3` pour le pad, `KEY_F5` pour le bouton de rotation. Ctrl+C pour quitter.

Pour vérifier que le noyau a bien déclaré les 4 boutons :

```bash
grep -E "^N:.*button" /proc/bus/input/devices
```

Le Pi doit lister 4 lignes `button@11`, `button@1b`, `button@16` et `button@18`, c'est-à-dire les GPIO 17, 27, 22 et 24 écrits en hexadécimal.

Un bouton ne réagit pas ? Vérifier le contact du fil sur la broche, puis tester l'interrupteur au multimètre (mode continuité : il doit biper seulement pendant l'appui).

---

*Documentation rédigée avec Claude (Anthropic), projet [The Prompteur](https://github.com/SeblDev/The_Prompteur).*

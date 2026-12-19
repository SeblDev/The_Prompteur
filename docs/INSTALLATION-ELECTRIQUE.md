# Câblage du pédalier (GPIO)

Le pédalier a **5 boutons** et **6 fils** : un fil par bouton, plus une masse commune.
Chaque bouton se branche entre sa broche GPIO et la masse. **Aucune résistance** n'est nécessaire, car le Pi active ses résistances de rappel internes. L'installeur déclare les boutons au noyau, qui les voit comme les touches F1 à F5.

Le bouton 5 est facultatif : un pédalier à 4 boutons fonctionne aussi.

## 1. Matériel

| Élément | Conseil |
|---|---|
| Interrupteurs au pied | 5 interrupteurs **momentanés, normalement ouverts** (NO), type « footswitch » de pédale d'effet. Les modèles « soft touch » sont silencieux. |
| Câble | Câble blindé **6 conducteurs** (ou plus). Jusqu'à 5 m sans problème. |
| Connecteur | Une prise **GX16-6** (connecteur « aviation » vissé, robuste sur scène) ou **DIN 6 broches** au dos du pédalier, pour pouvoir le débrancher. |
| Côté Pi | Des fils Dupont femelles à enficher sur le connecteur 40 broches, ou un petit bornier à visser pour GPIO. |

## 2. Branchement

| Bouton | Rôle | GPIO | Broche du Pi | Touche équivalente |
|---|---|---|---|---|
| 1 | Reculer : page précédente (long : 1re page) | GPIO17 | **11** | F1, touche 1 |
| 2 | Morceau précédent | GPIO27 | **13** | F2, touche 2 |
| 3 | Morceau suivant | GPIO22 | **15** | F3, touche 3 |
| 4 | Avancer : page suivante (long : liste) | GPIO23 | **16** | F4, touche 4 |
| 5 | Retourner l'écran de 180° | GPIO24 | **18** | F5, touche 5 |
| Masse | Commune aux 5 boutons | GND | **9** (ou 14, 20, 25) | |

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
   Bouton 3  GPIO22 15  ● ● 16     GPIO23  Bouton 4
          3,3 V  ✗ 17  ● ● 18     GPIO24  Bouton 5
                   19  ● ● 20     GND
                   ...
```

Repères pour ne pas se tromper :
- La **broche 1** est dans le coin du connecteur le plus proche de la carte SD. Elle a une **soudure carrée** sous la carte, les autres sont rondes.
- Les broches **impaires** (1, 3, 5…) sont sur la rangée **intérieure**, les **paires** (2, 4, 6…) sur le **bord** de la carte.
- Les 5 boutons et la masse occupent les broches 9 à 18 : un seul bloc compact.

## 3. Broches interdites

- **Jamais** de bouton sur les broches **2 et 4 (5 V)** ni **1 et 17 (3,3 V)** : un appui ferait un court-circuit sur l'alimentation.
- Éviter les broches **3 et 5** (bus I2C, résistances fixes) et **27 et 28** (réservées à l'identification des cartes d'extension).
- Ne jamais relier une broche GPIO à du 5 V : le Pi n'accepte que 3,3 V et serait détruit.

## 4. Schéma du pédalier

```
 Prise GX16-6        Pédalier
 broche 1 ──────────── bouton 1 ──┐
 broche 2 ──────────── bouton 2 ──┤
 broche 3 ──────────── bouton 3 ──┤
 broche 4 ──────────── bouton 4 ──┼── masse commune
 broche 5 ──────────── bouton 5 ──┤
 broche 6 ── masse ───────────────┘
 (blindage du câble relié à la masse, côté Pi seulement)
```

Noter l'ordre des couleurs des fils dès le premier branchement, par exemple sur une étiquette collée sous le pédalier.

## 5. Vérifier les boutons

Après l'installation logicielle et un redémarrage, sur le Pi :

```bash
sudo apt install -y evtest
sudo evtest
```

Choisir un périphérique nommé `button@…`, puis appuyer sur chaque bouton : l'écran doit afficher `KEY_F1` à `KEY_F5`. Ctrl+C pour quitter.

Pour vérifier que le noyau a bien déclaré les 5 boutons :

```bash
grep -E "^N:.*button" /proc/bus/input/devices
```

Le Pi doit lister 5 lignes `button@11`, `button@1b`, `button@16`, `button@17` et `button@18`, c'est-à-dire les GPIO 17, 27, 22, 23 et 24 écrits en hexadécimal.

Un bouton ne réagit pas ? Vérifier le contact du fil sur la broche, puis tester l'interrupteur au multimètre (mode continuité : il doit biper seulement pendant l'appui).

---

*Documentation rédigée avec Claude (Anthropic), projet [The Prompteur](https://github.com/SeblDev/The_Prompteur).*
